//! The explain layer of a day's limbs (#557): for each day of a range, the
//! angles at its sunrise, and for each tithi, nakshatra, yoga and karana
//! the day holds, its place in its cycle, the arc of the angle it stands
//! for, when it ran, and which of the day's two sunrises it held, which is
//! how a run of days shows a vriddhi (both) and a kshaya (neither). Each
//! nakshatra carries its four padas, with their times and navamsha signs.
//!
//! The reference facts a limb page shows beside these (a tithi's deity and
//! class, a nakshatra's lord, deity, gana and padas' syllables, a yoga's
//! lord and auspiciousness, a karana's deity and whether it moves) are the
//! catalogue's attributes of the members named here, in every language the
//! catalogue names them in; this answer does not copy them.

use serde::Serialize;
use teistro_core::catalogue::{Catalogued, Karana, Nakshatra, Rashi, Tithi, Yoga};
use teistro_core::error::Error;
use teistro_core::interval::Interval;
use teistro_core::quantity::{JulianDay, Place, Utc};
use teistro_port_ephemeris::{EphemerisProvider, Frame};

use super::{Almanac, Memo, Moon, limb};
use crate::limb::LimbAngles;
use crate::span::{Span, Sunrises};
use teistro_calendar::CalendarDate;
use teistro_core::envelope::Envelope;

/// The degrees of one tithi, the elongation's thirtieth.
const TITHI_DEG: f64 = 12.0;

/// The degrees of one nakshatra or yoga, 13°20′.
const STAR_DEG: f64 = 360.0 / 27.0;

/// The degrees of one karana, half a tithi.
const KARANA_DEG: f64 = 6.0;

/// The karanas of a lunar month: one per half-tithi.
const KARANAS_IN_A_MONTH: u16 = 60;

/// One day's limbs, explained.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct LimbDetailDay {
    /// The date, in the calendar the range was asked in.
    pub date: CalendarDate,
    /// The day's sunrise, UTC: the instant its limbs are named by.
    pub sunrise: JulianDay<Utc>,
    /// The next day's sunrise, UTC.
    pub next_sunrise: JulianDay<Utc>,
    /// The Sun's and the Moon's sidereal longitudes at the sunrise, and the
    /// elongation and sum the tithi, karana and yoga are counted on.
    pub at_sunrise: LimbAngles,
    /// The tithis the day holds, in order.
    pub tithi: Vec<LimbDetail<Tithi>>,
    /// The nakshatras the day holds, in order, each with its padas.
    pub nakshatra: Vec<LimbDetail<Nakshatra>>,
    /// The yogas the day holds, in order.
    pub yoga: Vec<LimbDetail<Yoga>>,
    /// The karanas the day holds, in order.
    pub karana: Vec<LimbDetail<Karana>>,
}

/// One member of a limb in a day, explained.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "schema", schemars(rename = "{T}Detail"))]
pub struct LimbDetail<T> {
    /// The member.
    pub member: T,
    /// Its place in its cycle, from 1: a tithi's in the lunar month (1 to
    /// 30), a nakshatra's or a yoga's in the 27, and a karana's half-tithi
    /// in the month (1 to 60), so the karanas that repeat are told apart.
    pub index: u16,
    /// How many places the cycle has: 30, 27, 27 or 60.
    pub count: u16,
    /// Where the angle the member stands for begins, degrees: the
    /// elongation for a tithi and a karana, the Moon's sidereal longitude
    /// for a nakshatra, the sum for a yoga.
    pub from_deg: f64,
    /// Where that angle ends, degrees.
    pub to_deg: f64,
    /// When the member began and ended, whether or not inside the day.
    pub whole: Interval,
    /// The part of it inside the day.
    pub inside: Interval,
    /// Which of the day's two sunrises it held: `BOTH` names two days
    /// running (vriddhi), `NEITHER` none (kshaya).
    pub sunrises: Sunrises,
    /// A nakshatra's four padas, in order; empty for the other limbs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub padas: Vec<PadaDetail>,
}

/// One quarter of a nakshatra.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct PadaDetail {
    /// Its place in the nakshatra, 1 to 4.
    pub pada: u8,
    /// The navamsha sign it falls in: the 108 padas counted from Aries,
    /// twelve at a time.
    pub sign: Rashi,
    /// Where it begins, degrees of the Moon's sidereal longitude.
    pub from_deg: f64,
    /// Where it ends.
    pub to_deg: f64,
    /// When the Moon was in it.
    pub at: Interval,
}

