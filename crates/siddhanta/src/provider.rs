//! The model behind the ephemeris port: the text's places, latitudes and
//! daily motions as positions in the text's own sidereal frame, with the
//! text's obliquity, its precession as the ayanamsha, and its sunrise as
//! the rise and set override for the Sun, so the chart layer reads the
//! Surya Siddhanta as it reads an engine
//! (`docs/03-design/siddhanta.md`, §5; `ephemeris-port-and-adapters.md`).
//!
//! Distances are the text's: the hypotenuse over the radius for the star
//! planets, the mean motion over the true motion for the Sun and the
//! Moon (IV.2 to 3, where the apparent diameter grows with the true
//! motion), so 1 is the mean distance and the capabilities say so.
//! Speeds are the text's daily motions, a rule rather than the
//! derivative of its places, and the capabilities say that too.

use teistro_astro::{DeltaTModel, ut1_from_tt};
use teistro_core::catalogue::Ayanamsha;
use teistro_core::quantity::{JulianDay, Latitude, Ut1};
use teistro_core::settings::{Dip, HorizonModel};
use teistro_port_ephemeris::{
    Angles, AnglesRequest, Astronomy, Body, Capabilities, Cell, CellStatus, Centre, Conventions,
    Coordinates, Corrections, DistanceUnit, EphemerisKind, EphemerisProvider, Equinox, Frame,
    Horizon, HorizonEventKind, HorizonRequest, Identity, Obliquity, Overrides, PositionColumns,
    PositionRequest, ProviderError, Source, SpeedModel, TimeScale, Zodiac, validate,
};

use crate::model::{SuryaSiddhanta, Trace};
use crate::params::{Bija, Parameters, Planet};
use crate::trig::RADIUS;
use crate::trig::Trig;

/// The last Julian day the provider answers for: a few thousand years
/// on, well inside the text's own age.
const LAST_JD: f64 = 3_000_000.0;

/// The Surya Siddhanta as an ephemeris provider.
///
/// ```
/// use teistro_port_ephemeris::{Body, EphemerisProvider, PositionRequest, TimeScale};
/// use teistro_siddhanta::SiddhantaProvider;
///
/// let provider = SiddhantaProvider::text();
/// let frame = provider.capabilities().native_frame;
/// let jds = [2_460_413.5];
/// let request = PositionRequest::new(&jds, TimeScale::Ut1, &[Body::Sun, Body::Moon], frame);
/// let columns = provider.positions(&request).expect("the text's frame");
/// let sun = columns.at(0, 0).expect("a cell");
/// assert!(sun.is_ok() && (sun.lon < 1.0 || sun.lon > 359.0));
/// ```
#[derive(Clone, Debug)]
pub struct SiddhantaProvider {
    model: SuryaSiddhanta,
    /// The bija the model was built with, where this provider built it,
    /// so the stamp can name it; `None` for a model handed in whole.
    bija: Option<Bija>,
    /// Whether sunrise and sunset are carried by the bhujantara
    /// ([`SuryaSiddhanta::bhujantara_days`]).
    bhujantara: bool,
}

impl SiddhantaProvider {
    /// The text as the provider.
    ///
    /// ```
    /// use teistro_siddhanta::{SiddhantaProvider, SuryaSiddhanta};
    ///
    /// assert_eq!(SiddhantaProvider::text().model(), &SuryaSiddhanta::text());
    /// ```
    #[must_use]
    pub const fn text() -> SiddhantaProvider {
        SiddhantaProvider {
            model: SuryaSiddhanta::text(),
            bija: Some(Bija::NONE),
            bhujantara: false,
        }
    }

    /// The text with a bija applied to its revolution counts, and the
    /// text's table: what a profile naming a bija asks for, stamped with
    /// the set so two sets never share a stamp.
    ///
    /// ```
    /// use teistro_port_ephemeris::EphemerisProvider;
    /// use teistro_siddhanta::{Bija, SiddhantaProvider};
    ///
    /// let committee = SiddhantaProvider::with_bija(Bija::NEPAL_COMMITTEE);
    /// let stamp = committee.capabilities().identity.data_version;
    /// assert!(stamp.contains("moon_apsis -4"), "{stamp}");
    /// ```
    #[must_use]
    pub fn with_bija(bija: Bija) -> SiddhantaProvider {
        SiddhantaProvider {
            model: SuryaSiddhanta::new(Parameters::TEXT.with_bija(&bija), Trig::Table),
            bija: Some(bija),
            bhujantara: false,
        }
    }

