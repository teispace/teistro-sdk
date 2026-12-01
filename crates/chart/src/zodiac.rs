//! The zodiac a chart is computed in, and the frame it asks the provider
//! for.
//!
//! A chart has **one** ayanamsha value, and the grahas and the cusps are
//! both measured from it. That is not a convenience: a placement compares
//! a graha's longitude with a bhava's boundary, so if the provider
//! computed the graha sidereally with *its* ayanamsha while the SDK
//! computed the cusps with *its own*, the comparison would be between two
//! different zodiacs and every placement near a boundary would be a coin
//! toss.
//!
//! So the chart never asks a provider for a sidereal frame. It asks for
//! the tropical one, computes the ayanamsha once through
//! `astro::ayanamsha` — which handles a custom ayanamsha as well as a
//! catalogued one, where the port's `Zodiac` cannot — and shifts. The
//! corpus says the recording engine does the same: over its 55 charts and
//! 550 bodies, `sidereal = tropical - ayanamsha` to the last bit, with one
//! value per chart.
//!
//! The one value comes from the provider instead where a classical
//! astronomy **defines** it ([`ChartZodiac::defined`]): the text's own
//! precession has no catalogue value to agree with.

use serde::{Deserialize, Serialize};
use teistro_astro::ayanamsha;
use teistro_astro::completion::Completion;
use teistro_astro::delta_t::DeltaTModel;
use teistro_astro::precession::PrecessionModel;
use teistro_astro::sidereal::Zodiac as SearchZodiac;
use teistro_core::error::Error;
use teistro_core::quantity::{JulianDay, Tt};
use teistro_core::settings::{
    AyanamshaBasis, AyanamshaChoice, Centre, Coordinates as CoordinatesKnob, Equinox, Positions,
    Settings, Zodiac as ZodiacKnob,
};
use teistro_port_ephemeris::{
    Centre as FrameCentre, Coordinates, Corrections, EphemerisProvider, Equinox as FrameEquinox,
    Frame, TimeScale, Zodiac,
};

/// The chart's zodiac as a search reads it ([`ChartZodiac::searched`]).
///
/// ```
/// use teistro_astro::completion::Completion;
/// use teistro_astro::delta_t::DeltaTModel;
/// use teistro_astro::precession::PrecessionModel;
/// use teistro_chart::{sample, zodiac::ChartZodiac};
/// use teistro_core::quantity::{JulianDay, Tt};
/// use teistro_port_ephemeris::TestProvider;
///
/// let provider = TestProvider::new();
/// let settings = sample::resolved().settings;
/// let completion = Completion::new(&provider, settings.provider.overrides, DeltaTModel::default());
/// let at = JulianDay::<Tt>::literal(sample::INSTANT.get());
/// let searched = ChartZodiac::searched(&completion, &settings, at, (PrecessionModel::default(), DeltaTModel::default()))?;
/// // A modern provider is asked for the tropical frame and shifted.
/// assert_eq!(searched.frame, searched.chart.request);
/// # Ok::<(), teistro_core::error::Error>(())
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Searched {
    /// The chart's zodiac itself, for a reading that needs its one value
    /// (a lagna).
    pub chart: ChartZodiac,
    /// The frame to ask the completion for.
    pub frame: Frame,
    /// The shift to apply to what the frame answers, instant by instant.
    pub zodiac: SearchZodiac,
}

/// The half-width of the central difference a zodiac's rate is taken
/// over, days: far inside the shortest nutation term's period.
const RATE_STEP_DAYS: f64 = 0.01;

