//! The built-in ephemeris as a provider of the SDK's port.
//!
//! This is what Phase 3 exists for: a chart that computes with **nothing
//! but the SDK installed** — no data files, no network, and no licence
//! beyond the SDK's own.
//!
//! # What it answers in, and what it leaves to the SDK
//!
//! The theories are stated in one frame each, and the provider answers
//! in that frame rather than pretending to more: **geocentric, ecliptic,
//! J2000, geometric**. No light time, no aberration, no deflection, no
//! nutation, no precession, no ayanamsha. Everything above raw positions
//! is the `astro` layer's (ADR-0009), and a provider that did some of it
//! would be a provider whose errors could not be attributed to a stage.
//!
//! VSOP87A is heliocentric, so a planet's geocentric vector is its own
//! less the Earth's, and the Sun's is the Earth's reversed. ELP2000-82B
//! is geocentric already.
//!
//! # Speeds are differentiated, not differenced
//!
//! Every rate is the analytic derivative of the series. A finite
//! difference loses digits exactly where the answer matters — at a
//! station, where the rate passes through zero and its sign decides
//! whether a planet is called retrograde — and the baseline engine
//! detected retrogression that way, which was a defect.
//!
//! # The time scale is honoured, not assumed
//!
//! The theories are stated in dynamical time, and a request may be in
//! UT1 — the scale of civil time, which is where a birth instant comes
//! from. The completion passes the scale through rather than converting
//! it, so a provider that ignored it would be seventy seconds wrong
//! today and minutes wrong at the edges of the span. The Moon moves
//! 0.01 degrees in seventy seconds, which is twenty seconds of tithi.
//!
//! The conversion uses the SDK's own Delta T rather than a second copy
//! of it, because two tables of the same quantity are two tables that
//! can disagree.
//!
//! # The Moon carries its bija
//!
//! ELP2000-82B is fitted to DE200/LE200 and drifts against a modern
//! ephemeris by 19.4 arcseconds over six centuries, which is 44 seconds
//! of tithi. ADR-0027's quadratic correction removes most of it for
//! twenty-four bytes. It is applied here, it is declared in the
//! capabilities, and [`Builtin::without_bija`] turns it off for a
//! consumer who wants the theory exactly as its authors published it.

use teistro_astro::DeltaTModel;
use teistro_astro::scale::tt_of;
use teistro_core::math;
use teistro_core::quantity::{JulianDay, Ut1};
use teistro_core::settings::Tier;
use teistro_port_ephemeris::{
    Astronomy, Body, Capabilities, Cell, CellStatus, Centre, Coordinates, Corrections,
    DistanceUnit, EphemerisKind, EphemerisProvider, Equinox, Frame, Identity, Overrides,
    PositionColumns, PositionRequest, ProviderError, Source, SpeedModel, TimeScale, Zodiac,
    validate,
};

use crate::elp;
use crate::fitted;
use crate::series::{self, DAYS_PER_MILLENNIUM, millennia};
use crate::tables;

/// Julian days in the century ELP's time argument counts.
const DAYS_PER_CENTURY: f64 = 36_525.0;

/// Kilometres in an astronomical unit, IAU 2012.
const KM_PER_AU: f64 = 149_597_870.7;

/// Arcseconds in a degree.
const ARCSEC_PER_DEGREE: f64 = 3_600.0;

/// The span the tiers were measured over, and so the span they are
/// claimed for: 1800 to 2400 (`03-design/builtin-ephemeris-measured.md`),
/// as civil days: 1800-01-01 00:00 to 2400-01-01 00:00 UT, the six
/// hundred years 1800 to 2399 whole (SR-136, C2240).
///
/// The sweeps that measured the tiers ran every thirty days from noon on
/// 1800-01-01, so the half day either side of them is no less measured
/// than the noon itself: the theories are analytic and smooth there, and
/// the one fitted body, Pluto, is carried past its fit by
/// [`PLUTO_REACH_DAYS`] under a measured bound. A span opening at noon
/// left the first and last civil days half answered, which a calendar
/// cannot use.
///
/// Outside it the theories still evaluate, and their error grows in a way
/// nothing has measured — so a request outside is refused rather than
/// answered with a number nobody can put a bound on.
pub const JD_RANGE: (f64, f64) = (2_378_496.5, 2_597_641.5);

/// How far Pluto's fit is carried past its own span: a day, which holds
/// the half day between the fit's noon start and [`JD_RANGE`]'s midnight
/// with the dynamical scale's lead on UT to spare (C2241). The carry's
/// error is measured in `tests/provider.rs`.
pub const PLUTO_REACH_DAYS: f64 = 1.0;

