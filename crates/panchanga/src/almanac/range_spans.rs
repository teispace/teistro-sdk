//! The spans of a range of days, by kind, in one query (#555): the
//! panchaka as one run, bhadra, kharmas, malmas and the rikta tithis, each
//! joined across the days' boundaries and clipped to the range, so a month
//! view draws its bands from one call rather than one call a day.
//!
//! Nothing here reads the sky. Every span is assembled from what
//! [`Almanac::between`] answers for the range's days: the parts of the
//! day's limbs, omens, Sun signs and lunar month that fall inside the day,
//! joined where the same member runs on. So a span covers exactly the
//! per-day parts it joins.

use serde::{Deserialize, Serialize};
use teistro_calendar::CalendarDate;
use teistro_calendar::lunisolar::MonthKind;
use teistro_core::catalogue::{Karana, Panchaka, Rashi, Tithi, TithiClass};
use teistro_core::coverage::Clipped;
use teistro_core::envelope::{Envelope, content_hash};
use teistro_core::error::Error;
use teistro_core::interval::Interval;
use teistro_core::quantity::{JulianDay, Place, Utc};
use teistro_core::settings::PanchakaName;
use teistro_port_ephemeris::EphemerisProvider;

use super::{Almanac, Panchanga};
use crate::month::LunarMonth;
use crate::omen;
use crate::span::Span;

/// Which span a range answers, written in a request by its key
/// (`PANCHAKA`, `BHADRA`, `KHARMAS`, `MALMAS`, `RIKTA`).
///
/// ```
/// use teistro_panchanga::almanac::RangeSpanKind;
///
/// let kinds = [RangeSpanKind::Bhadra, RangeSpanKind::Rikta];
/// assert!(kinds.contains(&RangeSpanKind::Rikta) && !kinds.contains(&RangeSpanKind::Panchaka));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RangeSpanKind {
    /// The panchaka, one span for each run of the Moon through the last
    /// five nakshatras (from Dhanishtha, or from its entry into Aquarius,
    /// under `panchanga.panchaka_start`). The member is the run's name
    /// under `panchanga.panchaka_name` (`panchaka.MRITYU`, …), a printed
    /// convention (crux C821); absent for a run begun on a Wednesday or a
    /// Thursday, which the almanacs leave unnamed, and under `NONE`.
    Panchaka,
    /// Bhadra: the vishti karana, one span for each. No member.
    Bhadra,
    /// Kharmas: the Sun in sidereal Sagittarius or Pisces, from the
    /// Dhanu or Meena sankranti to the next; the season's own reading of
    /// the blackout (`season::blackouts`, `blackout_kind.KHARMAS`, crux
    /// C177). The member is the sign (`rashi.SAGITTARIUS`,
    /// `rashi.PISCES`).
    Kharmas,
    /// Malmas: the adhika (intercalary) lunar month, new moon to new
    /// moon, as each day's lunar month marks it (crux C177). The member
    /// is the month's amanta name (`masa.JYESHTHA`, …), which the nija
    /// month after it shares.
    Malmas,
    /// The rikta tithis, the fourth, ninth and fourteenth of either
    /// paksha (`tithi_class.RIKTA`). The member is the tithi
    /// (`tithi.SHUKLA_CHATURTHI`, …).
    Rikta,
}

/// One span of a kind, clipped to the range asked.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct RangeSpan {
    /// Which span.
    pub kind: RangeSpanKind,
    /// What ran, by its full catalogue key, where the kind names one;
    /// left out where it does not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub member: Option<String>,
    /// When it began, or the range's opening when it began before; UTC.
    pub from: JulianDay<Utc>,
    /// When it ended, or the range's close when it runs past it; UTC.
    pub to: JulianDay<Utc>,
}

/// What a range's spans are a function of.
#[derive(Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
struct RangeSpansInput {
    from: String,
    to: String,
    latitude_deg: f64,
    longitude_deg: f64,
    altitude_m: f64,
    kinds: Vec<RangeSpanKind>,
}

/// How far apart two parts may be and still be one span, days: the days
/// of a range abut to the bit, so this only forgives a rounding.
const JOIN_DAYS: f64 = 1e-8;