/// The frame a position is asked in under the settings: the tropical
/// zodiac, whatever the chart's own is, with every frame knob
/// (`frame.centre`, `frame.positions`, `frame.equinox`,
/// `frame.coordinates`) mapped onto the port's frame.
///
/// Each match names every value core has but the root's; the knobs are
/// non-exhaustive, so the root's arm is the wildcard, and a value core
/// adds before this crate learns it reads as the root's.
///
/// ```
/// use teistro_chart::zodiac::position_frame;
/// use teistro_core::settings::{Equinox, Positions, SettingsPatch, root};
/// use teistro_port_ephemeris::{Equinox as PortEquinox, Frame};
///
/// // The root is the canonical frame: apparent, ecliptic, true equinox of date.
/// assert_eq!(position_frame(&root()), Frame::CANONICAL);
/// let mut patch = SettingsPatch::default();
/// patch.frame.positions = Some(Positions::Astrometric);
/// patch.frame.equinox = Some(Equinox::J2000);
/// let frame = position_frame(&root().patched(&patch));
/// assert_eq!(frame.equinox, PortEquinox::J2000);
/// assert!(frame.corrections.light_time && !frame.corrections.aberration);
/// ```
#[must_use]
pub fn position_frame(settings: &Settings) -> Frame {
    let frame = &settings.frame;
    let (light_time, aberration, deflection) = match frame.positions {
        Positions::True => (false, false, false),
        Positions::Astrometric => (true, false, false),
        Positions::NoDeflection => (true, true, false),
        Positions::NoAberration => (true, false, true),
        // `APPARENT`, the root's.
        _ => (true, true, true),
    };
    let (equinox, nutation) = match frame.equinox {
        Equinox::MeanOfDate => (FrameEquinox::OfDate, false),
        // A fixed equinox has no nutation to apply.
        Equinox::J2000 => (FrameEquinox::J2000, false),
        // `TRUE_OF_DATE`, the root's.
        _ => (FrameEquinox::OfDate, true),
    };
    Frame {
        centre: match frame.centre {
            Centre::Topocentric => FrameCentre::Topocentric,
            Centre::Heliocentric => FrameCentre::Heliocentric,
            Centre::Barycentric => FrameCentre::Barycentric,
            // `GEOCENTRIC`, the root's.
            _ => FrameCentre::Geocentric,
        },
        equinox,
        coordinates: match frame.coordinates {
            CoordinatesKnob::Equatorial => Coordinates::Equatorial,
            // `ECLIPTIC`, the root's.
            _ => Coordinates::Ecliptic,
        },
        zodiac: Zodiac::Tropical,
        corrections: Corrections {
            light_time,
            aberration,
            deflection,
            nutation,
        },
    }
}

/// The frame every sign reader asks for: [`position_frame`], refused
/// where it leaves the ecliptic of date on which a sign, a nakshatra and
/// a panchanga limb are defined (`03-design/frame-knobs.md` §3.2, C2436).
/// The one place the rule is kept, so no reader can forget it.
///
/// ```
/// use teistro_chart::zodiac::sign_frame;
/// use teistro_core::error::Status;
/// use teistro_core::settings::{Coordinates, SettingsPatch, Zodiac, root};
///
/// assert!(sign_frame(&root()).is_ok());
/// let mut patch = SettingsPatch::default();
/// patch.frame.zodiac = Some(Zodiac::Tropical);
/// patch.frame.coordinates = Some(Coordinates::Equatorial);
/// let refused = sign_frame(&root().patched(&patch)).unwrap_err();
/// assert_eq!((refused.status, refused.field()), (Status::Unsupported, Some("settings.frame.coordinates")));
/// ```
///
/// # Errors
///
/// `UNSUPPORTED` at `settings.frame.equinox` for `J2000` and at
/// `settings.frame.coordinates` for `EQUATORIAL`.
pub fn sign_frame(settings: &Settings) -> Result<Frame, Error> {
    let frame = &settings.frame;
    if frame.equinox == Equinox::J2000 {
        return Err(Error::unsupported(
            "a sign, a nakshatra and a panchanga limb are defined on the equinox of date; \
             J2000 serves positions alone (set frame.equinox to TRUE_OF_DATE or MEAN_OF_DATE)",
        )
        .with_field("settings.frame.equinox"));
    }
    if frame.coordinates == CoordinatesKnob::Equatorial {
        return Err(Error::unsupported(
            "a sign, a nakshatra and a panchanga limb are ecliptic longitudes; \
             equatorial coordinates serve positions alone (set frame.coordinates to ECLIPTIC)",
        )
        .with_field("settings.frame.coordinates"));
    }
    Ok(position_frame(settings))
}

/// The zodiac of one chart: what to ask the provider for, and how far to
/// shift what comes back.
///
/// ```
/// use teistro_chart::zodiac::ChartZodiac;
/// use teistro_port_ephemeris::{Frame, Zodiac};
///
/// let tropical = ChartZodiac { request: Frame::CANONICAL, offset_deg: 0.0, ayanamsha: None };
/// assert_eq!(tropical.request.zodiac, Zodiac::Tropical);
/// assert!(!tropical.is_sidereal());
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct ChartZodiac {
    /// The frame to ask the provider for. Always tropical, so that the
    /// grahas and the cusps are shifted by the same value.
    pub request: Frame,
    /// Degrees to subtract from a tropical longitude to reach the
    /// chart's zodiac. Zero for a tropical chart.
    pub offset_deg: f64,
    /// The ayanamsha the offset came from, for the stamp; `None` for a
    /// tropical chart.
    pub ayanamsha: Option<AyanamshaChoice>,
}