impl<P: EphemerisProvider + ?Sized> Almanac<'_, P> {
    /// **Each day's limbs explained, over a range** (#557): the angles at
    /// the sunrise, and each tithi, nakshatra, yoga and karana with its
    /// place in its cycle, its arc, its times, which sunrises it held, and
    /// a nakshatra's padas. The members and times are the day's own
    /// ([`Almanac::day`]'s limbs), read in the same sky.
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
    /// let explained = &almanac.limb_details(&day, &day, &kathmandu)?.value[0];
    /// let tithi = &explained.tithi[0];
    /// // The tithi the sunrise holds stands where the elongation then is.
    /// assert!((tithi.from_deg..tithi.to_deg).contains(&explained.at_sunrise.elongation_deg));
    /// assert_eq!(explained.nakshatra[0].padas.len(), 4);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// `INVALID_ARG` for a range that ends before it begins; `OUT_OF_RANGE`
    /// for more than [`MOST_DAYS`](super::MOST_DAYS) days; and a date the
    /// provider refuses.
    pub fn limb_details(
        &self,
        from: &CalendarDate,
        to: &CalendarDate,
        place: &Place,
    ) -> Result<Envelope<Vec<LimbDetailDay>>, Error> {
        self.run(from, to, place, Moon::Unread, Self::limb_detail_value)
    }

    /// One day's limbs explained, read in the day's own sky over the
    /// range's memo, as [`Almanac::festival_value`] reads them.
    fn limb_detail_value(
        &self,
        date: &CalendarDate,
        place: &Place,
        memo: &mut Memo,
    ) -> Result<(LimbDetailDay, Frame), Error> {
        let date = self.calendar.date_of(self.calendar.fixed_of(date)?)?;
        let fixed = self.calendar.fixed_of(&date)?;
        let (day, _) = self.local_day_of(&date, fixed, place, memo)?;
        let window = self.window(&day)?;
        let completion = self.completion();
        let (frame, zodiac, longitudes) = self.limb_sky(&completion, window.from, place)?;
        let known = self.crossings(
            memo,
            crate::limb::Reach::Whole,
            &longitudes,
            (zodiac, frame),
            (window, fixed),
        )?;
        let limbs = limb::limbs_with(&longitudes, window, zodiac, known.as_ref())?;
        memo.known = known.map(|known| (frame, known));
        let (sunrise, next_sunrise) = (day.sunrise, day.next_sunrise);
        let sunrises = (sunrise, next_sunrise);
        let tithi = limbs
            .tithi
            .iter()
            .map(|span| {
                let index = span.member.ordinal();
                detail(span, index, 30, TITHI_DEG, sunrises)
            })
            .collect();
        let nakshatra = limbs
            .nakshatra
            .iter()
            .map(|span| {
                let index = span.member.ordinal();
                let padas = padas(index, span.whole, |bounds, at| {
                    limb::moon_between(&longitudes, at, zodiac, bounds)
                })?;
                Ok(LimbDetail {
                    padas,
                    ..detail(span, index, 27, STAR_DEG, sunrises)
                })
            })
            .collect::<Result<_, Error>>()?;
        let yoga = limbs
            .yoga
            .iter()
            .map(|span| detail(span, span.member.ordinal(), 27, STAR_DEG, sunrises))
            .collect();
        // A karana's member repeats through the month, so its place is
        // read from the elongation in the middle of its run.
        let karana = limbs
            .karana
            .iter()
            .map(|span| {
                let middle = JulianDay::<Utc>::literal(f64::midpoint(
                    span.whole.from.get(),
                    span.whole.to.get(),
                ));
                let elongation = limb::angles_at(&longitudes, middle, zodiac)?.elongation_deg;
                let index = half_tithi_of(elongation);
                Ok(detail(
                    span,
                    index,
                    KARANAS_IN_A_MONTH,
                    KARANA_DEG,
                    sunrises,
                ))
            })
            .collect::<Result<_, Error>>()?;
        Ok((
            LimbDetailDay {
                date: day.date,
                sunrise,
                next_sunrise,
                at_sunrise: limb::angles_at(&longitudes, sunrise, zodiac)?,
                tithi,
                nakshatra,
                yoga,
                karana,
            },
            frame,
        ))
    }
}