/// The bodies the built-in ephemeris computes.
///
/// Rahu is here under both its names — the mean node and the true one —
/// because a Vedic chart has nine grahas and two of them are the nodes.
/// Ketu is not a body: it is Rahu's opposite point, which the chart layer
/// derives.
///
/// Pluto is here on different terms from the rest: it has no published
/// series to truncate, so it is **fitted** rather than derived
/// (`03-design/pluto-measured.md`, ADR-0008). What it costs and what it
/// is worth are per tier and published, like everything else.
///
/// The osculating apogee is here on terms of its own again: it needs the
/// Earth-Moon mass parameter, which is a constant *neither theory
/// carries*, because an osculating element is a two-body orbit and a
/// two-body orbit needs a mass. ADR-0008 refused it rather than guess
/// one; `GM_EARTH_MOON` is that constant sourced, cited and checked
/// against the mass ratio it implies.
const BODIES: [Body; 14] = [
    Body::Sun,
    Body::Moon,
    Body::Mercury,
    Body::Venus,
    Body::Mars,
    Body::Jupiter,
    Body::Saturn,
    Body::Uranus,
    Body::Neptune,
    Body::Pluto,
    Body::MeanNode,
    Body::TrueNode,
    Body::MeanApogee,
    Body::OsculatingApogee,
];

/// The built-in analytic ephemeris.
///
/// ```
/// use teistro_ephemeris_builtin::provider::Builtin;
/// use teistro_port_ephemeris::EphemerisProvider;
///
/// let provider = Builtin::new();
/// assert!(provider.capabilities().deterministic);
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Builtin {
    /// Whether the Moon's mean longitude carries ADR-0027's correction.
    bija: bool,
    /// Whether the Moon and the Earth are answered from fitted series
    /// ([`crate::fitted`]) rather than from their theories at every
    /// instant.
    fitted: bool,
}

/// The provider as it should normally be used: [`Builtin::new`]. A
/// derived default would have been the theory without its bija and with
/// the Moon summed at every instant, which nobody asks for by writing
/// `default()`.
impl Default for Builtin {
    fn default() -> Builtin {
        Builtin::new()
    }
}