impl ChartZodiac {
    /// The zodiac a profile's frame settings describe at an instant.
    ///
    /// ```
    /// use teistro_astro::delta_t::DeltaTModel;
    /// use teistro_astro::precession::PrecessionModel;
    /// use teistro_chart::{sample, zodiac::ChartZodiac};
    /// use teistro_core::quantity::{JulianDay, Tt};
    /// use teistro_port_ephemeris::Zodiac;
    ///
    /// let settings = sample::resolved().settings;
    /// let at = JulianDay::<Tt>::literal(sample::INSTANT.get());
    /// let zodiac = ChartZodiac::of(&settings, at, PrecessionModel::default(), DeltaTModel::default())?;
    /// assert!(zodiac.is_sidereal());
    /// // Lahiri's ayanamsha in 2024, a little over 24°; the provider is still
    /// // asked for the tropical frame.
    /// assert!((24.0..24.4).contains(&zodiac.offset_deg));
    /// assert_eq!(zodiac.request.zodiac, Zodiac::Tropical);
    /// # Ok::<(), teistro_core::error::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// A sidereal zodiac whose ayanamsha the catalogue cannot evaluate at
    /// this instant, which `astro::ayanamsha` reports with the member and
    /// the span it holds.
    pub fn of(
        settings: &Settings,
        at: JulianDay<Tt>,
        precession: PrecessionModel,
        delta_t: DeltaTModel,
    ) -> Result<ChartZodiac, Error> {
        let frame = &settings.frame;
        let request = sign_frame(settings)?;
        let (offset_deg, ayanamsha) = if frame.zodiac == ZodiacKnob::Tropical {
            (0.0, None)
        } else {
            // `Basis` is the knob's own type, so the frame's choice is
            // the argument. Mapping it by hand would send a variant core
            // adds later silently to the mean value, where passing it
            // through makes that a compile error in the one match on it.
            let value = ayanamsha::value_deg(
                &frame.ayanamsha,
                at,
                frame.ayanamsha_basis,
                precession,
                delta_t,
            )?;
            (value, Some(frame.ayanamsha))
        };
        Ok(ChartZodiac {
            request,
            offset_deg,
            ayanamsha,
        })
    }

    /// The zodiac a provider **defines**, and its rate, where it does:
    /// a classical astronomy naming the chart's own ayanamsha member
    /// (`Completion::defines_ayanamsha`). `None` where the catalogue
    /// gives the zodiac, which [`ChartZodiac::of`] answers.
    ///
    /// Over the Surya Siddhanta naming `SURYASIDDHANTA` this is the
    /// text's precession (III.9 to 12), not the catalogue member of that
    /// name, which is zero in the year 499 and carried by modern
    /// precession: the two stand about 1.6° apart today, and a chart
    /// whose grahas are the text's must be measured in the text's
    /// zodiac or every one of them moves by that much
    /// (`03-design/classical-chart-measured.md`). The rate is the same
    /// central difference [`ChartZodiac::rate_deg_per_day`] takes, over
    /// the provider's values.
    ///
    /// ```
    /// use teistro_astro::completion::Completion;
    /// use teistro_astro::delta_t::DeltaTModel;
    /// use teistro_chart::{sample, zodiac::ChartZodiac};
    /// use teistro_core::quantity::{JulianDay, Tt};
    /// use teistro_port_ephemeris::TestProvider;
    ///
    /// let provider = TestProvider::new();
    /// let settings = sample::resolved().settings;
    /// let completion = Completion::new(&provider, settings.provider.overrides, DeltaTModel::default());
    /// let at = JulianDay::<Tt>::literal(sample::INSTANT.get());
    /// // The test provider is a modern one: the catalogue gives the zodiac.
    /// assert!(ChartZodiac::defined(&completion, &settings, at)?.is_none());
    /// # Ok::<(), teistro_core::error::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// The provider's refusal of an instant, or `native-only` over a
    /// provider that does not list the member.
    pub fn defined<P: EphemerisProvider + ?Sized>(
        completion: &Completion<'_, P>,
        settings: &Settings,
        at: JulianDay<Tt>,
    ) -> Result<Option<(ChartZodiac, f64)>, Error> {
        let frame = &settings.frame;
        let AyanamshaChoice::Catalogued { id } = frame.ayanamsha else {
            return Ok(None);
        };
        if frame.zodiac == ZodiacKnob::Tropical || !completion.defines_ayanamsha(id)? {
            return Ok(None);
        }
        let value = |days: f64| {
            completion
                .provider()
                .ayanamsha_deg(
                    at.get() + days,
                    TimeScale::Tt,
                    id,
                    frame.ayanamsha_basis,
                    completion.conventions(),
                )
                .map_err(Error::from)
        };
        let rate = (value(RATE_STEP_DAYS)? - value(-RATE_STEP_DAYS)?) / (2.0 * RATE_STEP_DAYS);
        Ok(Some((
            ChartZodiac {
                request: sign_frame(settings)?,
                offset_deg: value(0.0)?,
                ayanamsha: Some(frame.ayanamsha),
            },
            rate,
        )))
    }