    /// Any model (a bija applied, exact trigonometry) as the provider.
    ///
    /// ```
    /// use teistro_port_ephemeris::EphemerisProvider;
    /// use teistro_siddhanta::{Parameters, SiddhantaProvider, SuryaSiddhanta, Trig};
    ///
    /// let exact = SiddhantaProvider::new(SuryaSiddhanta::new(Parameters::TEXT, Trig::Exact));
    /// assert_eq!(exact.model().trig(), Trig::Exact);
    /// assert_ne!(exact.capabilities().identity.data_version, SiddhantaProvider::text().capabilities().identity.data_version);
    /// ```
    #[must_use]
    pub const fn new(model: SuryaSiddhanta) -> SiddhantaProvider {
        SiddhantaProvider {
            model,
            bija: None,
            bhujantara: false,
        }
    }

    /// The same provider with its sunrise and sunset carried by the
    /// bhujantara (II.46): each moves by the Sun's equation of centre
    /// turned into time, as Mithila's almanacs count their day
    /// (`03-design/makaranda.md`, C1223). The stamp says so.
    ///
    /// ```
    /// use teistro_port_ephemeris::EphemerisProvider;
    /// use teistro_siddhanta::{Bija, SiddhantaProvider};
    ///
    /// let mithila = SiddhantaProvider::with_bija(Bija::MAKARANDA).with_bhujantara();
    /// let stamp = mithila.capabilities().identity.data_version;
    /// assert!(stamp.contains("bhujantara") && stamp.contains("moon_node +4"), "{stamp}");
    /// ```
    #[must_use]
    pub const fn with_bhujantara(mut self) -> SiddhantaProvider {
        self.bhujantara = true;
        self
    }

    /// The same provider computing with another trigonometry: the text's
    /// sine table or the true sine (C1950). The bija and the sunrise are
    /// kept, and the stamp names the trigonometry, so two never share one.
    ///
    /// ```
    /// use teistro_port_ephemeris::EphemerisProvider;
    /// use teistro_siddhanta::{Bija, SiddhantaProvider, Trig};
    ///
    /// let table = SiddhantaProvider::with_bija(Bija::NEPAL_COMMITTEE);
    /// let exact = table.clone().with_trig(Trig::Exact);
    /// assert_eq!(exact.model().trig(), Trig::Exact);
    /// assert_eq!(exact.model().parameters(), table.model().parameters());
    /// let stamp = exact.capabilities().identity.data_version;
    /// assert!(stamp.contains("exact trigonometry") && stamp.contains("moon_apsis -4"), "{stamp}");
    /// ```
    #[must_use]
    pub fn with_trig(mut self, trig: Trig) -> SiddhantaProvider {
        self.model = self.model.with_trig(trig);
        self
    }

    /// The model.
    ///
    /// ```
    /// use teistro_siddhanta::{Bija, Planet, SiddhantaProvider};
    ///
    /// let committee = SiddhantaProvider::with_bija(Bija::NEPAL_COMMITTEE);
    /// let moon = committee.model().parameters().moon_apsis.revolutions;
    /// assert_eq!(moon, 488_203 - 4);
    /// # let _ = Planet::Moon;
    /// ```
    #[must_use]
    pub const fn model(&self) -> &SuryaSiddhanta {
        &self.model
    }

    /// The bodies the text models, in the port's order: the seven, the
    /// Moon's node and its apogee.
    ///
    /// ```
    /// use teistro_port_ephemeris::{Body, EphemerisProvider};
    /// use teistro_siddhanta::SiddhantaProvider;
    ///
    /// assert!(SiddhantaProvider::BODIES.contains(&Body::MeanNode));
    /// assert!(!SiddhantaProvider::BODIES.contains(&Body::Uranus));
    /// # let _ = SiddhantaProvider::text().capabilities();
    /// ```
    pub const BODIES: [Body; 9] = [
        Body::Sun,
        Body::Moon,
        Body::Mercury,
        Body::Venus,
        Body::Mars,
        Body::Jupiter,
        Body::Saturn,
        Body::MeanNode,
        Body::MeanApogee,
    ];