impl Builtin {
    /// The provider as it should normally be used, with the bija applied.
    ///
    /// ```
    /// # use teistro_ephemeris_builtin::provider::Builtin;
    /// # use teistro_port_ephemeris::{
    /// #     Body, Centre, Coordinates, Corrections, EphemerisProvider, Equinox, Frame, PositionRequest,
    /// #     TimeScale, Zodiac,
    /// # };
    /// #
    /// # let frame = Frame {
    /// #     centre: Centre::Geocentric,
    /// #     equinox: Equinox::J2000,
    /// #     coordinates: Coordinates::Ecliptic,
    /// #     zodiac: Zodiac::Tropical,
    /// #     corrections: Corrections::GEOMETRIC,
    /// # };
    ///
    /// // The Sun at J2000, geometric and geocentric: 280.378 degrees.
    /// let request = PositionRequest::new(&[2_451_545.0], TimeScale::Tt, &[Body::Sun], frame);
    /// let sun = Builtin::new().positions(&request)?.at(0, 0).ok_or("a cell")?;
    /// assert!((sun.lon - 280.378).abs() < 1e-3);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub const fn new() -> Builtin {
        Builtin {
            bija: true,
            fitted: true,
        }
    }

    /// The same provider with the Moon and the Earth summed from their
    /// theories at every instant asked, rather than answered from fitted
    /// series ([`crate::fitted`]).
    ///
    /// For a consumer checking the fit, or reproducing the theories to
    /// the last bit. It is several times slower for an almanac, and
    /// differs by less than the resolution of the instant asked.
    ///
    /// ```
    /// # use teistro_ephemeris_builtin::provider::Builtin;
    /// # use teistro_port_ephemeris::{
    /// #     Body, Centre, Coordinates, Corrections, EphemerisProvider, Equinox, Frame, PositionRequest,
    /// #     TimeScale, Zodiac,
    /// # };
    /// #
    /// # let frame = Frame {
    /// #     centre: Centre::Geocentric,
    /// #     equinox: Equinox::J2000,
    /// #     coordinates: Coordinates::Ecliptic,
    /// #     zodiac: Zodiac::Tropical,
    /// #     corrections: Corrections::GEOMETRIC,
    /// # };
    ///
    /// let request = PositionRequest::new(&[2_460_000.3], TimeScale::Tt, &[Body::Moon], frame);
    /// let fitted = Builtin::new().positions(&request)?.at(0, 0).ok_or("a cell")?;
    /// let summed = Builtin::new().with_series().positions(&request)?.at(0, 0).ok_or("a cell")?;
    /// assert!((fitted.lon - summed.lon).abs() < 1e-7, "under half a milliarcsecond");
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub const fn with_series(mut self) -> Builtin {
        self.fitted = false;
        self
    }

    /// The instant the theories want, from the instant the request gives,
    /// through the Delta T model the request's conventions name.
    ///
    /// A UT1 request is civil time and the series are dynamical, so the
    /// difference is Delta T — about seventy seconds now and minutes at
    /// the ends of the span. Ignoring it would move the Moon by twenty
    /// seconds of tithi. The model is the request's (`time.delta_t`), so
    /// a per-call patch reaches the theories; the provider kept its own
    /// until the boundary audit found every caller but one ignored it.
    ///
    /// ```
    /// # use teistro_ephemeris_builtin::provider::Builtin;
    /// # use teistro_port_ephemeris::{
    /// #     Body, Centre, Conventions, Coordinates, Corrections, EphemerisProvider, Equinox, Frame,
    /// #     PositionRequest, TimeScale, Zodiac,
    /// # };
    /// #
    /// # let frame = Frame {
    /// #     centre: Centre::Geocentric,
    /// #     equinox: Equinox::J2000,
    /// #     coordinates: Coordinates::Ecliptic,
    /// #     zodiac: Zodiac::Tropical,
    /// #     corrections: Corrections::GEOMETRIC,
    /// # };
    /// use teistro_astro::DeltaTModel;
    ///
    /// // A minute more of Delta T moves the Moon by about half a minute of arc.
    /// let moon = |seconds| -> Result<f64, Box<dyn std::error::Error>> {
    ///     let conventions = Conventions::STANDARD.with_delta_t(DeltaTModel::Custom { seconds });
    ///     let request = PositionRequest::new(&[2_460_000.3], TimeScale::Ut1, &[Body::Moon], frame).under(conventions);
    ///     Ok(Builtin::new().positions(&request)?.at(0, 0).ok_or("a cell")?.lon)
    /// };
    /// assert!(((moon(129.2)? - moon(69.2)?) * 60.0 - 0.5).abs() < 0.1);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    fn dynamical(jd: f64, scale: TimeScale, model: DeltaTModel) -> Result<f64, ProviderError> {
        match scale {
            TimeScale::Tt => Ok(jd),
            TimeScale::Ut1 => {
                let instant = JulianDay::<Ut1>::try_new(jd)
                    .map_err(|error| ProviderError::invalid(error.to_string()))?;
                let (tt, _) = tt_of(instant, model)
                    .map_err(|error| ProviderError::invalid(error.to_string()))?;
                Ok(tt.get())
            }
        }
    }

    /// The theory as its authors published it, with no correction.
    ///
    /// For a consumer reproducing ELP2000-82B itself, and for the
    /// measurement that decided the correction was worth making.
    ///
    /// ```
    /// # use teistro_ephemeris_builtin::provider::Builtin;
    /// # use teistro_port_ephemeris::{
    /// #     Body, Centre, Coordinates, Corrections, EphemerisProvider, Equinox, Frame, PositionRequest,
    /// #     TimeScale, Zodiac,
    /// # };
    /// #
    /// # let frame = Frame {
    /// #     centre: Centre::Geocentric,
    /// #     equinox: Equinox::J2000,
    /// #     coordinates: Coordinates::Ecliptic,
    /// #     zodiac: Zodiac::Tropical,
    /// #     corrections: Corrections::GEOMETRIC,
    /// # };
    ///
    /// // At 2400 the correction is worth arcseconds of the Moon.
    /// let request = PositionRequest::new(&[2_597_000.0], TimeScale::Tt, &[Body::Moon], frame);
    /// let corrected = Builtin::new().positions(&request)?.at(0, 0).ok_or("a cell")?;
    /// let published = Builtin::without_bija().positions(&request)?.at(0, 0).ok_or("a cell")?;
    /// assert!((corrected.lon - published.lon).abs() * 3_600.0 > 1.0);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub const fn without_bija() -> Builtin {
        Builtin {
            bija: false,
            fitted: true,
        }
    }

    /// Which tier is compiled in.
    ///
    /// ```
    /// use teistro_ephemeris_builtin::provider::Builtin;
    /// use teistro_ephemeris_builtin::tables::TIER;
    ///
    /// // The tier the tables were compiled from, in the settings' spelling.
    /// assert_eq!(Builtin::tier().key(), TIER.to_ascii_uppercase());
    /// ```
    #[must_use]
    pub fn tier() -> Tier {
        match tables::TIER {
            "compact" => Tier::Compact,
            "full" => Tier::Full,
            _ => Tier::Standard,
        }
    }

    /// The Earth's heliocentric position and rate, astronomical units and
    /// astronomical units a day: from its fitted series unless the
    /// theory was asked for at every instant.
    fn earth(self, jd: f64) -> Option<([f64; 3], [f64; 3])> {
        if !self.fitted {
            return Builtin::heliocentric("Earth", jd);
        }
        let (_, coordinates) = tables::PLANETS.iter().find(|(body, _)| *body == "Earth")?;
        let position = |at: f64| {
            let t = millennia(at);
            coordinates.each_ref().map(|terms| series::sum(terms, t))
        };
        fitted::earth(jd, position).or_else(|| Builtin::heliocentric("Earth", jd))
    }

    /// A body's heliocentric position and rate, whether it comes from a
    /// truncated series, a fit of one, or a fitted table.
    ///
    /// One function rather than two call sites, so the subtraction of the
    /// Earth that turns a heliocentric vector into a geocentric one is
    /// written once and Pluto cannot drift from the planets it sits
    /// beside. A planet is fitted for a request that sweeps
    /// ([`fitted::planet`]) when its instants, `spacing` days apart on
    /// average, are close enough to repay the fit ([`fitted::repays`]),
    /// unless the theory was asked for at every instant. `spacing` is
    /// `None` for a request that does not sweep.
    fn heliocentric_of(
        self,
        body: Body,
        jd: f64,
        spacing: Option<f64>,
    ) -> Option<([f64; 3], [f64; 3])> {
        if body == Body::Pluto {
            // Refuses past a day beyond its fit rather than extrapolating:
            // a Chebyshev table does not degrade far past its span, it
            // diverges. The day is measured (`PLUTO_REACH_DAYS`).
            return crate::pluto::PLUTO.at_within(jd, PLUTO_REACH_DAYS);
        }
        let name = series_name(body)?;
        if self.fitted && spacing.is_some_and(|days| fitted::repays(name, days)) {
            let (_, coordinates) = tables::PLANETS.iter().find(|(planet, _)| *planet == name)?;
            let position = |at: f64| {
                let t = millennia(at);
                coordinates.each_ref().map(|terms| series::sum(terms, t))
            };
            if let Some(fitted) = fitted::planet(name, jd, position) {
                return Some(fitted);
            }
        }
        Builtin::heliocentric(name, jd)
    }

    /// A body's heliocentric position and rate, in astronomical units and
    /// astronomical units per day.
    fn heliocentric(name: &str, jd: f64) -> Option<([f64; 3], [f64; 3])> {
        let (_, coordinates) = tables::PLANETS.iter().find(|(body, _)| *body == name)?;
        let t = millennia(jd);
        let mut position = [0.0; 3];
        let mut rate = [0.0; 3];
        for ((slot, speed), terms) in position.iter_mut().zip(&mut rate).zip(coordinates) {
            let (value, per_millennium) = series::sum_and_rate(terms, t);
            *slot = value;
            *speed = per_millennium / DAYS_PER_MILLENNIUM;
        }
        Some((position, rate))
    }

    /// The osculating apogee as a placed cell: where it is, how far away,
    /// and how fast its longitude runs.
    ///
    /// The rate is a half-day central difference, the same the true node
    /// takes and for the same reason — an osculating apse swings by
    /// degrees over a month under the Sun's pull, which is well
    /// conditioned over half a day and has no station to fall into. The
    /// analytic alternative differentiates the eccentricity vector
    /// through the Moon's own rate, which is the derivative of a quotient
    /// of series and buys nothing a consumer can feel.
    fn osculating_apogee_cell(self, jd: f64, source: Source) -> Cell {
        const STEP: f64 = 0.5;
        let longitude_at = |at: f64| {
            let (place, speed) = self.moon(at);
            let (apogee, _) = osculating_apogee(place, speed);
            math::atan2(apogee[1], apogee[0])
        };
        let mut moved = longitude_at(jd + STEP) - longitude_at(jd - STEP);
        while moved > std::f64::consts::PI {
            moved -= std::f64::consts::TAU;
        }
        while moved < -std::f64::consts::PI {
            moved += std::f64::consts::TAU;
        }
        let (position, velocity) = self.moon(jd);
        let (apogee, distance) = osculating_apogee(position, velocity);
        let scale = length(apogee);
        if scale <= 0.0 {
            // A circular osculating orbit has no apse to report. It does
            // not happen for the Moon, and answering zero would be a
            // place rather than a refusal.
            return Cell::failed(CellStatus::NotComputed);
        }
        // A placed point rather than a direction: it carries the distance
        // the orbit puts it at, and takes what anything placed takes.
        let at = apogee.map(|component| component / scale * distance);
        let mut cell = to_cell(at, [0.0; 3], source);
        cell.lon_speed = (moved / (2.0 * STEP)).to_degrees();
        cell
    }

    /// The Moon's geocentric position and rate, in astronomical units
    /// and astronomical units per day.
    ///
    /// Analytic, like the planets'. It began as a half-day central
    /// difference with a stated reason, and the provider kit measured
    /// what that reason cost: 0.036 degrees a day against a bound of
    /// 0.002, because a difference over any step long enough to be well
    /// conditioned returns an average rate and the Moon's own rate swings
    /// by a third across a month. The reason was true and the trade was
    /// not, which is the kind of thing a kit is for.
    fn moon(self, jd: f64) -> ([f64; 3], [f64; 3]) {
        let (km, km_per_day) = if self.fitted {
            fitted::moon(jd)
        } else {
            elp::position_and_rate_from(&tables::MOON_MAIN, &tables::MOON_PERTURBATIONS, jd)
        };
        let mut position = [km[0] / KM_PER_AU, km[1] / KM_PER_AU, km[2] / KM_PER_AU];
        let mut rate = [
            km_per_day[0] / KM_PER_AU,
            km_per_day[1] / KM_PER_AU,
            km_per_day[2] / KM_PER_AU,
        ];
        if self.bija {
            // A rotation about the pole, applied to both. The bija's own
            // rate is arcseconds a century — a hundred-millionth of the
            // Moon's — so the rotation is taken as constant across the
            // instant, which costs the rate far less than the bound.
            let angle = self.bija_radians(jd);
            position = rotate_about_pole(position, angle);
            rate = rotate_about_pole(rate, angle);
        }
        (position, rate)
    }

    /// The bija at an instant, in radians of longitude.
    fn bija_radians(self, jd: f64) -> f64 {
        if !self.bija {
            return 0.0;
        }
        let century = (jd - series::J2000) / DAYS_PER_CENTURY;
        let arcsec: f64 = tables::MOON_BIJA_ARCSEC
            .iter()
            .enumerate()
            .map(|(power, coefficient)| {
                coefficient * math::powi(century, i32::try_from(power).unwrap_or(0))
            })
            .sum();
        (arcsec / ARCSEC_PER_DEGREE).to_radians()
    }
}