    /// The chart's zodiac as a **search** reads it: the zodiac, the frame
    /// to ask the completion for, and the shift to apply to its answers
    /// at each instant.
    ///
    /// Where the catalogue gives the zodiac, the frame is the chart's
    /// tropical request and the shift is the catalogue's ayanamsha under
    /// the chart's basis, evaluated at every instant a search visits.
    /// Where the provider **defines** it ([`ChartZodiac::defined`]), the
    /// frame is the provider's own sidereal zodiac and there is nothing
    /// to shift: the text's longitudes are read as the text gives them.
    /// A search that asked for the tropical frame and shifted it by the
    /// catalogue member of the same name would stand about 1.6° from the
    /// text today, which Nepal's printed nakshatra and yoga ends measured
    /// as two to five hours (`03-design/nepal-day-measured.md`).
    ///
    /// ```
    /// use teistro_astro::completion::Completion;
    /// use teistro_astro::delta_t::DeltaTModel;
    /// use teistro_astro::precession::PrecessionModel;
    /// use teistro_chart::{sample, zodiac::ChartZodiac};
    /// use teistro_core::quantity::{JulianDay, Tt};
    /// use teistro_port_ephemeris::TestProvider;
    ///
    /// let provider = TestProvider::new();
    /// let settings = sample::resolved().settings;
    /// let completion = Completion::new(&provider, settings.provider.overrides, DeltaTModel::default());
    /// let at = JulianDay::<Tt>::literal(sample::INSTANT.get());
    /// let models = (PrecessionModel::default(), DeltaTModel::default());
    /// let searched = ChartZodiac::searched(&completion, &settings, at, models)?;
    /// assert_eq!(searched.chart, ChartZodiac::of(&settings, at, models.0, models.1)?);
    /// # Ok::<(), teistro_core::error::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`ChartZodiac::defined`] and [`ChartZodiac::of`].
    pub fn searched<P: EphemerisProvider + ?Sized>(
        completion: &Completion<'_, P>,
        settings: &Settings,
        at: JulianDay<Tt>,
        models: (PrecessionModel, DeltaTModel),
    ) -> Result<Searched, Error> {
        let chart = match ChartZodiac::defined(completion, settings, at)? {
            Some((chart, _)) => chart,
            None => ChartZodiac::of(settings, at, models.0, models.1)?,
        };
        chart.search(completion, settings.frame.ayanamsha_basis, models)
    }

    /// This zodiac as a search reads it, over a completion: what
    /// [`ChartZodiac::searched`] answers for a zodiac already taken — a
    /// chart document's own, say, whose searches (a return, the Moon's
    /// star) must read the grahas in the zodiac the chart placed them in.
    ///
    /// ```
    /// use teistro_astro::completion::Completion;
    /// use teistro_astro::delta_t::DeltaTModel;
    /// use teistro_astro::precession::PrecessionModel;
    /// use teistro_chart::{sample, zodiac::ChartZodiac};
    /// use teistro_core::quantity::{JulianDay, Tt};
    /// use teistro_port_ephemeris::TestProvider;
    ///
    /// let provider = TestProvider::new();
    /// let settings = sample::resolved().settings;
    /// let completion = Completion::new(&provider, settings.provider.overrides, DeltaTModel::default());
    /// let models = (PrecessionModel::default(), DeltaTModel::default());
    /// let at = JulianDay::<Tt>::literal(sample::INSTANT.get());
    /// // A zodiac already taken, read the way it was placed.
    /// let taken = ChartZodiac::of(&settings, at, models.0, models.1)?;
    /// let searched = taken.search(&completion, settings.frame.ayanamsha_basis, models)?;
    /// assert_eq!(searched.chart, taken);
    /// assert_eq!(searched.frame, taken.request);
    /// # Ok::<(), teistro_core::error::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// `native-only` over a provider that does not list the member.
    pub fn search<P: EphemerisProvider + ?Sized>(
        &self,
        completion: &Completion<'_, P>,
        basis: AyanamshaBasis,
        (precession, delta_t): (PrecessionModel, DeltaTModel),
    ) -> Result<Searched, Error> {
        if let Some(AyanamshaChoice::Catalogued { id }) = self.ayanamsha {
            if completion.defines_ayanamsha(id)? {
                return Ok(Searched {
                    chart: *self,
                    frame: self.request.with_zodiac(Zodiac::sidereal(id)),
                    zodiac: SearchZodiac::of(None, basis, precession, delta_t),
                });
            }
        }
        Ok(Searched {
            chart: *self,
            frame: self.request,
            zodiac: SearchZodiac::of(self.ayanamsha, basis, precession, delta_t),
        })
    }