    /// The frame the text answers in: its own sidereal ecliptic of date,
    /// geocentric, without the modern corrections.
    ///
    /// ```
    /// use teistro_port_ephemeris::EphemerisProvider;
    /// use teistro_siddhanta::SiddhantaProvider;
    ///
    /// assert_eq!(SiddhantaProvider::text().capabilities().native_frame, SiddhantaProvider::FRAME);
    /// ```
    pub const FRAME: Frame = Frame {
        centre: Centre::Geocentric,
        equinox: Equinox::OfDate,
        coordinates: Coordinates::Ecliptic,
        zodiac: Zodiac::Sidereal {
            ayanamsha: Ayanamsha::Suryasiddhanta,
        },
        corrections: Corrections::GEOMETRIC,
    };

    /// The UT1 instant of a request's instant: a TT instant through the
    /// Delta T model the request's conventions name, since the text
    /// reckons in mean solar time.
    pub(crate) fn ut1_of(
        jd: f64,
        scale: TimeScale,
        model: DeltaTModel,
    ) -> Result<JulianDay<Ut1>, ProviderError> {
        let invalid = |error: &dyn core::fmt::Display| ProviderError::invalid(error.to_string());
        match scale {
            TimeScale::Ut1 => JulianDay::try_new(jd).map_err(|e| invalid(&e)),
            TimeScale::Tt => {
                let tt = JulianDay::try_new(jd).map_err(|e| invalid(&e))?;
                ut1_from_tt(tt, model)
                    .map(|(ut1, _)| ut1)
                    .map_err(|e| invalid(&e))
            }
        }
    }

    /// The trace of a body at a UT1 instant.
    fn trace(&self, body: Body, at: JulianDay<Ut1>) -> Option<Trace> {
        if body == Body::MeanApogee {
            return Some(self.model.moon_apogee_trace(at));
        }
        // The text has no true node and no outer planets, so a body the
        // catalogue names is not always one this model can trace.
        let graha = match body {
            Body::TrueNode | Body::Uranus | Body::Neptune | Body::Pluto => return None,
            other => other.graha()?,
        };
        self.model.trace(graha, at).ok()
    }

    /// A body's cell at a UT1 instant.
    fn cell(&self, body: Body, at: JulianDay<Ut1>, speeds: bool) -> Cell {
        let Some(trace) = self.trace(body, at) else {
            return Cell::failed(CellStatus::UnsupportedBody);
        };
        // The distance relative to the mean: the hypotenuse over the
        // radius for a star planet; the mean over the true motion for the
        // Sun and the Moon (IV.2 to 3); none for the points.
        let dist = match body {
            Body::Sun | Body::Moon => {
                let planet = if body == Body::Sun {
                    Planet::Sun
                } else {
                    Planet::Moon
                };
                let mean = self
                    .model
                    .parameters()
                    .motion(planet)
                    .degrees_per_day(self.model.parameters());
                if trace.speed_deg_per_day > 0.0 {
                    mean / trace.speed_deg_per_day
                } else {
                    1.0
                }
            }
            Body::MeanNode | Body::MeanApogee => 0.0,
            _ => trace.karna.map_or(1.0, |karna| karna / RADIUS),
        };
        Cell {
            lon: trace.longitude_deg,
            lat: trace.latitude_deg,
            dist,
            lon_speed: if speeds { trace.speed_deg_per_day } else { 0.0 },
            lat_speed: 0.0,
            dist_speed: 0.0,
            status: CellStatus::Ok,
            source: Source {
                kind: EphemerisKind::Analytic,
                tier: None,
            },
        }
    }

    /// A body's mean place at a UT1 instant: the text's madhyama, on the
    /// ecliptic with no latitude, moving at its mean motion (the change
    /// in a day, which the text's linear mean motions make exact), at the
    /// true place's distance. The node's mean place is its place, the
    /// text knowing no other.
    fn mean_cell(&self, body: Body, at: JulianDay<Ut1>, speeds: bool) -> Cell {
        let Some(trace) = self.trace(body, at) else {
            return Cell::failed(CellStatus::UnsupportedBody);
        };
        let lon_speed = if speeds {
            self.trace(body, JulianDay::literal(at.get() + 1.0))
                .map_or(0.0, |next| {
                    (next.mean_deg - trace.mean_deg + 180.0).rem_euclid(360.0) - 180.0
                })
        } else {
            0.0
        };
        Cell {
            lon: trace.mean_deg.rem_euclid(360.0),
            lat: 0.0,
            lon_speed,
            lat_speed: 0.0,
            ..self.cell(body, at, false)
        }
    }