/// A direction on the ecliptic at a longitude, as a unit vector.
fn on_the_ecliptic(longitude: f64) -> [f64; 3] {
    let (sin, cos) = math::sin_cos(longitude);
    [cos, sin, 0.0]
}

/// A node or an apogee: a **direction**, not a place.
///
/// The port is explicit that nothing sits at a node — it is where the
/// Moon's orbit crosses the ecliptic — so the distance is zero rather than
/// a nominal figure dressed up as a measurement. No observer sees such a
/// point displaced, which is why the conformance corpus records them
/// identically under every centre.
///
/// Its latitude is zero **in the ecliptic of date**, the plane it is an
/// intersection with, and this cell is in J2000's. So the whole direction
/// is kept, latitude and all: the two ecliptics are tilted by some 47
/// arcseconds a century, and a node carried back with its J2000 latitude
/// dropped reached the ecliptic of date again 0.017 degrees off it in
/// 1800 and 0.04 in 2399, which the conformance corpus's recorded charts
/// found at every tier alike.
fn direction_cell(direction: [f64; 3], rate: f64, source: Source) -> Cell {
    let [x, y, z] = direction;
    Cell {
        lon: math::atan2(y, x).to_degrees().rem_euclid(360.0),
        lat: math::atan2(z, math::hypot(x, y)).to_degrees(),
        dist: 0.0,
        lon_speed: rate.to_degrees(),
        lat_speed: 0.0,
        dist_speed: 0.0,
        status: CellStatus::Ok,
        source,
    }
}