impl<P: EphemerisProvider + ?Sized> Almanac<'_, P> {
    /// **The spans of each kind in `kinds` over a range of dates**,
    /// inclusive of both ends (#555): each kind's spans in the order
    /// asked, and each kind's in the order they begin, clipped to the
    /// range, from the first day's opening to the last day's close (the
    /// days' windows, sunrise to sunrise under a sunrise boundary).
    ///
    /// The spans are assembled from [`Almanac::between`]'s days and
    /// nothing else: each day's parts of a kind are joined across the
    /// days' boundaries where the same member runs on, so a panchaka run
    /// of five nakshatras over four days is one span.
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
    /// use teistro_panchanga::almanac::RangeSpanKind;
    ///
    /// let (first, last) = (CalendarDate::defined(Calendar::Gregorian, 2026, 12, 1), CalendarDate::defined(Calendar::Gregorian, 2026, 12, 7));
    /// let spans = almanac.range_spans(&first, &last, &kathmandu, &[RangeSpanKind::Rikta])?.value;
    /// // A week holds at least one rikta tithi, and none runs into the next.
    /// assert!(!spans.is_empty());
    /// assert!(spans.windows(2).all(|pair| pair[0].to.get() <= pair[1].from.get()));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`Almanac::between`]: a range that ends before it begins, or
    /// holds more than [`MOST_DAYS`](super::MOST_DAYS) days, and a date
    /// the provider refuses.
    pub fn range_spans(
        &self,
        from: &CalendarDate,
        to: &CalendarDate,
        place: &Place,
        kinds: &[RangeSpanKind],
    ) -> Result<Envelope<Vec<RangeSpan>>, Error> {
        let days = self.between(from, to, place)?;
        let mut provenance = days.provenance;
        let days = days.value;
        // An adhika month that opens inside the last day is known by the
        // day after it, whose window opens in that month. A day after the
        // range the ephemeris does not reach leaves that piece unmarked
        // rather than refusing a range it covers.
        let after = if kinds.contains(&RangeSpanKind::Malmas)
            && days.last().is_some_and(|last| !new_moons(last).is_empty())
        {
            let next = self
                .calendar
                .date_of(self.calendar.fixed_of(to)?.plus_days(1))?;
            self.day(&next, place).ok().map(|day| day.value.month)
        } else {
            None
        };
        let mut spans = Vec::new();
        let mut seen = Vec::with_capacity(kinds.len());
        for kind in kinds {
            if seen.contains(kind) {
                continue;
            }
            seen.push(*kind);
            spans.extend(spans_of(*kind, &days, after.as_ref())?);
        }
        provenance.input_hash = content_hash(&RangeSpansInput {
            from: from.to_string(),
            to: to.to_string(),
            latitude_deg: place.latitude.get(),
            longitude_deg: place.longitude.get(),
            altitude_m: place.altitude.get(),
            kinds: seen,
        });
        // Of the printed conventions a range of days applies, only the
        // panchaka's name reaches these spans, and only when asked.
        provenance.applied_conventions.clear();
        if kinds.contains(&RangeSpanKind::Panchaka)
            && self.settings().panchanga.panchaka_name != PanchakaName::None
        {
            provenance.applied_conventions.extend(
                omen::applied_conventions(&self.settings().panchanga)
                    .into_iter()
                    .filter(|convention| convention.knob == "panchanga.panchaka_name"),
            );
        }
        Ok(Envelope::new(spans, provenance))
    }
}

/// One kind's spans over the days, joined and in order.
fn spans_of(
    kind: RangeSpanKind,
    days: &[Panchanga],
    after: Option<&LunarMonth>,
) -> Result<Vec<RangeSpan>, Error> {
    let mut parts: Vec<(Option<String>, Interval)> = Vec::new();
    match kind {
        RangeSpanKind::Panchaka => {
            for day in days {
                // The run's name, where the day's named panchaka is the
                // run these stars belong to.
                let named = |star: &Span<Panchaka>| {
                    day.named_panchaka
                        .as_ref()
                        .filter(|named| named.whole.overlaps(star.inside))
                        .map(|named| named.member.full_key().to_owned())
                };
                parts.extend(
                    day.omens
                        .panchaka
                        .iter()
                        .map(|star| (named(star), star.inside)),
                );
            }
        }
        RangeSpanKind::Bhadra => {
            for day in days {
                parts.extend(
                    day.limbs
                        .karana
                        .iter()
                        .filter(|span| span.member == Karana::Vishti)
                        .map(|span| (None, span.inside)),
                );
            }
        }
        RangeSpanKind::Kharmas => {
            for day in days {
                parts.extend(
                    day.sun
                        .signs
                        .iter()
                        .filter(|span| matches!(span.member, Rashi::Sagittarius | Rashi::Pisces))
                        .map(|span| (Some(span.member.full_key().to_owned()), span.inside)),
                );
            }
        }
        RangeSpanKind::Malmas => parts = malmas(days, after)?,
        RangeSpanKind::Rikta => {
            for day in days {
                parts.extend(
                    day.limbs
                        .tithi
                        .iter()
                        .filter(|span| span.member.attributes().class == TithiClass::Rikta)
                        .map(|span| (Some(span.member.full_key().to_owned()), span.inside)),
                );
            }
        }
    }
    Ok(joined(kind, parts))
}