    /// How fast the chart's zodiac turns against the tropical one at an
    /// instant, degrees a day: the ayanamsha's own rate, which is the
    /// precession's and, under the true basis, the nutation's too; zero for
    /// a tropical chart.
    ///
    /// A graha's motion **in the chart's zodiac** is its tropical motion
    /// less this, which is what a sidereal speed means and what an engine
    /// asked for sidereal positions reports: over the conformance corpus
    /// the tropical rate stood 1e-4 degrees a day from the recorded one in
    /// every body of a chart at once. Taken by a central difference over a
    /// hundredth of a day, far inside the shortest nutation term's period.
    ///
    /// ```
    /// use teistro_astro::delta_t::DeltaTModel;
    /// use teistro_astro::precession::PrecessionModel;
    /// use teistro_chart::{sample, zodiac::ChartZodiac};
    /// use teistro_core::quantity::{JulianDay, Tt};
    ///
    /// let settings = sample::resolved().settings;
    /// let at = JulianDay::<Tt>::literal(sample::INSTANT.get());
    /// let rate = ChartZodiac::rate_deg_per_day(&settings, at, PrecessionModel::default(), DeltaTModel::default())?;
    /// // The precession's 50 arcseconds a year, 3.8e-5 degrees a day, and on
    /// // the root's true basis the nutation's own rate, 4.5e-5 more here.
    /// assert!((8.2e-5..8.5e-5).contains(&rate));
    /// # Ok::<(), teistro_core::error::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`ChartZodiac::of`], at either side of the instant.
    pub fn rate_deg_per_day(
        settings: &Settings,
        at: JulianDay<Tt>,
        precession: PrecessionModel,
        delta_t: DeltaTModel,
    ) -> Result<f64, Error> {
        let frame = &settings.frame;
        if frame.zodiac == ZodiacKnob::Tropical {
            return Ok(0.0);
        }
        let value = |days: f64| {
            ayanamsha::value_deg(
                &frame.ayanamsha,
                JulianDay::<Tt>::literal(at.get() + days),
                frame.ayanamsha_basis,
                precession,
                delta_t,
            )
        };
        Ok((value(RATE_STEP_DAYS)? - value(-RATE_STEP_DAYS)?) / (2.0 * RATE_STEP_DAYS))
    }

    /// A tropical longitude in the chart's zodiac.
    ///
    /// ```
    /// # use teistro_chart::zodiac::ChartZodiac;
    /// # use teistro_port_ephemeris::Frame;
    /// let sidereal = ChartZodiac {
    ///     request: Frame::CANONICAL,
    ///     offset_deg: 23.7,
    ///     ayanamsha: None,
    /// };
    /// assert!((sidereal.of_tropical(23.7) - 0.0).abs() < 1e-12);
    /// // And past the start of the circle rather than into a negative.
    /// assert!((sidereal.of_tropical(10.0) - 346.3).abs() < 1e-12);
    /// ```
    #[must_use]
    pub fn of_tropical(&self, tropical_deg: f64) -> f64 {
        (tropical_deg - self.offset_deg).rem_euclid(360.0)
    }