/// The Earth-Moon system's gravitational parameter, in astronomical
/// units cubed per day squared.
///
/// **The only constant in this crate that comes from neither theory.**
/// VSOP87 and ELP2000-82B are kinematic: they say where a body is, not
/// what holds it there. An *osculating* element is the two-body orbit
/// that matches a position and a velocity at an instant, and a two-body
/// orbit needs a mass. ADR-0008 refused the osculating apogee rather than
/// guess one; this is that constant sourced rather than guessed.
///
/// `GM(Earth)` is 3.986004418e14 m³/s² (IERS Conventions 2010, table
/// 1.1), `GM(Moon)` is 4.902800118e12 (JPL DE440), and the astronomical
/// unit is 1.495978707e11 m exactly (IAU 2012 Resolution B2). The
/// Earth-Moon mass ratio those two imply is 81.3005695, which reproduces
/// DE440's own 81.30056907 to eight digits — the check that the pair
/// belongs to one system rather than to two.
const GM_EARTH_MOON: f64 = 8.997_011_533_253_215e-10;

/// The scalar product.
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0].mul_add(b[0], a[1].mul_add(b[1], a[2] * b[2]))
}

/// A vector's length.
fn length(v: [f64; 3]) -> f64 {
    dot(v, v).sqrt()
}