    /// A grid of cells in the text's own frame, each from `cell`, and an
    /// instant outside the text's span out of range.
    fn grid(
        &self,
        request: &PositionRequest<'_>,
        cell: impl Fn(Body, JulianDay<Ut1>) -> Cell,
    ) -> Result<PositionColumns, ProviderError> {
        let capabilities = self.capabilities();
        validate(&capabilities, request)?;
        if request.frame != SiddhantaProvider::FRAME {
            return Err(ProviderError::unsupported(format!(
                "a frame other than the text's own ({})",
                SiddhantaProvider::FRAME
            )));
        }
        let mut columns =
            PositionColumns::new(request.jds.len(), request.bodies.len(), request.frame);
        for (jd_index, jd) in request.jds.iter().enumerate() {
            let at = SiddhantaProvider::ut1_of(*jd, request.scale, request.conventions.delta_t)?;
            for (body_index, body) in request.bodies.iter().enumerate() {
                let found = if capabilities.covers(at.get()) {
                    cell(*body, at)
                } else {
                    Cell::failed(CellStatus::OutOfRange)
                };
                columns.set_at(jd_index, body_index, found);
            }
        }
        Ok(columns)
    }

    /// The identity: the text and the model's stamp.
    fn identity(&self) -> Identity {
        Identity {
            name: String::from("surya-siddhanta"),
            version: String::from(env!("CARGO_PKG_VERSION")),
            data_version: {
                let model = match self.bija {
                    Some(bija) if bija != Bija::NONE => {
                        format!("{}, bija {}", self.model.describe(), described(&bija))
                    }
                    _ => self.model.describe(),
                };
                if self.bhujantara {
                    format!("{model}, bhujantara sunrise")
                } else {
                    model
                }
            },
            tier: None,
            data_hashes: Vec::new(),
        }
    }
}

/// A bija's nonzero counts, named: `moon_apsis -4`.
fn described(bija: &Bija) -> String {
    let counts = [
        ("moon", bija.moon),
        ("moon_apsis", bija.moon_apsis),
        ("moon_node", bija.moon_node),
        ("mars", bija.mars),
        ("mercury", bija.mercury),
        ("jupiter", bija.jupiter),
        ("venus", bija.venus),
        ("saturn", bija.saturn),
    ];
    counts
        .iter()
        .filter(|(_, count)| *count != 0)
        .map(|(name, count)| format!("{name} {count:+}"))
        .collect::<Vec<_>>()
        .join(", ")
}