    /// A longitude of the chart's zodiac back in the tropical one.
    ///
    /// ```
    /// use teistro_chart::zodiac::ChartZodiac;
    /// use teistro_port_ephemeris::Frame;
    ///
    /// let sidereal = ChartZodiac { request: Frame::CANONICAL, offset_deg: 23.7, ayanamsha: None };
    /// assert!((sidereal.to_tropical(346.3) - 10.0).abs() < 1e-12);
    /// assert!((sidereal.to_tropical(sidereal.of_tropical(123.4)) - 123.4).abs() < 1e-12);
    /// ```
    #[must_use]
    pub fn to_tropical(&self, chart_deg: f64) -> f64 {
        (chart_deg + self.offset_deg).rem_euclid(360.0)
    }

    /// Whether the chart is sidereal, which is what a stamp reports.
    ///
    /// ```
    /// use teistro_chart::zodiac::ChartZodiac;
    /// use teistro_core::catalogue::Ayanamsha;
    /// use teistro_core::settings::AyanamshaChoice;
    /// use teistro_port_ephemeris::Frame;
    ///
    /// let lahiri = ChartZodiac {
    ///     request: Frame::CANONICAL,
    ///     offset_deg: 24.2,
    ///     ayanamsha: Some(AyanamshaChoice::Catalogued { id: Ayanamsha::Lahiri }),
    /// };
    /// assert!(lahiri.is_sidereal());
    /// ```
    #[must_use]
    pub const fn is_sidereal(&self) -> bool {
        self.ayanamsha.is_some()
    }

    /// Whether the provider is being asked for a topocentric position,
    /// which it needs an observer for.
    ///
    /// ```
    /// use teistro_chart::zodiac::ChartZodiac;
    /// use teistro_port_ephemeris::{Centre, Frame};
    ///
    /// let geocentric = ChartZodiac { request: Frame::CANONICAL, offset_deg: 0.0, ayanamsha: None };
    /// assert!(!geocentric.needs_observer());
    /// let topocentric = ChartZodiac {
    ///     request: Frame { centre: Centre::Topocentric, ..Frame::CANONICAL },
    ///     ..geocentric
    /// };
    /// assert!(topocentric.needs_observer());
    /// ```
    #[must_use]
    pub fn needs_observer(&self) -> bool {
        self.request.centre == FrameCentre::Topocentric
    }

    /// Whether this zodiac's frame has a lagna and houses: a lagna is
    /// where the ecliptic meets a place's horizon, so it is the Earth's,
    /// read from its centre or the place (`03-design/frame-knobs.md`
    /// §3.2, C2436).
    ///
    /// ```
    /// use teistro_chart::zodiac::ChartZodiac;
    /// use teistro_core::error::Status;
    /// use teistro_port_ephemeris::{Centre, Frame};
    ///
    /// let geocentric = ChartZodiac { request: Frame::CANONICAL, offset_deg: 0.0, ayanamsha: None };
    /// assert!(geocentric.angles_defined().is_ok());
    /// let heliocentric = ChartZodiac { request: Frame::CANONICAL.with_centre(Centre::Heliocentric), ..geocentric };
    /// assert_eq!(heliocentric.angles_defined().unwrap_err().status, Status::Unsupported);
    /// ```
    ///
    /// # Errors
    ///
    /// `UNSUPPORTED` at `settings.frame.centre` for a heliocentric or
    /// barycentric frame.
    pub fn angles_defined(&self) -> Result<(), Error> {
        match self.request.centre {
            FrameCentre::Geocentric | FrameCentre::Topocentric => Ok(()),
            _ => Err(Error::unsupported(
                "a lagna and a house are where the ecliptic meets a place's horizon on the Earth; \
                 a heliocentric or barycentric chart has its positions alone \
                 (set frame.centre to GEOCENTRIC or TOPOCENTRIC)",
            )
            .with_field("settings.frame.centre")),
        }
    }
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    #![allow(clippy::panic, clippy::unwrap_used, reason = "tests fail by panicking")]

    use super::{ChartZodiac, position_frame, sign_frame};
    use teistro_astro::delta_t::DeltaTModel;
    use teistro_astro::precession::PrecessionModel;
    use teistro_core::catalogue::Ayanamsha;
    use teistro_core::error::Status;
    use teistro_core::quantity::{JulianDay, Tt};
    use teistro_core::settings::{
        AyanamshaChoice, Centre, Coordinates as CoordinatesKnob, Equinox, Positions, Profile,
        SettingsPatch, Zodiac as ZodiacKnob, root,
    };
    use teistro_port_ephemeris::{
        Centre as FrameCentre, Coordinates, Corrections, Equinox as FrameEquinox, Zodiac,
    };