/// The vector product, which both halves of a node need.
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// The ascending node of the Moon's osculating orbit, as a direction in
/// the frame `pole` is given in.
///
/// The orbit's plane is fixed by `r x v`, and the line of nodes is where
/// that plane meets **the ecliptic that `pole` is the pole of** — `pole x
/// h`, pointing at the ascending crossing. It needs no mass parameter and
/// no element solution: the position and the velocity are the orbit's
/// orientation.
///
/// *Which* ecliptic is not a detail. The node is an intersection of two
/// planes, so tilting the reference plane slides it along the orbit, and
/// the ecliptic of date turns about 47 arcseconds a century away from
/// J2000's. Divided by the sine of the orbit's five-degree inclination
/// that is some 520 arcseconds a century of node, and cutting against the
/// wrong plane put this 2044 arcseconds out by 2400 — against a mean node
/// from the same crate that was right to 0.985, because the mean node
/// already took its longitude of date and carried the direction back.
fn true_node(position: [f64; 3], velocity: [f64; 3], pole: [f64; 3]) -> [f64; 3] {
    cross(pole, cross(position, velocity))
}

/// The apogee of the Moon's osculating orbit: the direction of it, and
/// how far away it is.
///
/// The **eccentricity vector** points at perigee and its length is the
/// eccentricity, so apogee is its opposite; the semi-major axis comes
/// from vis-viva, and the two together give the apogee's distance,
/// `a(1 + e)`. That distance is why the port calls this body *placed*
/// where it calls a node a direction: a node is an intersection and has
/// nowhere to be, but the apogee is a point on the orbit, at the orbit's
/// own distance, and light leaves it like anything else.
///
/// Unlike a node it needs **no reference plane**. A node is where two
/// planes meet, so tilting one slides it along the orbit — which cost
/// this crate 2044 arcseconds until it was measured. An apse is a
/// direction in space, and a direction simply precesses.
fn osculating_apogee(position: [f64; 3], velocity: [f64; 3]) -> ([f64; 3], f64) {
    let r = length(position);
    let speed_squared = dot(velocity, velocity);
    let radial = dot(position, velocity);
    // e = ((v² − μ/r) r − (r·v) v) / μ
    let mut eccentricity = [0.0; 3];
    let outward = speed_squared - GM_EARTH_MOON / r;
    for ((slot, place), speed) in eccentricity.iter_mut().zip(position).zip(velocity) {
        *slot = outward.mul_add(place, -(radial * speed)) / GM_EARTH_MOON;
    }
    // Vis-viva: 1/a = 2/r − v²/μ.
    let semi_major = 1.0 / (2.0 / r - speed_squared / GM_EARTH_MOON);
    let apogee = eccentricity.map(|component| -component);
    (apogee, semi_major * (1.0 + length(eccentricity)))
}

/// The pole of the mean ecliptic of date, in the J2000 coordinates the
/// provider answers in, by the same rotation the Moon's own position
/// takes.
fn ecliptic_pole_of_date(jd: f64) -> [f64; 3] {
    elp::to_j2000([0.0, 0.0, 1.0], jd)
}

/// Turns a vector about the ecliptic pole, which is what adjusting a
/// mean longitude does.
fn rotate_about_pole(v: [f64; 3], angle: f64) -> [f64; 3] {
    let (sin, cos) = math::sin_cos(angle);
    [v[0] * cos - v[1] * sin, v[0] * sin + v[1] * cos, v[2]]
}