impl EphemerisProvider for SiddhantaProvider {
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            identity: self.identity(),
            jd_range: (self.model.parameters().epoch_jd_ut, LAST_JD),
            bodies: SiddhantaProvider::BODIES.to_vec(),
            native_frame: SiddhantaProvider::FRAME,
            astronomy: Astronomy::Classical,
            speeds: true,
            speed_model: SpeedModel::Rule,
            distance_unit: DistanceUnit::MeanDistances,
            overrides: Overrides::OBLIQUITY
                .with(Overrides::AYANAMSHA)
                .with(Overrides::RISE_SET)
                .with(Overrides::ANGLES),
            ayanamshas: vec![Ayanamsha::Suryasiddhanta],
            deterministic: true,
            // A classical model has no engine of its own to describe.
            native: false,
        }
    }

    fn positions(&self, request: &PositionRequest<'_>) -> Result<PositionColumns, ProviderError> {
        self.grid(request, |body, at| self.cell(body, at, request.speeds))
    }

    fn mean_positions(
        &self,
        request: &PositionRequest<'_>,
    ) -> Result<PositionColumns, ProviderError> {
        self.grid(request, |body, at| self.mean_cell(body, at, request.speeds))
    }

    fn obliquity(
        &self,
        _jd: f64,
        _scale: TimeScale,
        _conventions: Conventions,
    ) -> Result<Obliquity, ProviderError> {
        // The text's greatest declination (II.28), the arc of its sine on
        // the radius; the text has no nutation.
        let obliquity = self
            .model
            .trig()
            .arc(f64::from(self.model.parameters().obliquity_sine));
        Ok(Obliquity {
            mean_deg: obliquity,
            true_deg: obliquity,
            nutation_lon_deg: 0.0,
            nutation_obl_deg: 0.0,
        })
    }

    fn ayanamsha_deg(
        &self,
        jd: f64,
        scale: TimeScale,
        ayanamsha: Ayanamsha,
        basis: teistro_core::settings::AyanamshaBasis,
        conventions: Conventions,
    ) -> Result<f64, ProviderError> {
        // The text's precession (III.9 to 12) is its definition and the
        // text has no nutation, so its value is the same on either basis.
        let _ = basis;
        if ayanamsha != Ayanamsha::Suryasiddhanta {
            return Err(ProviderError::unsupported(format!(
                "the {} ayanamsha; the text knows its own (SURYASIDDHANTA)",
                ayanamsha.key()
            )));
        }
        let at = SiddhantaProvider::ut1_of(jd, scale, conventions.delta_t)?;
        Ok(self.model.ayanamsha_deg(at))
    }

    fn angles(&self, request: &AnglesRequest) -> Result<Angles, ProviderError> {
        let at = SiddhantaProvider::ut1_of(request.jd, request.scale, request.conventions.delta_t)?;
        let lagna = self
            .model
            .lagna(at, request.place.latitude, request.place.longitude)
            .map_err(|error| ProviderError::unsupported(error.to_string()))?;
        // The text's answer is the sidereal Lagna and meridian point, taken
        // back from its tropical walk with the ayanamsha at that day's
        // sunrise. The port speaks tropical of the instant, and a chart
        // measures it in the zodiac of the instant, so the sidereal points
        // are carried by that ayanamsha: the chart's Lagna is then the
        // text's to the last bit.
        let ayanamsha = self.model.ayanamsha_deg(at);
        let obliquity = self.obliquity(request.jd, request.scale, request.conventions)?;
        Ok(Angles {
            ascendant_deg: (lagna.sidereal_deg + ayanamsha).rem_euclid(360.0),
            midheaven_deg: (lagna.meridian_sidereal_deg + ayanamsha).rem_euclid(360.0),
            obliquity_deg: obliquity.true_deg,
        })
    }

    fn horizon_event(
        &self,
        request: &HorizonRequest,
    ) -> Result<Option<JulianDay<Ut1>>, ProviderError> {
        if request.body != Body::Sun {
            return Err(ProviderError::unsupported(format!(
                "the rise and set of {} in the text; it gives the Sun's",
                request.body.key()
            )));
        }
        // The text's horizon is the geometric one: a model's formula, disc
        // and radii do not reach an unrefracted centre, and the Sun has no
        // latitude in the text, but a dip or a raised horizon does.
        let model = request.horizon.model;
        if request.horizon.with_model(HorizonModel::STANDARD) != Horizon::CENTRE_NO_REFRACTION
            || model.dip != Dip::None
            || model.altitude_deg != 0.0
        {
            return Err(ProviderError::unsupported(format!(
                "the {} convention; the text gives the centre on the geometric horizon",
                request.horizon
            )));
        }
        let kind = match request.kind {
            HorizonEventKind::Rise | HorizonEventKind::Set => request.kind,
            other => {
                return Err(ProviderError::unsupported(format!(
                    "a {other} in the text's day arc"
                )));
            }
        };
        let latitude: Latitude = request.place.latitude;
        let start = request.from.get();
        let end = start + request.window_days;
        // The local mean day the search begins in, then the following
        // days, until the event falls inside the window or the window ends.
        let mut midnight =
            SuryaSiddhanta::local_mean_midnight(request.from, request.place.longitude);
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a small day count"
        )]
        let days = (request.window_days.ceil() as u32).saturating_add(1);
        for _ in 0..days {
            if let Some(arc) = self.model.day_arc(midnight, latitude) {
                let mut instant = match kind {
                    HorizonEventKind::Rise => arc.sunrise,
                    _ => arc.sunset,
                };
                if self.bhujantara {
                    let shift = self.model.bhujantara_days(instant.get());
                    instant = instant
                        .plus_days(shift)
                        .map_err(|error| ProviderError::invalid(error.to_string()))?;
                }
                if instant.get() >= start && instant.get() < end {
                    return Ok(Some(instant));
                }
                if instant.get() >= end {
                    return Ok(None);
                }
            }
            midnight = midnight
                .plus_days(1.0)
                .map_err(|error| ProviderError::invalid(error.to_string()))?;
        }
        Ok(None)
    }
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    #![allow(clippy::panic, clippy::unwrap_used, reason = "tests fail by panicking")]

    use teistro_core::quantity::{Altitude, Longitude, Place};
    use teistro_core::settings::AyanamshaBasis;

    use super::*;

    #[test]
    fn the_text_answers_the_port_in_its_own_frame() {
        let provider = SiddhantaProvider::text();
        let capabilities = provider.capabilities();
        assert_eq!(capabilities.native_frame, SiddhantaProvider::FRAME);
        assert_eq!(capabilities.distance_unit, DistanceUnit::MeanDistances);
        assert_eq!(capabilities.speed_model, SpeedModel::Rule);
        assert_eq!(capabilities.astronomy, Astronomy::Classical);
        assert!(capabilities.has_ayanamsha(Ayanamsha::Suryasiddhanta));
        assert!(capabilities.describe().contains("MEAN_DISTANCES"));
        let jds = [2_460_413.5, 2_400_410.714];
        let request = PositionRequest::new(
            &jds,
            TimeScale::Ut1,
            &SiddhantaProvider::BODIES,
            SiddhantaProvider::FRAME,
        );
        let columns = provider.positions(&request).unwrap();
        assert!(columns.all_ok(), "{:?}", columns.status);
        for cell in columns.cells() {
            assert!((0.0..360.0).contains(&cell.lon) && cell.lat.abs() < 10.0);
        }
        // The Moon's distance rises and falls about the mean; the points
        // have none; a star planet's is its hypotenuse on the radius.
        let moon = columns.at(0, 1).unwrap();
        assert!((0.9..1.1).contains(&moon.dist), "{}", moon.dist);
        assert!(columns.at(0, 7).unwrap().dist.abs() < f64::EPSILON);
        let mars = columns.at(0, 4).unwrap();
        assert!(mars.dist > 0.3 && mars.dist < 2.0, "{}", mars.dist);
        // A frame the text does not answer in is refused; TT is accepted.
        let tropical = request.in_frame(Frame::CANONICAL);
        assert!(matches!(
            provider.positions(&tropical),
            Err(ProviderError::Unsupported { .. })
        ));
        let tt = PositionRequest::new(&jds, TimeScale::Tt, &[Body::Sun], SiddhantaProvider::FRAME);
        let terrestrial = provider.positions(&tt).unwrap().at(0, 0).unwrap();
        let universal = columns.at(0, 0).unwrap();
        let apart = (terrestrial.lon - universal.lon).abs();
        assert!(apart < 0.01 && apart > 0.0, "{apart}");
        // An instant before the epoch is out of range.
        let early = PositionRequest::new(
            &[500_000.0],
            TimeScale::Ut1,
            &[Body::Sun],
            SiddhantaProvider::FRAME,
        );
        assert_eq!(
            provider.positions(&early).unwrap().at(0, 0).unwrap().status,
            CellStatus::OutOfRange
        );
    }

    /// The mean sky is the text's madhyama: the trace's mean place, the
    /// mean motion a day's change, no latitude, and Mercury and Venus at
    /// the mean Sun (the text's inferior planets, whose own revolutions are
    /// their conjunctions').
    #[test]
    fn the_mean_sky_is_the_texts_madhyama() {
        let provider = SiddhantaProvider::text();
        let at = [2_460_413.5];
        let request = PositionRequest::new(
            &at,
            TimeScale::Ut1,
            &SiddhantaProvider::BODIES,
            SiddhantaProvider::FRAME,
        );
        let mean = provider.mean_positions(&request).unwrap();
        assert!(mean.all_ok(), "{:?}", mean.status);
        let ut1 = JulianDay::<Ut1>::literal(at[0]);
        for (index, body) in SiddhantaProvider::BODIES.iter().enumerate() {
            let cell = mean.at(0, index).unwrap();
            let trace = provider.trace(*body, ut1).unwrap();
            assert!(
                (cell.lon - trace.mean_deg.rem_euclid(360.0)).abs() < 1e-12,
                "{body:?}"
            );
            assert!(cell.lat.abs() < f64::EPSILON, "{body:?}");
        }
        let sun = mean.at(0, 0).unwrap();
        assert!((sun.lon_speed - 0.9856).abs() < 1e-3, "{}", sun.lon_speed);
        for inferior in [2, 3] {
            let cell = mean.at(0, inferior).unwrap();
            assert!(
                (cell.lon - sun.lon).abs() < 1e-9 && (cell.lon_speed - sun.lon_speed).abs() < 1e-9
            );
        }
        // The true sky differs from the mean by the equations.
        let true_sun = provider.positions(&request).unwrap().at(0, 0).unwrap();
        assert!((true_sun.lon - sun.lon).abs() > 1e-3);
        // A frame the text does not answer in is refused here too.
        assert!(matches!(
            provider.mean_positions(&request.in_frame(Frame::CANONICAL)),
            Err(ProviderError::Unsupported { .. })
        ));
    }

    #[test]
    fn the_overrides_are_the_texts_obliquity_ayanamsha_and_sunrise() {
        let provider = SiddhantaProvider::text();
        let from = JulianDay::literal(2_460_413.5);
        let obliquity = provider
            .obliquity(2_460_413.5, TimeScale::Ut1, Conventions::STANDARD)
            .unwrap();
        assert!(
            (obliquity.true_deg - 24.0).abs() < 0.05,
            "{}",
            obliquity.true_deg
        );
        let text = |basis| {
            provider
                .ayanamsha_deg(
                    2_460_413.5,
                    TimeScale::Ut1,
                    Ayanamsha::Suryasiddhanta,
                    basis,
                    Conventions::STANDARD,
                )
                .unwrap()
        };
        assert!((text(AyanamshaBasis::Mean) - 22.87).abs() < 0.05);
        // No nutation in the text: one value on either basis.
        assert_eq!(
            text(AyanamshaBasis::Mean).to_bits(),
            text(AyanamshaBasis::True).to_bits()
        );
        assert!(
            provider
                .ayanamsha_deg(
                    2_460_413.5,
                    TimeScale::Ut1,
                    Ayanamsha::Lahiri,
                    AyanamshaBasis::Mean,
                    Conventions::STANDARD,
                )
                .is_err()
        );
        let kathmandu = Place::new(
            Latitude::literal(27.7172),
            Longitude::literal(85.324),
            Altitude::literal(1400.0),
        );
        let sunrise = provider
            .horizon_event(&HorizonRequest {
                body: Body::Sun,
                kind: HorizonEventKind::Rise,
                place: kathmandu,
                from,
                window_days: 1.0,
                horizon: Horizon::CENTRE_NO_REFRACTION,
                conventions: Conventions::STANDARD,
            })
            .unwrap()
            .unwrap();
        assert!(sunrise.get() >= from.get() && sunrise.get() < from.get() + 1.0);
        let sunset = provider
            .horizon_event(&HorizonRequest {
                body: Body::Sun,
                kind: HorizonEventKind::Set,
                place: kathmandu,
                from: sunrise,
                window_days: 1.0,
                horizon: Horizon::CENTRE_NO_REFRACTION,
                conventions: Conventions::STANDARD,
            })
            .unwrap()
            .unwrap();
        assert!(sunset.get() - sunrise.get() > 0.5);
        let refracted = provider.horizon_event(&HorizonRequest {
            body: Body::Sun,
            kind: HorizonEventKind::Rise,
            place: kathmandu,
            from,
            window_days: 1.0,
            horizon: Horizon::UPPER_LIMB_REFRACTION,
            conventions: Conventions::STANDARD,
        });
        assert!(matches!(refracted, Err(ProviderError::Unsupported { .. })));
        let moon = provider.horizon_event(&HorizonRequest {
            body: Body::Moon,
            kind: HorizonEventKind::Rise,
            place: kathmandu,
            from,
            window_days: 1.0,
            horizon: Horizon::CENTRE_NO_REFRACTION,
            conventions: Conventions::STANDARD,
        });
        assert!(matches!(moon, Err(ProviderError::Unsupported { .. })));
        assert!(
            SiddhantaProvider::new(SuryaSiddhanta::text())
                .model()
                .describe()
                .starts_with("Surya")
        );
    }

    #[test]
    fn a_body_outside_the_text_a_rate_not_asked_for_and_a_bija_are_answered() {
        let provider = SiddhantaProvider::text();
        let request = PositionRequest::new(
            &[2_460_413.5],
            TimeScale::Ut1,
            &[Body::Sun],
            SiddhantaProvider::FRAME,
        );
        let still = provider.positions(&request.without_speeds()).unwrap();
        let sun = still.at(0, 0).unwrap();
        assert_eq!(sun.status, CellStatus::Ok);
        assert!(sun.lon_speed.abs() < f64::EPSILON);
        assert!(
            provider
                .positions(&request)
                .unwrap()
                .at(0, 0)
                .unwrap()
                .lon_speed
                > 0.9
        );
        // The text has no outer planets and no true node: the request is
        // refused whole, naming what it answers.
        for body in [Body::Uranus, Body::TrueNode] {
            let bodies = [Body::Sun, body];
            let outside = PositionRequest::new(
                &[2_460_413.5],
                TimeScale::Ut1,
                &bodies,
                SiddhantaProvider::FRAME,
            );
            assert!(matches!(
                provider.positions(&outside),
                Err(ProviderError::Unsupported { .. })
            ));
        }
        // Only a bija that moves a count is named in the stamp.
        let none = SiddhantaProvider::with_bija(Bija::NONE)
            .capabilities()
            .identity;
        let committee = SiddhantaProvider::with_bija(Bija::NEPAL_COMMITTEE)
            .capabilities()
            .identity;
        assert!(!none.data_version.contains("bija"), "{}", none.data_version);
        assert!(
            committee.data_version.contains("bija moon_apsis -4"),
            "{}",
            committee.data_version
        );
    }

    #[test]
    fn the_true_sine_moves_the_sun_by_seconds_of_arc_and_is_stamped() {
        let table = SiddhantaProvider::text();
        let exact = SiddhantaProvider::text().with_trig(Trig::Exact);
        let jds = [2_460_413.5, 2_460_520.5];
        let request = PositionRequest::new(
            &jds,
            TimeScale::Ut1,
            &[Body::Sun, Body::Moon],
            SiddhantaProvider::FRAME,
        );
        let (a, b) = (
            table.positions(&request).unwrap(),
            exact.positions(&request).unwrap(),
        );
        for (row, body) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
            let (x, y) = (a.at(row, body).unwrap(), b.at(row, body).unwrap());
            // The table reads a sine by proportion between its 24 rows; the
            // equation of centre it gives differs from the true sine's by
            // under a minute of arc, never by nothing on a general day.
            let apart = ((x.lon - y.lon + 180.0).rem_euclid(360.0) - 180.0).abs() * 3600.0;
            assert!(apart > 0.0 && apart < 60.0, "{row} {body} {apart}");
        }
        let stamp = exact.capabilities().identity.data_version;
        assert!(stamp.contains("exact trigonometry"), "{stamp}");
        assert_ne!(stamp, table.capabilities().identity.data_version);
    }

    #[test]
    fn a_sunrise_past_the_window_and_a_sun_that_never_sets_are_none() {
        let provider = SiddhantaProvider::text();
        let request = |latitude: f64, from: f64, window_days: f64| HorizonRequest {
            body: Body::Sun,
            kind: HorizonEventKind::Rise,
            place: Place::new(
                Latitude::literal(latitude),
                Longitude::literal(85.324),
                Altitude::literal(0.0),
            ),
            from: JulianDay::literal(from),
            window_days,
            horizon: Horizon::CENTRE_NO_REFRACTION,
            conventions: Conventions::STANDARD,
        };
        // Kathmandu's sunrise is near 00:15 UT; a window opened at 02:24 UT
        // and closed five hours later holds none, and the next one ends it.
        assert_eq!(
            provider
                .horizon_event(&request(27.7, 2_460_413.6, 0.2))
                .unwrap(),
            None
        );
        // Inside the polar circle at the June solstice the text's Sun has
        // no day arc on any day of the window.
        assert_eq!(
            provider
                .horizon_event(&request(80.0, 2_460_482.5, 3.0))
                .unwrap(),
            None
        );
        // A meridian transit is not in the text's day arc.
        let twilight = HorizonRequest {
            kind: HorizonEventKind::Transit,
            ..request(27.7, 2_460_413.5, 1.0)
        };
        assert!(matches!(
            provider.horizon_event(&twilight),
            Err(ProviderError::Unsupported { .. })
        ));
    }
}