    fn at() -> JulianDay<Tt> {
        JulianDay::<Tt>::literal(2_451_545.0)
    }

    fn of(settings: &teistro_core::settings::Settings) -> ChartZodiac {
        ChartZodiac::of(
            settings,
            at(),
            PrecessionModel::Iau2006,
            DeltaTModel::TableThenModel,
        )
        .unwrap_or_else(|e| panic!("{e}"))
    }

    #[test]
    fn a_sidereal_chart_asks_for_tropical_and_shifts_it_itself() {
        // The default profile is sidereal, Lahiri.
        let settings = root();
        let zodiac = of(&settings);
        assert_eq!(
            zodiac.request.zodiac,
            Zodiac::Tropical,
            "the provider is never asked for a sidereal frame"
        );
        assert!(zodiac.is_sidereal());
        // Lahiri at J2000 is a little under 24 degrees.
        assert!(
            (23.0..24.5).contains(&zodiac.offset_deg),
            "{}",
            zodiac.offset_deg
        );
        // And the shift is the whole of the difference.
        let tropical = 100.0;
        assert!((zodiac.of_tropical(tropical) - (tropical - zodiac.offset_deg)).abs() < 1e-12);
        assert!((zodiac.to_tropical(zodiac.of_tropical(tropical)) - tropical).abs() < 1e-12);
    }

    #[test]
    fn a_tropical_chart_shifts_by_nothing() {
        let mut patch = SettingsPatch::default();
        patch.frame.zodiac = Some(ZodiacKnob::Tropical);
        let settings = root().patched(&patch);
        let zodiac = of(&settings);
        assert!(!zodiac.is_sidereal());
        assert!(zodiac.offset_deg.abs() < f64::EPSILON);
        assert!((zodiac.of_tropical(123.456) - 123.456).abs() < 1e-12);
    }

    #[test]
    fn a_custom_ayanamsha_is_evaluated_where_the_ports_frame_could_not_carry_it() {
        // The port's `Zodiac::Sidereal` takes a catalogued member and has
        // nowhere to put a custom epoch and value. Computing the offset
        // here is what lets a custom ayanamsha work at all.
        let mut patch = SettingsPatch::default();
        patch.frame.ayanamsha = Some(AyanamshaChoice::Custom {
            epoch_jd_tt: 2_451_545.0,
            value_deg: 24.0,
            rate_deg_per_year: 0.0,
        });
        // The mean basis: the value as defined, without the nutation the
        // root's true basis adds.
        patch.frame.ayanamsha_basis = Some(teistro_core::settings::AyanamshaBasis::Mean);
        let settings = root().patched(&patch);
        let zodiac = of(&settings);
        assert!(zodiac.is_sidereal());
        // At its own epoch a custom ayanamsha is its own value.
        assert!(
            (zodiac.offset_deg - 24.0).abs() < 1e-9,
            "{}",
            zodiac.offset_deg
        );
    }

    #[test]
    fn the_frame_carries_the_centre_and_the_corrections_the_profile_asks_for() {
        let mut patch = SettingsPatch::default();
        patch.frame.centre = Some(Centre::Topocentric);
        let settings = root().patched(&patch);
        let zodiac = of(&settings);
        assert_eq!(zodiac.request.centre, FrameCentre::Topocentric);
        assert!(zodiac.needs_observer(), "a topocentric frame needs a place");
        assert_eq!(zodiac.request.corrections, Corrections::APPARENT);

        let mut patch = SettingsPatch::default();
        patch.frame.positions = Some(Positions::True);
        let settings = root().patched(&patch);
        let zodiac = of(&settings);
        assert!(
            !zodiac.request.corrections.aberration,
            "a true position has none"
        );
        assert!(
            zodiac.request.corrections.nutation,
            "the equinox is still of date"
        );
        assert!(!zodiac.needs_observer());
    }