/// The new moons inside a day's window: the ends of its Amavasyas.
fn new_moons(day: &Panchanga) -> Vec<JulianDay<Utc>> {
    day.limbs
        .tithi
        .iter()
        .filter(|span| span.member == Tithi::Amavasya && !span.clipped.is_some_and(Clipped::end))
        .map(|span| span.whole.to)
        .filter(|at| day.window.from.get() < at.get() && at.get() < day.window.to.get())
        .collect()
}

/// The adhika months' parts of the range: the range cut at every new moon
/// inside it, each piece the lunation of the days that open in it, and
/// the piece after a new moon in the last day the lunation of the day
/// after the range, `after`.
fn malmas(
    days: &[Panchanga],
    after: Option<&LunarMonth>,
) -> Result<Vec<(Option<String>, Interval)>, Error> {
    let (Some(first), Some(last)) = (days.first(), days.last()) else {
        return Ok(Vec::new());
    };
    let mut cuts = vec![first.window.from];
    cuts.extend(days.iter().flat_map(new_moons));
    cuts.push(last.window.to);
    let mut parts = Vec::new();
    for (from, to) in cuts.iter().zip(cuts.iter().skip(1)) {
        let piece = Interval::new(*from, *to)?;
        let month = days
            .iter()
            .find(|day| {
                piece.from.get() <= day.window.from.get() && day.window.from.get() < piece.to.get()
            })
            .map(|day| &day.month)
            .or(after);
        if let Some(month) = month.filter(|month| month.kind == MonthKind::Adhika) {
            parts.push((Some(month.amanta.full_key().to_owned()), piece));
        }
    }
    Ok(parts)
}

/// Parts joined where one runs into the next with the same member, in
/// the order they begin.
fn joined(kind: RangeSpanKind, mut parts: Vec<(Option<String>, Interval)>) -> Vec<RangeSpan> {
    parts.retain(|(_, at)| at.from.get() < at.to.get());
    parts.sort_by(|a, b| a.1.from.get().total_cmp(&b.1.from.get()));
    let mut spans: Vec<RangeSpan> = Vec::new();
    for (member, at) in parts {
        if let Some(open) = spans.last_mut() {
            if open.member == member && at.from.get() <= open.to.get() + JOIN_DAYS {
                if at.to.get() > open.to.get() {
                    open.to = at.to;
                }
                continue;
            }
        }
        spans.push(RangeSpan {
            kind,
            member,
            from: at.from,
            to: at.to,
        });
    }
    spans
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use teistro_core::error::Error;
    use teistro_core::interval::Interval;
    use teistro_core::quantity::JulianDay;

    use super::{RangeSpanKind, joined, malmas};

    fn at(from: f64, to: f64) -> Result<Interval, Error> {
        Interval::new(JulianDay::literal(from), JulianDay::literal(to))
    }

    #[test]
    fn parts_join_only_where_the_same_member_runs_on() -> Result<(), Error> {
        let one = || Some("ONE".to_owned());
        let spans = joined(
            RangeSpanKind::Rikta,
            vec![
                // Out of order, an empty part, one inside another, a
                // touching run, a gap and a different member.
                (one(), at(3.0, 4.0)?),
                (one(), at(1.0, 2.0)?),
                (one(), at(1.5, 1.5)?),
                (one(), at(1.2, 1.8)?),
                (one(), at(2.0, 2.5)?),
                (Some("TWO".to_owned()), at(2.5, 3.0)?),
            ],
        );
        let got: Vec<_> = spans
            .iter()
            .map(|span| (span.member.as_deref(), span.from.get(), span.to.get()))
            .collect();
        assert_eq!(
            got,
            [
                (Some("ONE"), 1.0, 2.5),
                (Some("TWO"), 2.5, 3.0),
                (Some("ONE"), 3.0, 4.0),
            ]
        );
        Ok(())
    }

    #[test]
    fn no_days_hold_no_adhika_month() -> Result<(), Error> {
        assert_eq!(malmas(&[], None)?, []);
        Ok(())
    }
}
