//! The Sun's crossings of any altitude over a range of days (#547): the
//! twilights (−6°, −12°, −18°), the golden hour's edge (+6°) or any
//! altitude a caller names, several in one query, each day's crossings
//! found in the civil day the date names.
//!
//! The altitude is the geometric altitude of the Sun's centre, without
//! refraction, which is how the twilights are defined (the Astronomical
//! Almanac's glossary; the US Naval Observatory's twilight tables) and how
//! the golden and blue hours are usually stated. The day's own sunrise is
//! a different convention (the profile's `day.sunrise`) and is not moved
//! by this query.

use serde::Serialize;
use teistro_astro::rise_set::Solver;
use teistro_calendar::CalendarDate;
use teistro_core::envelope::{Envelope, content_hash};
use teistro_core::error::Error;
use teistro_core::interval::Interval;
use teistro_core::quantity::{JulianDay, Place, Ut1, Utc};
use teistro_core::settings::HorizonModel;
use teistro_port_ephemeris::{
    Body, DiscPoint, EphemerisProvider, Horizon, HorizonEventKind, Refraction,
};
use teistro_time::local_day::local_midnight;

use super::{Almanac, MOST_DAYS, days_in, events};

/// The most altitudes one query reads.
///
/// ```
/// assert_eq!(teistro_panchanga::almanac::MOST_CROSSING_ALTITUDES, 16);
/// ```
pub const MOST_CROSSING_ALTITUDES: usize = 16;

/// The lowest and highest altitude a crossing is asked at, degrees: the
/// Sun's centre never stands outside the sky.
const ALTITUDE_RANGE_DEG: (f64, f64) = (-90.0, 90.0);

/// One date's crossings, each altitude in the order it was asked.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct SunCrossingDay {
    /// The date, in the calendar the range was asked in.
    pub date: CalendarDate,
    /// Each altitude's crossings in the civil day, in the order asked.
    pub altitudes: Vec<SunCrossing>,
}

/// The Sun's crossings of one altitude in one civil day.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct SunCrossing {
    /// The altitude of the Sun's centre, degrees, geometric.
    pub altitude_deg: f64,
    /// The instants the Sun's centre rises through the altitude, UTC, in
    /// order: none or one on most days, two where the day is long enough
    /// near a pole.
    pub rises: Vec<JulianDay<Utc>>,
    /// The instants it sets through the altitude, UTC, in order.
    pub sets: Vec<JulianDay<Utc>>,
    /// Whether the day crosses the altitude, or stays above or below it.
    pub state: CrossingState,
}

/// Whether the Sun crossed an altitude in a civil day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CrossingState {
    /// At least one rise or set through the altitude.
    Crosses,
    /// Above the altitude the whole day: a polar day for the horizon, a
    /// night without astronomical darkness for −18° in a northern summer.
    AlwaysAbove,
    /// Below it the whole day.
    AlwaysBelow,
}

/// What a crossings answer is a function of.
#[derive(Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
struct CrossingsInput {
    from: String,
    to: String,
    latitude_deg: f64,
    longitude_deg: f64,
    altitude_m: f64,
    altitudes_deg: Vec<f64>,
    /// The first date's local midnight, UTC: the clock's offset, which
    /// moves every civil day the crossings are found in.
    opened_jd_utc: f64,
}