/// A rectangular position and rate as the port's spherical cell.
///
/// The rates are the exact derivatives of the spherical coordinates,
/// not a difference of two conversions.
fn to_cell(position: [f64; 3], rate: [f64; 3], source: Source) -> Cell {
    let [x, y, z] = position;
    let [dx, dy, dz] = rate;
    let flat = x * x + y * y;
    let distance = (flat + z * z).sqrt();
    let flat_length = flat.sqrt();
    let radial = if distance == 0.0 {
        0.0
    } else {
        (x * dx + y * dy + z * dz) / distance
    };
    let lon_speed = if flat == 0.0 {
        0.0
    } else {
        (x * dy - y * dx) / flat
    };
    let lat_speed = if flat_length == 0.0 || distance == 0.0 {
        0.0
    } else {
        dz.mul_add(flat, -(z * (x * dx + y * dy))) / (distance * distance * flat_length)
    };
    Cell {
        lon: math::atan2(y, x).to_degrees().rem_euclid(360.0),
        lat: math::asin(z / distance).to_degrees(),
        dist: distance,
        lon_speed: lon_speed.to_degrees(),
        lat_speed: lat_speed.to_degrees(),
        dist_speed: radial,
        status: CellStatus::Ok,
        source,
    }
}

/// The frame the theories are stated in, and the only one this provider
/// answers in.
fn native_frame() -> Frame {
    Frame {
        centre: Centre::Geocentric,
        equinox: Equinox::J2000,
        coordinates: Coordinates::Ecliptic,
        zodiac: Zodiac::Tropical,
        corrections: Corrections::GEOMETRIC,
    }
}

/// The mean days between a request's instants, first to last; `0` for
/// one instant or none, which a bisection asks again and again nearby.
fn mean_spacing(jds: &[f64]) -> f64 {
    let (low, high) = jds
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), jd| {
            (low.min(*jd), high.max(*jd))
        });
    let Some(gaps) = jds.len().checked_sub(1).filter(|gaps| *gaps > 0) else {
        return 0.0;
    };
    #[expect(
        clippy::cast_precision_loss,
        reason = "a count of instants is far below 2^53"
    )]
    let gaps = gaps as f64;
    (high - low) / gaps
}

/// The VSOP87 name for a body the port names.
fn series_name(body: Body) -> Option<&'static str> {
    match body {
        Body::Mercury => Some("Mercury"),
        Body::Venus => Some("Venus"),
        Body::Mars => Some("Mars"),
        Body::Jupiter => Some("Jupiter"),
        Body::Saturn => Some("Saturn"),
        Body::Uranus => Some("Uranus"),
        Body::Neptune => Some("Neptune"),
        _ => None,
    }
}