/// A member's detail: its place, the arc a place of `arc_deg` degrees
/// stands for, its times, and which of the day's two sunrises it held.
fn detail<T: Copy>(
    span: &Span<T>,
    index: u16,
    count: u16,
    arc_deg: f64,
    (sunrise, next_sunrise): (JulianDay<Utc>, JulianDay<Utc>),
) -> LimbDetail<T> {
    let from_deg = f64::from(index - 1) * arc_deg;
    LimbDetail {
        member: span.member,
        index,
        count,
        from_deg,
        to_deg: from_deg + arc_deg,
        whole: span.whole,
        inside: span.inside,
        sunrises: span.sunrises(sunrise, next_sunrise),
        padas: Vec::new(),
    }
}

/// The half-tithi of the month an elongation stands in, from 1.
///
/// ```text
/// 0° .. 6°    the first, Shukla Pratipada's first half (Kimstughna)
/// 354° .. 360° the sixtieth, Amavasya's second half (Naga)
/// ```
fn half_tithi_of(elongation_deg: f64) -> u16 {
    let place = (elongation_deg.rem_euclid(360.0) / KARANA_DEG).floor();
    // The elongation is below 360, so its place is 0 to 59.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "floor of a value in 0..60"
    )]
    let place = place as u16;
    place.min(KARANAS_IN_A_MONTH - 1) + 1
}

/// The four padas of the nakshatra at `index` (1 to 27) that ran over
/// `whole`, each found by `between` from an instant inside it: the
/// nakshatra's run divided by time is close enough to the Moon's to land
/// inside each quarter, whose bounds `between` then finds exactly.
fn padas(
    index: u16,
    whole: Interval,
    between: impl Fn((f64, f64), JulianDay<Utc>) -> Result<Interval, Error>,
) -> Result<Vec<PadaDetail>, Error> {
    let quarter_deg = STAR_DEG / 4.0;
    let opens_deg = f64::from(index - 1) * STAR_DEG;
    let length = whole.to.get() - whole.from.get();
    (1..=4_u8)
        .map(|pada| {
            let from_deg = opens_deg + f64::from(pada - 1) * quarter_deg;
            let to_deg = from_deg + quarter_deg;
            let inside = JulianDay::<Utc>::literal(
                whole.from.get() + length * (f64::from(pada) - 0.5) / 4.0,
            );
            let at = between((from_deg, to_deg), inside)?;
            // The 108 padas run through the twelve signs nine times: the
            // navamsha the pada falls in.
            let counted = (index - 1) * 4 + u16::from(pada - 1);
            let sign = Rashi::from_id(counted % 12)
                .ok_or_else(|| Error::internal("a navamsha past the twelfth sign"))?;
            Ok(PadaDetail {
                pada,
                sign,
                from_deg,
                to_deg,
                at,
            })
        })
        .collect()
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    #![allow(
        clippy::unwrap_used,
        clippy::indexing_slicing,
        reason = "tests fail by panicking"
    )]

    use super::{KARANAS_IN_A_MONTH, half_tithi_of, padas};
    use teistro_core::catalogue::Rashi;
    use teistro_core::interval::Interval;

    #[test]
    fn a_half_tithi_is_counted_from_the_new_moon() {
        assert_eq!(half_tithi_of(0.0), 1);
        assert_eq!(half_tithi_of(5.999), 1);
        assert_eq!(half_tithi_of(6.0), 2);
        assert_eq!(half_tithi_of(359.999), KARANAS_IN_A_MONTH);
        assert_eq!(half_tithi_of(-0.001), KARANAS_IN_A_MONTH);
    }

    #[test]
    fn the_padas_run_the_navamshas_from_aries() {
        // A Moon moving one degree a day from 0°: Ashwini's four padas are
        // Aries to Cancer, and Revati's last is Pisces.
        let between = |(from, to): (f64, f64), _| Ok(Interval::literal(from, to));
        let ashwini = padas(1, Interval::literal(0.0, 13.0), between).unwrap();
        let signs: Vec<Rashi> = ashwini.iter().map(|pada| pada.sign).collect();
        assert_eq!(
            signs,
            [Rashi::Aries, Rashi::Taurus, Rashi::Gemini, Rashi::Cancer]
        );
        assert_eq!(ashwini[3].at, Interval::literal(10.0, 360.0 / 27.0));
        let revati = padas(27, Interval::literal(0.0, 13.0), between).unwrap();
        assert_eq!(revati[3].sign, Rashi::Pisces);
        assert!((revati[3].to_deg - 360.0).abs() < 1e-9);
    }
}