impl<P: EphemerisProvider + ?Sized> Almanac<'_, P> {
    /// **The Sun's crossings of each altitude in `altitudes_deg` on every
    /// date of a range**, inclusive of both ends (#547): for each date and
    /// altitude, the instants the Sun's centre rises and sets through it
    /// in the civil day, or whether it stays above or below.
    ///
    /// The altitude is geometric, of the disc's centre, without
    /// refraction: civil twilight is −6°, nautical −12°, astronomical
    /// −18°, and the golden hour's edge +6°. An evening's dusk after
    /// midnight falls in the next date's civil day and is that date's.
    ///
    /// ```
    /// # use teistro_astro::delta_t::DeltaTModel;
    /// # use teistro_astro::precession::PrecessionModel;
    /// # use teistro_calendar::solar::drik::DrikSun;
    /// # use teistro_calendar::{CalendarDate, Gregorian};
    /// # use teistro_core::catalogue::{Ayanamsha, Calendar};
    /// # use teistro_core::quantity::{Altitude, Latitude, Longitude, Place};
    /// # use teistro_core::settings::{DEFAULT_PROFILE, OverridePolicy, Profile, SettingsPatch, Sunrise};
    /// # use teistro_core::time::UtcOffset;
    /// # use teistro_panchanga::Almanac;
    /// # use teistro_panchanga::almanac::CrossingState;
    /// # use teistro_port_ephemeris::TestProvider;
    /// #
    /// # let kathmandu = Place::new(Latitude::literal(27.7172), Longitude::literal(85.324), Altitude::literal(1400.0));
    /// # let provider = TestProvider;
    /// # let resolved = Profile::shipped(DEFAULT_PROFILE)
    /// #     .ok_or("a shipped profile")?
    /// #     .resolve(&SettingsPatch::default())
    /// #     .map_err(|d| format!("{d:?}"))?;
    /// # let (delta_t, precession) = (DeltaTModel::TableThenModel, PrecessionModel::Vondrak2011);
    /// # let model = DrikSun::new(&provider, Ayanamsha::Lahiri, Sunrise::CentreNoRefraction.into(), OverridePolicy::PreferNative, delta_t);
    /// # let clock = UtcOffset::literal(5, 45, 0);
    /// # let almanac = Almanac::new(&provider, &resolved, &model, &Gregorian, &clock, precession, delta_t);
    /// let day = CalendarDate::defined(Calendar::Gregorian, 2026, 12, 14);
    /// let found = almanac.sun_crossings(&day, &day, &kathmandu, &[-6.0, 6.0])?.value;
    /// let [dusk, golden] = &found[0].altitudes[..] else { panic!("two altitudes") };
    /// assert_eq!(dusk.state, CrossingState::Crosses);
    /// // Civil dawn comes before the Sun clears six degrees, and dusk after it sinks below them.
    /// assert!(dusk.rises[0].get() < golden.rises[0].get());
    /// assert!(dusk.sets[0].get() > golden.sets[0].get());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// `INVALID_ARG` for no altitudes, more than
    /// [`MOST_CROSSING_ALTITUDES`], or one outside −90° to 90° (named by
    /// `altitudes`), or a range that ends before it begins (`to`);
    /// `OUT_OF_RANGE` for more than [`MOST_DAYS`] days; and a date the
    /// provider refuses.
    pub fn sun_crossings(
        &self,
        from: &CalendarDate,
        to: &CalendarDate,
        place: &Place,
        altitudes_deg: &[f64],
    ) -> Result<Envelope<Vec<SunCrossingDay>>, Error> {
        check_crossing_altitudes(altitudes_deg)?;
        let (first, last) = (self.calendar.fixed_of(from)?, self.calendar.fixed_of(to)?);
        let count = days_in(first, last, from, to, MOST_DAYS)?;
        let completion = self.completion();
        let solvers: Vec<Solver<'_>> = altitudes_deg
            .iter()
            .map(|altitude_deg| {
                Solver::new(
                    &completion,
                    Body::Sun,
                    *place,
                    Horizon {
                        disc: DiscPoint::Centre,
                        refraction: Refraction::None,
                        altitude_deg: *altitude_deg,
                        model: HorizonModel::STANDARD,
                    },
                    self.delta_t,
                )
            })
            .collect();
        let mut days = Vec::with_capacity(count);
        for step in 0..count {
            let fixed = first.plus_days(i64::try_from(step).unwrap_or(0));
            let window = Interval::new(
                local_midnight(self.clock, fixed)?,
                local_midnight(self.clock, fixed.plus_days(1))?,
            )?;
            let altitudes = altitudes_deg
                .iter()
                .zip(&solvers)
                .map(|(altitude_deg, solver)| crossing(solver, *altitude_deg, window))
                .collect::<Result<Vec<_>, Error>>()?;
            days.push(SunCrossingDay {
                date: self.calendar.date_of(fixed)?,
                altitudes,
            });
        }
        let opened = local_midnight(self.clock, first)?;
        let frame = self.at_instant(&completion, opened)?.0;
        let provenance = self.provenance_at(
            content_hash(&CrossingsInput {
                from: from.to_string(),
                to: to.to_string(),
                latitude_deg: place.latitude.get(),
                longitude_deg: place.longitude.get(),
                altitude_m: place.altitude.get(),
                altitudes_deg: altitudes_deg.to_vec(),
                opened_jd_utc: opened.get(),
            }),
            frame,
            Some(opened),
        );
        Ok(Envelope::new(days, provenance))
    }
}