impl EphemerisProvider for Builtin {
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            identity: Identity {
                name: String::from("teistro-builtin"),
                version: String::from(env!("CARGO_PKG_VERSION")),
                data_version: format!(
                    "VSOP87A/CDS-VI-81 + ELP2000-82B/CDS-VI-79{}{}",
                    if self.bija { " + bija" } else { "" },
                    if self.fitted { " + fitted" } else { "" }
                ),
                tier: Some(Builtin::tier()),
                data_hashes: Vec::new(),
            },
            jd_range: JD_RANGE,
            bodies: BODIES.to_vec(),
            native_frame: native_frame(),
            astronomy: Astronomy::Modern,
            speeds: true,
            speed_model: SpeedModel::Derivative,
            distance_unit: DistanceUnit::AstronomicalUnits,
            overrides: Overrides::NONE,
            ayanamshas: Vec::new(),
            // The tables are constants and the arithmetic is `f64` in a
            // fixed order, so the same request gives the same bits on
            // every architecture (ADR-0022).
            deterministic: true,
            native: false,
        }
    }

    fn positions(&self, request: &PositionRequest<'_>) -> Result<PositionColumns, ProviderError> {
        let capabilities = self.capabilities();
        validate(&capabilities, request)?;
        let frame = native_frame();
        if request.frame != frame {
            return Err(ProviderError::unsupported(format!(
                "the built-in ephemeris answers only in {}, and the SDK's completion \
                 takes it from there",
                frame.key()
            )));
        }
        let source = Source {
            kind: EphemerisKind::Analytic,
            tier: Some(Builtin::tier()),
        };
        let mut columns = PositionColumns::new(request.jds.len(), request.bodies.len(), frame);
        // Read from the request alone, so its answer stays the request's.
        let spacing = request.sweep.then(|| mean_spacing(request.jds));
        for (jd_index, jd) in request.jds.iter().enumerate() {
            // The scale is converted once an instant, not once a body.
            let dynamical = Builtin::dynamical(*jd, request.scale, request.conventions.delta_t)?;
            // The Earth is subtracted from every planet, so it too is
            // computed once an instant rather than once a body.
            let earth = capabilities
                .covers(*jd)
                .then(|| self.earth(dynamical))
                .flatten();
            for (body_index, body) in request.bodies.iter().enumerate() {
                let cell = match (earth, body) {
                    (None, _) => Cell::failed(CellStatus::OutOfRange),
                    (Some((earth_position, earth_rate)), Body::Sun) => to_cell(
                        [-earth_position[0], -earth_position[1], -earth_position[2]],
                        [-earth_rate[0], -earth_rate[1], -earth_rate[2]],
                        source,
                    ),
                    (Some(_), Body::Moon) => {
                        let (position, rate) = self.moon(dynamical);
                        to_cell(position, rate, source)
                    }
                    (Some(_), Body::MeanNode | Body::MeanApogee) => {
                        let arguments = elp::Arguments::at(dynamical);
                        let coefficients = if *body == Body::MeanNode {
                            arguments.w3
                        } else {
                            arguments.w2
                        };
                        let (mut longitude, rate) = arguments.mean_longitude(coefficients);
                        // The apogee is half a turn from the perigee,
                        // which is what the theory carries.
                        if *body == Body::MeanApogee {
                            longitude += std::f64::consts::PI;
                        }
                        // The mean longitudes are of date; the direction
                        // reaches J2000 by the path the Moon's own
                        // position takes.
                        let rotated = elp::to_j2000(on_the_ecliptic(longitude), dynamical);
                        direction_cell(rotated, rate, source)
                    }
                    (Some(_), Body::TrueNode) => {
                        // The node's own motion is a wobble of about half
                        // a month, so a difference over a day is well
                        // conditioned and there is no station to fall in.
                        const STEP: f64 = 0.5;
                        let (position, velocity) = self.moon(dynamical);
                        let at = |jd: f64| {
                            let (p, v) = self.moon(jd);
                            let node = true_node(p, v, ecliptic_pole_of_date(jd));
                            math::atan2(node[1], node[0])
                        };
                        let before = at(dynamical - STEP);
                        let after = at(dynamical + STEP);
                        let mut moved = after - before;
                        while moved > std::f64::consts::PI {
                            moved -= std::f64::consts::TAU;
                        }
                        while moved < -std::f64::consts::PI {
                            moved += std::f64::consts::TAU;
                        }
                        direction_cell(
                            true_node(position, velocity, ecliptic_pole_of_date(dynamical)),
                            moved / (2.0 * STEP),
                            source,
                        )
                    }
                    (Some(_), Body::OsculatingApogee) => {
                        self.osculating_apogee_cell(dynamical, source)
                    }
                    (Some((earth_position, earth_rate)), other) => {
                        { self.heliocentric_of(*other, dynamical, spacing) }.map_or(
                            Cell::failed(CellStatus::UnsupportedBody),
                            |(p, r)| {
                                let mut position = [0.0; 3];
                                let mut rate = [0.0; 3];
                                for (index, slot) in position.iter_mut().enumerate() {
                                    *slot = p.get(index).copied().unwrap_or(0.0)
                                        - earth_position.get(index).copied().unwrap_or(0.0);
                                }
                                for (index, slot) in rate.iter_mut().enumerate() {
                                    *slot = r.get(index).copied().unwrap_or(0.0)
                                        - earth_rate.get(index).copied().unwrap_or(0.0);
                                }
                                to_cell(position, rate, source)
                            },
                        )
                    }
                };
                columns.set_at(jd_index, body_index, cell);
            }
        }
        Ok(columns)
    }
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    #![allow(clippy::unwrap_used, reason = "tests fail by panicking")]

    use super::*;

    #[test]
    fn each_variant_changes_only_what_it_names() {
        let normal = Builtin::new();
        assert_eq!(format!("{:?}", Builtin::default()), format!("{normal:?}"));
        let (series, plain) = (normal.with_series(), Builtin::without_bija());
        assert!(normal.fitted && !series.fitted && series.bija);
        assert!(!plain.bija && plain.fitted);
        // A UT1 instant reaches the theories through the Delta T model
        // the request names; a TT instant does not.
        let jd = 2_451_545.0;
        let pinned = DeltaTModel::EspenakMeeus2006;
        let tt = |scale, model| Builtin::dynamical(jd, scale, model).unwrap();
        assert_ne!(
            tt(TimeScale::Ut1, DeltaTModel::TableThenModel),
            tt(TimeScale::Ut1, pinned)
        );
        assert_eq!(
            tt(TimeScale::Tt, DeltaTModel::TableThenModel),
            tt(TimeScale::Tt, pinned)
        );
        assert!(Builtin::dynamical(f64::NAN, TimeScale::Ut1, pinned).is_err());
    }
}