    #[test]
    fn the_default_profile_is_sidereal_lahiri_and_geocentric() {
        // ADR-0024: the default is the texts as read, which is geocentric.
        let profile = Profile::shipped(teistro_core::settings::DEFAULT_PROFILE)
            .unwrap_or_else(|| panic!("the default profile"));
        let resolved = profile
            .resolve(&SettingsPatch::default())
            .unwrap_or_else(|e| panic!("{e}"));
        let zodiac = of(&resolved.settings);
        assert_eq!(zodiac.request.centre, FrameCentre::Geocentric);
        assert!(zodiac.is_sidereal());
        assert_eq!(
            resolved.settings.frame.ayanamsha,
            AyanamshaChoice::Catalogued {
                id: Ayanamsha::Lahiri
            }
        );
    }
    #[test]
    fn every_corrections_value_is_its_combination() {
        // C2436: five combinations, none with aberration and no light time.
        let cases = [
            (Positions::Apparent, (true, true, true)),
            (Positions::True, (false, false, false)),
            (Positions::Astrometric, (true, false, false)),
            (Positions::NoDeflection, (true, true, false)),
            (Positions::NoAberration, (true, false, true)),
        ];
        assert_eq!(cases.len(), Positions::ALL.len(), "every value is a case");
        for (positions, (light_time, aberration, deflection)) in cases {
            let mut patch = SettingsPatch::default();
            patch.frame.positions = Some(positions);
            let corrections = position_frame(&root().patched(&patch)).corrections;
            assert_eq!(
                corrections,
                Corrections {
                    light_time,
                    aberration,
                    deflection,
                    nutation: true,
                },
                "{positions}"
            );
            assert!(corrections.light_time || !corrections.aberration);
        }
    }

    #[test]
    fn the_equinox_carries_the_nutation_and_the_centre_and_coordinates_map_one_to_one() {
        let frame = |patch: &SettingsPatch| position_frame(&root().patched(patch));
        let mut patch = SettingsPatch::default();
        patch.frame.equinox = Some(Equinox::MeanOfDate);
        let mean = frame(&patch);
        assert_eq!(
            (mean.equinox, mean.corrections.nutation),
            (FrameEquinox::OfDate, false)
        );
        patch.frame.equinox = Some(Equinox::J2000);
        let fixed = frame(&patch);
        assert_eq!(
            (fixed.equinox, fixed.corrections.nutation),
            (FrameEquinox::J2000, false)
        );

        let centres = [
            (Centre::Geocentric, FrameCentre::Geocentric),
            (Centre::Topocentric, FrameCentre::Topocentric),
            (Centre::Heliocentric, FrameCentre::Heliocentric),
            (Centre::Barycentric, FrameCentre::Barycentric),
        ];
        assert_eq!(centres.len(), Centre::ALL.len());
        for (centre, port) in centres {
            let mut patch = SettingsPatch::default();
            patch.frame.centre = Some(centre);
            assert_eq!(frame(&patch).centre, port);
        }
        let mut patch = SettingsPatch::default();
        patch.frame.coordinates = Some(CoordinatesKnob::Equatorial);
        assert_eq!(frame(&patch).coordinates, Coordinates::Equatorial);
    }

    #[test]
    fn a_sign_reader_refuses_what_the_ecliptic_of_date_does_not_define() {
        // C2436: J2000 and equatorial coordinates serve positions alone; a
        // mean equinox of date and every centre still have signs.
        let tropical = |set: &dyn Fn(&mut SettingsPatch)| {
            let mut patch = SettingsPatch::default();
            patch.frame.zodiac = Some(ZodiacKnob::Tropical);
            set(&mut patch);
            root().patched(&patch)
        };
        let refused = |settings| {
            let error = ChartZodiac::of(
                &settings,
                at(),
                PrecessionModel::Iau2006,
                DeltaTModel::TableThenModel,
            )
            .err()
            .unwrap_or_else(|| panic!("refused"));
            (error.status, error.field().map(str::to_owned))
        };
        assert_eq!(
            refused(tropical(&|p| p.frame.equinox = Some(Equinox::J2000))),
            (
                Status::Unsupported,
                Some(String::from("settings.frame.equinox"))
            )
        );
        assert_eq!(
            refused(tropical(
                &|p| p.frame.coordinates = Some(CoordinatesKnob::Equatorial)
            )),
            (
                Status::Unsupported,
                Some(String::from("settings.frame.coordinates"))
            )
        );
        assert!(sign_frame(&tropical(&|p| p.frame.equinox = Some(Equinox::MeanOfDate))).is_ok());

        // A heliocentric chart has signs and no angles.
        let mut patch = SettingsPatch::default();
        patch.frame.centre = Some(Centre::Heliocentric);
        let helio = of(&root().patched(&patch));
        assert_eq!(helio.request.centre, FrameCentre::Heliocentric);
        let error = helio
            .angles_defined()
            .err()
            .unwrap_or_else(|| panic!("no lagna"));
        assert_eq!(error.field(), Some("settings.frame.centre"));
        assert!(of(&root()).angles_defined().is_ok());
    }
}