/// The altitudes asked, checked: one to [`MOST_CROSSING_ALTITUDES`], each
/// finite and inside the sky, as [`Almanac::sun_crossings`] checks them.
///
/// ```
/// use teistro_panchanga::almanac::check_crossing_altitudes;
///
/// assert!(check_crossing_altitudes(&[-6.0, 6.0]).is_ok());
/// assert!(check_crossing_altitudes(&[-91.0]).is_err());
/// ```
///
/// # Errors
///
/// `INVALID_ARG` on `altitudes` for no altitudes, more than
/// [`MOST_CROSSING_ALTITUDES`], or one outside −90° to 90°.
pub fn check_crossing_altitudes(altitudes_deg: &[f64]) -> Result<(), Error> {
    if altitudes_deg.is_empty() || altitudes_deg.len() > MOST_CROSSING_ALTITUDES {
        return Err(Error::invalid_arg(format!(
            "the crossings are asked at one to {MOST_CROSSING_ALTITUDES} altitudes, not {}",
            altitudes_deg.len()
        ))
        .with_field("altitudes"));
    }
    let (lowest, highest) = ALTITUDE_RANGE_DEG;
    if let Some(bad) = altitudes_deg
        .iter()
        .find(|altitude| !(lowest..=highest).contains(*altitude))
    {
        return Err(Error::invalid_arg(format!(
            "an altitude is between {lowest}° and {highest}°, not {bad}"
        ))
        .with_field("altitudes"));
    }
    Ok(())
}

/// One altitude's crossings in one civil day.
fn crossing(
    solver: &Solver<'_>,
    altitude_deg: f64,
    window: Interval,
) -> Result<SunCrossing, Error> {
    let rises = events(solver, HorizonEventKind::Rise, window)?;
    let sets = events(solver, HorizonEventKind::Set, window)?;
    let state = if !rises.is_empty() || !sets.is_empty() {
        CrossingState::Crosses
    } else {
        let middle = JulianDay::<Ut1>::literal(f64::midpoint(window.from.get(), window.to.get()));
        if solver.is_above(middle)? {
            CrossingState::AlwaysAbove
        } else {
            CrossingState::AlwaysBelow
        }
    };
    Ok(SunCrossing {
        altitude_deg,
        rises,
        sets,
        state,
    })
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use super::{MOST_CROSSING_ALTITUDES, check_crossing_altitudes};

    #[test]
    fn the_altitudes_are_checked() {
        assert!(check_crossing_altitudes(&[-6.0, 6.0]).is_ok());
        assert!(check_crossing_altitudes(&[-90.0, 90.0]).is_ok());
        for bad in [&[][..], &[-91.0], &[f64::NAN], &[90.5]] {
            let field = check_crossing_altitudes(bad)
                .err()
                .and_then(|error| error.field().map(str::to_owned));
            assert_eq!(field.as_deref(), Some("altitudes"), "{bad:?}");
        }
        assert!(check_crossing_altitudes(&[0.0; MOST_CROSSING_ALTITUDES + 1]).is_err());
    }
}
