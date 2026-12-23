//! The daily panchanga at the C boundary: a batch of almanacs as the
//! blob its schema describes, and the three enums it carries that no
//! other entry point needed.
//!
//! Designed in `03-design/chart-at-the-boundary.md` §5 and laid out from
//! `03-design/panchanga-at-the-boundary-measured.md`, which measured the
//! one thing a chart blob never had to decide: **a day's lists are
//! ragged**. Ten of the fifteen vary in length, and a rectangular layout
//! wastes 78.1% of its rows once a single polar day joins a batch,
//! because that day sets the stride for every other. So every list is
//! concatenated across the batch and the `counts` section says how many
//! rows are each day's — one rule for all thirteen, since two layouts in
//! one blob is two things for a reader to learn.
//!
#![allow(
    unsafe_code,
    reason = "the C boundary: every block carries a SAFETY comment"
)]
//!
//! Three enums are declared here rather than taken from the catalogue.
//! `TsLunarMonth` is a settings knob, so it converts **fallibly** over
//! the knob's own `ALL` for the reason `chart.rs` gives: a knob is
//! `#[non_exhaustive]`, so a match on one needs a `_` arm and a member
//! added later would fall into it silently. `TsMoonEvent` and
//! `TsYogaCause` are this boundary's own: the first names which of two
//! lists a merged section's row came from, the second is the kind half of
//! a tagged enum whose payload fields sit beside it.

use core::ffi::c_char;

use teistro::day_sky::SkyStep;
use teistro_calendar::CalendarDate;
use teistro_calendar::lunisolar::{MonthKind, MonthMargin};
use teistro_core::catalogue::Calendar;
use teistro_core::envelope::Provenance;
use teistro_core::error::{Error, Status};
use teistro_core::interval::Interval;
use teistro_core::quantity::{Altitude, Latitude, Longitude, Place};
use teistro_core::settings::LunarMonth;
use teistro_core::time::{ClockReading, UtcOffset};
use teistro_idl::blob::{FixedValue, Writer};
use teistro_panchanga::almanac::Panchanga;
use teistro_panchanga::omen::YogaCause;
use teistro_panchanga::punya::PunyaKala;
use teistro_panchanga::span::{Span, Sunrises};

use crate::blob::TsBlob;
use crate::context::TsContext;
use crate::string::TsString;
use crate::support::{c_struct, optional_text, read_in, with_context, write_plain};

/// Which lunar-month convention a day's month leads with.
///
/// ```
/// use teistro_ffi::panchanga::TsLunarMonth;
///
/// // A member crosses the boundary as its number: `Amanta` is 0, `Purnimanta` 1.
/// assert_eq!((TsLunarMonth::Amanta as u8, TsLunarMonth::Purnimanta as u8), (0, 1));
/// ```
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TsLunarMonth {
    /// New moon to new moon.
    Amanta = 0,
    /// Full moon to full moon.
    Purnimanta = 1,
}

impl TsLunarMonth {
    /// The id this build gives a member, or `None` for one it does not
    /// know — a member added to the knob since this was written, which
    /// is refused by name rather than defaulted.
    ///
    /// ```
    /// use teistro_core::settings::LunarMonth;
    /// use teistro_ffi::panchanga::TsLunarMonth;
    ///
    /// assert_eq!(TsLunarMonth::of(LunarMonth::Purnimanta), Some(TsLunarMonth::Purnimanta));
    /// ```
    #[must_use]
    pub fn of(month: LunarMonth) -> Option<TsLunarMonth> {
        match month {
            LunarMonth::Amanta => Some(TsLunarMonth::Amanta),
            LunarMonth::Purnimanta => Some(TsLunarMonth::Purnimanta),
            _ => None,
        }
    }
}

/// Whether the Moon rose or set.
///
/// The two lists are one section with this to tell them apart, as the
/// muhurtas' `daylight` and the choghadiya's `daytime` do: a day's moon
/// events are one question asked twice, and two sections of one column
/// each would be two counts, two offsets and two types for it.
///
/// ```
/// use teistro_ffi::panchanga::TsMoonEvent;
///
/// // A member crosses the boundary as its number: `Rise` is 0, `Set` 1.
/// assert_eq!((TsMoonEvent::Rise as u8, TsMoonEvent::Set as u8), (0, 1));
/// ```
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TsMoonEvent {
    /// The Moon crossed the horizon upward.
    Rise = 0,
    /// The Moon crossed it downward.
    Set = 1,
}

/// What made a muhurta yoga hold: the kind half of a tagged enum.
///
/// The payload fields sit beside it, as many as the widest variant needs
/// (`03-design/chart-at-the-boundary.md` §8). Both variants carry a vara
/// and a nakshatra; only the second carries a tithi, and the first leaves
/// `because_tithi` at zero.
///
/// ```
/// use teistro_ffi::panchanga::TsYogaCause;
///
/// // A member crosses the boundary as its number: `VaraNakshatra` is 0, `VaraTithiNakshatra` 1.
/// assert_eq!((TsYogaCause::VaraNakshatra as u8, TsYogaCause::VaraTithiNakshatra as u8), (0, 1));
/// ```
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TsYogaCause {
    /// The vara and the nakshatra the Moon was in.
    VaraNakshatra = 0,
    /// The vara, the tithi's class and the nakshatra's number of feet.
    VaraTithiNakshatra = 1,
}

impl From<YogaCause> for TsYogaCause {
    fn from(cause: YogaCause) -> TsYogaCause {
        match cause {
            YogaCause::VaraNakshatra { .. } => TsYogaCause::VaraNakshatra,
            YogaCause::VaraTithiNakshatra { .. } => TsYogaCause::VaraTithiNakshatra,
        }
    }
}

/// Whether a lunar month is ordinary, intercalary or omitted.
///
/// The Indian lunisolar calendar decides it from the count of sankrantis
/// between the month's two new moons — none is adhika, one ordinary, two
/// kshaya (`03-design/calendar-indian-lunisolar.md` §2). An exhaustive
/// match, so a kind added to the calendar breaks this build rather than
/// silently crossing as whatever came first.
///
/// ```
/// use teistro_ffi::panchanga::TsMonthKind;
///
/// // A member crosses the boundary as its number: `Nija` is 0, `Kshaya` 2.
/// assert_eq!((TsMonthKind::Nija as u8, TsMonthKind::Kshaya as u8), (0, 2));
/// ```
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TsMonthKind {
    /// One sankranti: the ordinary month.
    Nija = 0,
    /// None: intercalary, and the name repeats.
    Adhika = 1,
    /// Two: the next name is skipped this year.
    Kshaya = 2,
}

impl From<MonthKind> for TsMonthKind {
    fn from(kind: MonthKind) -> TsMonthKind {
        match kind {
            MonthKind::Nija => TsMonthKind::Nija,
            MonthKind::Adhika => TsMonthKind::Adhika,
            MonthKind::Kshaya => TsMonthKind::Kshaya,
        }
    }
}

/// Which of its day's two sunrises a limb's member was running at, which
/// is how a patro marks a member naming two days (vriddhi) or none
/// (kshaya) (`teistro::Sunrises`). An exhaustive match, as the month kind
/// is.
///
/// ```
/// use teistro_ffi::panchanga::TsSunrises;
///
/// // A member crosses the boundary as its number: `Opening` is 0, `Neither` 3.
/// assert_eq!((TsSunrises::Opening as u8, TsSunrises::Neither as u8), (0, 3));
/// ```
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TsSunrises {
    /// The day's own sunrise only: the member the day is named by.
    Opening = 0,
    /// The next day's sunrise only: the member the next day is named by.
    Next = 1,
    /// Both: the member names two days running (vriddhi).
    Both = 2,
    /// Neither: the member names no day (kshaya).
    Neither = 3,
}

impl From<Sunrises> for TsSunrises {
    fn from(sunrises: Sunrises) -> TsSunrises {
        match sunrises {
            Sunrises::Opening => TsSunrises::Opening,
            Sunrises::Next => TsSunrises::Next,
            Sunrises::Both => TsSunrises::Both,
            Sunrises::Neither => TsSunrises::Neither,
        }
    }
}

/// What to found an almanac over: a range of dates at one place.
///
/// A **range**, not a grid of dates, because that is the shape the
/// almanac itself leads with and the one that is cheaper than its parts:
/// consecutive windows share a boundary, so day *n*'s next sunrise is day
/// *n+1*'s sunrise (`03-design/panchanga-day.md` §14). A caller wanting
/// one day passes a range of one.
///
/// ```
/// use teistro_ffi::panchanga::{TS_PANCHANGA_ECLIPSES, TS_PANCHANGA_YEARS, TsPanchangaRequest};
///
/// // September 2026 at Kathmandu, its years and eclipses beside the days.
/// let request = TsPanchangaRequest {
///     struct_size: u32::try_from(size_of::<TsPanchangaRequest>())?,
///     calendar: 0,
///     sky_step_minutes: 0,
///     from_year: 2026,
///     from_month: 9,
///     from_day: 1,
///     to_month: 9,
///     to_day: 30,
///     to_year: 2026,
///     latitude_deg: 27.7172,
///     longitude_deg: 85.324,
///     altitude_m: 1400.0,
///     utc_offset_seconds: 5 * 3600 + 45 * 60,
///     sections: TS_PANCHANGA_YEARS | TS_PANCHANGA_ECLIPSES,
///     muhurta_json: core::ptr::null(),
///     festivals_json: core::ptr::null(),
///     zone_json: core::ptr::null(),
/// };
/// assert_eq!(request.sections, 3);
/// # Ok::<(), core::num::TryFromIntError>(())
/// ```
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TsPanchangaRequest {
    /// `sizeof(ts_panchanga_request)` as the caller compiled it.
    pub struct_size: u32,
    /// The calendar the range's dates are written in.
    /// `api: enum=Calendar example=0`
    pub calendar: u16,
    /// The step of the sky's track in minutes when `sections` asks for
    /// `TS_PANCHANGA_SKY`, 1 to 240; zero for ten, and zero otherwise. It
    /// was a reserved field every caller wrote zero to.
    /// `api: unit=min range=[0,240] example=0`
    pub sky_step_minutes: u16,
    /// The first day's astronomical year.
    /// `api: example=2026`
    pub from_year: i32,
    /// The first day's month, 1-based.
    /// `api: range=[1,13] example=9`
    pub from_month: u8,
    /// The first day's day of the month, 1-based.
    /// `api: range=[1,32] example=1`
    pub from_day: u8,
    /// The last day's month, 1-based.
    /// `api: range=[1,13] example=9`
    pub to_month: u8,
    /// The last day's day of the month, 1-based.
    /// `api: range=[1,32] example=30`
    pub to_day: u8,
    /// The last day's astronomical year.
    /// `api: example=2026`
    pub to_year: i32,
    /// The place's latitude, degrees north.
    /// `api: unit=deg range=[-90,90] example=27.7172`
    pub latitude_deg: f64,
    /// The place's longitude, degrees east.
    /// `api: unit=deg range=[-180,180] example=85.324`
    pub longitude_deg: f64,
    /// The place's altitude, metres above the ellipsoid.
    /// `api: unit=m range=[-500,12000] example=1400`
    pub altitude_m: f64,
    /// The local clock's offset from UTC in seconds, east positive: the
    /// clock the days' dates are read in.
    /// `api: unit=s range=[-64800,64800] example=20700`
    pub utc_offset_seconds: i32,
    /// What to answer beside the days, as a bit set:
    /// `TS_PANCHANGA_YEARS` (1) the lunar years the days fall in, in the
    /// `years` section; `TS_PANCHANGA_ECLIPSES` (2) the eclipses of the
    /// days with the place's view of each, in the `eclipses` section;
    /// `TS_PANCHANGA_NEPAL_SAMBAT` (4) each day's Nepal Sambat date, in
    /// the `nepal_sambat` section; `TS_PANCHANGA_WITHOUT_DAYS` (8) no
    /// day, only what else is asked, festivals alone then founded as
    /// only what their rules read; `TS_PANCHANGA_LAGNAS` (16) each day's
    /// lagna table, in the `lagnas` span section;
    /// `TS_PANCHANGA_HOMA_AHUTI` (32) each day's homa ahuti, in the
    /// `homa_ahuti` span section; `TS_PANCHANGA_SKY` (64) each day's sky,
    /// in the `sky` section, at `sky_step_minutes`;
    /// `TS_PANCHANGA_MARKERS` (128) each day's ganda mula, gandanta and
    /// vinchudo, in the `markers` span section; `TS_PANCHANGA_GOWRI` (256)
    /// each day's Gowri panchangam, in the `gowri` section;
    /// `TS_PANCHANGA_UNCERTAINTY` (512) each day's times' ± band from
    /// Delta T, in the `uncertainty` section; `TS_PANCHANGA_VELAS` (1024)
    /// each day's vara vela, kaala vela and kaala ratri, in the `velas`
    /// section.
    /// Zero for the days alone, which is what every
    /// caller compiled against an earlier header passes, since this was a
    /// reserved field it wrote zero to.
    ///
    /// A bit set here and a named option in every ergonomic layer, as a
    /// chart request's `sections` is (`03-design/chart-reading.md` §5).
    /// `api: example=0`
    pub sections: u32,
    /// A muhurta search over the same days, as a JSON object: `rules`,
    /// the activity's rules spelt out or a shipped set named
    /// (`RAMAN_MARRIAGE`, `BASELINE_MARRIAGE`, `RAMAN_NAMAKARANA`,
    /// `RAMAN_ANNAPRASANA`, `RAMAN_KARNAVEDHA`, `RAMAN_CHUDAKARANA`,
    /// `RAMAN_UPANAYANA`, `RAMAN_VIDYARAMBHA`, `RAMAN_GRIHA_PRAVESHA`,
    /// `RAMAN_YATRA`, `RAMAN_TRADE_PURCHASE`, `RAMAN_SELLING`,
    /// `RAMAN_NEW_CLOTHES`, `RAMAN_VEHICLE`, `CHINTAMANI_GRIHARAMBHA`,
    /// `CHINTAMANI_BHUMI_PUJA`, `CHINTAMANI_VASTU_SHANTI`,
    /// `CHINTAMANI_VIPANI`, `CHINTAMANI_VIVAHA`,
    /// `CHINTAMANI_UPANAYANA`); and,
    /// each optional,
    /// `native` (`{star, moonSign}`, whose tarabala and chandrabala are
    /// read), `ranking` (`TEXTS` or `BASELINE`), `daysWithWindows` (7),
    /// `most` (50) and `asta`, the criterion Venus's and Jupiter's
    /// combustion is seen by, named (`SURYA_SIDDHANTA`, `COMBUSTION_ORB`,
    /// `PTOLEMY`) or spelt out. A catalogue member may be written bare or
    /// in full. The answer comes back in the `muhurta` section, and the
    /// days it was judged on are this blob's own, founded once
    /// (`03-design/muhurta-at-the-boundary.md`). Null for none, which
    /// costs nothing. Refusals are named from the record every binding
    /// calls `muhurta`, as `muhurta.rules`.
    /// `api: nullable example={"rules":"RAMAN_MARRIAGE"}`
    pub muhurta_json: *const c_char,
    /// The days festival rules fall on over the same days, as a JSON
    /// object: `rules`, a shipped pack (`DHARMASINDHU`, `NEPAL`, `NEPAL_PANCHANGA`, `PITRI_PAKSHA`, `GAUDIYA`) or
    /// a list whose items name a pack or spell a rule out, a later rule
    /// replacing an earlier one with its key; an item with a `vedha` is
    /// an Ekadashi rule, one with an `after` a rule counting `days` civil
    /// days from that festival rule's day (§9.4), one with a `civilDate`
    /// or a `civilWeekday` a rule kept on a date of a calendar, one with
    /// a `sunEnters` a rule kept on the civil day the Sun enters a
    /// `nakshatra`, or its sunrise day when `reckoning` is `SUNRISE`, or
    /// `days` after it, one with a `nakshatraInMonth` a rule kept on the
    /// day a `nakshatra` holds in a `month` of a `calendar`, the later or
    /// earlier of two as `twice` says, or `days` from it, one with a
    /// `tithiInMonth` a rule kept on the day a `tithi` holds in a `month`
    /// of a `calendar`, judged at its sunrise or at the window `at`, one
    /// with an `easter` a rule kept
    /// `days` from Easter Sunday by a `GREGORIAN` or `JULIAN` `computus`
    /// (`festival-rule-language.md` §3.6), the rest festival rules,
    /// each kept on a `tithi` or on a `nakshatra` in a `paksha` (§9.7). A
    /// catalogue member may be written bare or in full. The answer comes
    /// back in the `festivals` section, over this blob's own days founded
    /// once, with the two days before and the two after, and as many more
    /// as a rule counts from another's day, the Sun's entry or a star's
    /// day, and a month either side for a star in a month, founded
    /// beside them
    /// (`03-design/festival-rules.md` §7). Null for none, which costs
    /// nothing. Refusals are named from the record every binding calls
    /// `festivals`, down to a rule's own field under `festivals.rules`.
    /// `api: nullable example={"rules":"DHARMASINDHU"}`
    pub festivals_json: *const c_char,
    /// The zone the days are reckoned on, as JSON, the record
    /// `ts_time_resolve`'s zone is written as: `{"kind": "IANA", "zone":
    /// "Asia/Kathmandu"}`. Each day is then read on its own offset,
    /// `utc_offset_seconds` is not read, and the answer's provenance names
    /// the zone's offset, source, era and database
    /// (`03-design/time-and-timezone.md` §3.4). Null for the offset.
    /// `api: nullable example={"kind":"IANA","zone":"Asia/Kathmandu"}`
    pub zone_json: *const c_char,
}

// **The handshake, which this struct carried and nothing read.**
// `struct_size` is documented as "`sizeof(ts_panchanga_request)` as the
// caller compiled it", and the entry point below dereferenced the
// pointer raw: a caller compiled against an older header passed a
// shorter struct and the library read past it, which is undefined
// behaviour rather than the `SCHEMA_VERSION` refusal the field exists to
// give. Eleven of the thirteen boundary structs with the field were
// registered; this and `TsChartRequest` were not, and they are the two
// biggest requests. `check-lints`' `handshake-is-checked` holds the
// class now.
c_struct!(TsPanchangaRequest);

/// `TS_PANCHANGA_YEARS`, the bit a caller sets in a panchanga request's
/// `sections` for the lunar years its days fall in.
///
/// Named in the header, because the bits are the boundary's vocabulary:
/// a consumer of the C ABI writes `TS_PANCHANGA_YEARS`, and every
/// generated layer writes a named option instead. An unknown bit asks
/// for nothing, as a chart request's does.
///
/// `api: constant`
///
/// ```
/// use teistro_ffi::panchanga::{TS_PANCHANGA_ECLIPSES, TS_PANCHANGA_YEARS};
///
/// // One bit of a request's `sections`, OR-ed with the others asked for.
/// assert_eq!(TS_PANCHANGA_YEARS, 1 << 0);
/// assert_eq!((TS_PANCHANGA_YEARS | TS_PANCHANGA_ECLIPSES) & TS_PANCHANGA_YEARS, TS_PANCHANGA_YEARS);
/// ```
pub const TS_PANCHANGA_YEARS: u32 = 1;

/// `TS_PANCHANGA_ECLIPSES`, the bit a caller sets in a panchanga
/// request's `sections` for the eclipses of its days and the place's view
/// of each (`03-design/eclipses.md`).
///
/// `api: constant`
///
/// ```
/// use teistro_ffi::panchanga::{TS_PANCHANGA_ECLIPSES, TS_PANCHANGA_YEARS};
///
/// // One bit of a request's `sections`, OR-ed with the others asked for.
/// assert_eq!(TS_PANCHANGA_ECLIPSES, 1 << 1);
/// assert_eq!((TS_PANCHANGA_ECLIPSES | TS_PANCHANGA_YEARS) & TS_PANCHANGA_ECLIPSES, TS_PANCHANGA_ECLIPSES);
/// ```
pub const TS_PANCHANGA_ECLIPSES: u32 = 2;

/// `TS_PANCHANGA_NEPAL_SAMBAT`, the bit a caller sets in a panchanga
/// request's `sections` for each day's Nepal Sambat date
/// (`03-design/calendar-indian-lunisolar.md` §11).
///
/// `api: constant`
///
/// ```
/// use teistro_ffi::panchanga::{TS_PANCHANGA_NEPAL_SAMBAT, TS_PANCHANGA_YEARS};
///
/// // One bit of a request's `sections`, OR-ed with the others asked for.
/// assert_eq!(TS_PANCHANGA_NEPAL_SAMBAT, 1 << 2);
/// assert_eq!((TS_PANCHANGA_NEPAL_SAMBAT | TS_PANCHANGA_YEARS) & TS_PANCHANGA_NEPAL_SAMBAT, TS_PANCHANGA_NEPAL_SAMBAT);
/// ```
pub const TS_PANCHANGA_NEPAL_SAMBAT: u32 = 4;

/// `TS_PANCHANGA_WITHOUT_DAYS`, the bit a caller sets in a panchanga
/// request's `sections` for what it asks beside the days and not the days
/// themselves: the blob then holds no day. A request for festivals alone
/// is then founded as only what their rules read of each day
/// (`03-design/festival-rules.md` §7.5), which is what a festival list
/// costs; a muhurta search or the Nepal Sambat dates still read whole
/// days, founded and not written.
///
/// `api: constant`
///
/// ```
/// use teistro_ffi::panchanga::{TS_PANCHANGA_WITHOUT_DAYS, TS_PANCHANGA_YEARS};
///
/// // One bit of a request's `sections`, OR-ed with the others asked for.
/// assert_eq!(TS_PANCHANGA_WITHOUT_DAYS, 1 << 3);
/// assert_eq!((TS_PANCHANGA_WITHOUT_DAYS | TS_PANCHANGA_YEARS) & TS_PANCHANGA_WITHOUT_DAYS, TS_PANCHANGA_WITHOUT_DAYS);
/// ```
pub const TS_PANCHANGA_WITHOUT_DAYS: u32 = 8;

/// `TS_PANCHANGA_LAGNAS`, the bit a caller sets in a panchanga request's
/// `sections` for each day's lagna table, in the `lagnas` span section:
/// every sign rising from sunrise to the next sunrise, from the
/// ascendant `panchanga.lagna_table` names
/// (`03-design/amrit-kalam-and-lagnas.md` §2). About four hundred
/// ascendants a day, so a request that does not set it pays nothing.
///
/// `api: constant`
///
/// ```
/// use teistro_ffi::panchanga::{TS_PANCHANGA_LAGNAS, TS_PANCHANGA_YEARS};
///
/// // One bit of a request's `sections`, OR-ed with the others asked for.
/// assert_eq!(TS_PANCHANGA_LAGNAS, 1 << 4);
/// assert_eq!((TS_PANCHANGA_LAGNAS | TS_PANCHANGA_YEARS) & TS_PANCHANGA_LAGNAS, TS_PANCHANGA_LAGNAS);
/// ```
pub const TS_PANCHANGA_LAGNAS: u32 = 16;

/// `TS_PANCHANGA_HOMA_AHUTI`, the bit a caller sets in a panchanga
/// request's `sections` for each day's homa ahuti, in the `homa_ahuti`
/// span section: the graha whose mouth an oblation falls in, by the
/// Moon's nakshatra counted from the Sun's in threes (Muhurta
/// Chintamani, Nakshatra-prakarana v. 35; crux C751). The Sun's stars
/// cost a search a day does not otherwise make, so a request that does
/// not set it pays nothing.
///
/// `api: constant`
///
/// ```
/// use teistro_ffi::panchanga::{TS_PANCHANGA_HOMA_AHUTI, TS_PANCHANGA_LAGNAS};
///
/// // One bit of a request's `sections`, OR-ed with the others asked for.
/// assert_eq!(TS_PANCHANGA_HOMA_AHUTI, 1 << 5);
/// assert_eq!((TS_PANCHANGA_HOMA_AHUTI | TS_PANCHANGA_LAGNAS) & TS_PANCHANGA_LAGNAS, TS_PANCHANGA_LAGNAS);
/// ```
pub const TS_PANCHANGA_HOMA_AHUTI: u32 = 32;

/// `TS_PANCHANGA_SKY`, the bit a caller sets in a panchanga request's
/// `sections` for each day's sky, in the `sky` section: the paths of the
/// Sun and the Moon at `sky_step_minutes`, their rises, transits and sets
/// as exact points, and the Moon's lit shape from the place
/// (`03-design/day-sky.md`). A request that does not set it pays nothing.
///
/// `api: constant`
///
/// ```
/// use teistro_ffi::panchanga::{TS_PANCHANGA_HOMA_AHUTI, TS_PANCHANGA_SKY};
///
/// // One bit of a request's `sections`, OR-ed with the others asked for.
/// assert_eq!(TS_PANCHANGA_SKY, 1 << 6);
/// assert_eq!((TS_PANCHANGA_SKY | TS_PANCHANGA_HOMA_AHUTI) & TS_PANCHANGA_SKY, TS_PANCHANGA_SKY);
/// ```
pub const TS_PANCHANGA_SKY: u32 = 64;

/// `TS_PANCHANGA_MARKERS`, the bit a caller sets in a panchanga request's
/// `sections` for each day's markers from the Moon alone, in the
/// `markers` span section: ganda mula, gandanta and vinchudo
/// (`03-design/day-markers.md` §3). A request that does not set it pays
/// nothing.
///
/// `api: constant`
///
/// ```
/// use teistro_ffi::panchanga::{TS_PANCHANGA_MARKERS, TS_PANCHANGA_SKY};
///
/// // One bit of a request's `sections`, OR-ed with the others asked for.
/// assert_eq!(TS_PANCHANGA_MARKERS, 1 << 7);
/// assert_eq!((TS_PANCHANGA_MARKERS | TS_PANCHANGA_SKY) & TS_PANCHANGA_MARKERS, TS_PANCHANGA_MARKERS);
/// ```
pub const TS_PANCHANGA_MARKERS: u32 = 128;

/// `TS_PANCHANGA_GOWRI`, the bit a caller sets in a panchanga request's
/// `sections` for each day's Gowri panchangam, in the `gowri` section:
/// eight Gowri of the daylight and eight of the night, a printed reading
/// (`03-design/gowri-panchangam.md`, crux C1052). A request that does not
/// set it pays nothing.
///
/// `api: constant`
///
/// ```
/// use teistro_ffi::panchanga::{TS_PANCHANGA_GOWRI, TS_PANCHANGA_MARKERS};
///
/// // One bit of a request's `sections`, OR-ed with the others asked for.
/// assert_eq!(TS_PANCHANGA_GOWRI, 1 << 8);
/// assert_eq!((TS_PANCHANGA_GOWRI | TS_PANCHANGA_MARKERS) & TS_PANCHANGA_GOWRI, TS_PANCHANGA_GOWRI);
/// ```
pub const TS_PANCHANGA_GOWRI: u32 = 256;

/// A month's decision margin as the `days` columns from `month_marginal`
/// to `closing_margin_minutes`: zeros for a month that carries none,
/// which is only one the coverage cuts (SR-92, SR-136).
fn month_margin(margin: Option<MonthMargin>) -> [FixedValue; 7] {
    let Some(margin) = margin else {
        return [
            flag(false),
            0.0.into(),
            0.0.into(),
            0.0.into(),
            0.0.into(),
            0.0.into(),
            0.0.into(),
        ];
    };
    let (opening, closing) = (margin.opening, margin.closing);
    [
        flag(margin.marginal),
        opening.new_moon.get().into(),
        opening.degrees.into(),
        opening.minutes.into(),
        closing.new_moon.get().into(),
        closing.degrees.into(),
        closing.minutes.into(),
    ]
}

/// `TS_PANCHANGA_UNCERTAINTY`, the bit a caller sets in a panchanga
/// request's `sections` for each day's times' ± band from Delta T, in the
/// `uncertainty` section: the Delta T the day was reckoned under, its
/// band, and the one-sigma band of the limbs' ends, the sunrise and the
/// moonrise (SR-104, `03-design/time-and-timezone.md` §3.5). A request
/// that does not set it pays nothing.
///
/// `api: constant`
///
/// ```
/// use teistro_ffi::panchanga::{TS_PANCHANGA_GOWRI, TS_PANCHANGA_UNCERTAINTY};
///
/// // One bit of a request's `sections`, OR-ed with the others asked for.
/// assert_eq!(TS_PANCHANGA_UNCERTAINTY, 1 << 9);
/// assert_eq!((TS_PANCHANGA_UNCERTAINTY | TS_PANCHANGA_GOWRI) & TS_PANCHANGA_GOWRI, TS_PANCHANGA_GOWRI);
/// ```
pub const TS_PANCHANGA_UNCERTAINTY: u32 = 512;

/// `TS_PANCHANGA_VELAS`, the bit a caller sets in a panchanga request's
/// `sections` for each day's vara vela, kaala vela and kaala ratri, in
/// the `velas` section (#533, crux C2448). A request that does not set it
/// pays nothing.
///
/// `api: constant`
///
/// ```
/// use teistro_ffi::panchanga::{TS_PANCHANGA_GOWRI, TS_PANCHANGA_VELAS};
///
/// // One bit of a request's `sections`, OR-ed with the others asked for.
/// assert_eq!(TS_PANCHANGA_VELAS, 1 << 10);
/// assert_eq!((TS_PANCHANGA_VELAS | TS_PANCHANGA_GOWRI) & TS_PANCHANGA_VELAS, TS_PANCHANGA_VELAS);
/// ```
pub const TS_PANCHANGA_VELAS: u32 = 1024;

/// A day's own values, in the order `days` declares them.
#[must_use]
fn day_row(day: &Panchanga, stated: Option<&ClockReading>) -> Vec<FixedValue> {
    let mut row = interval(day.window);
    row.extend([
        FixedValue::from(u64::from(day.month.month.id())),
        u64::from(day.month.amanta.id()).into(),
        u64::from(day.month.purnimanta.id()).into(),
        u64::from(day.month.paksha.id()).into(),
        (TsMonthKind::from(day.month.kind) as u64).into(),
    ]);
    row.extend(month_margin(day.month.margin));
    row.extend([
        u64::from(day.sun.ayana.id()).into(),
        u64::from(day.sun.ritu.id()).into(),
        u64::from(day.omens.disha_shool.id()).into(),
        flag(day.sun.sankranti.is_some()),
        day.sun
            .sankranti
            .map_or(0.0, teistro_core::quantity::JulianDay::get)
            .into(),
        flag(day.muhurtas.abhijit.is_some()),
    ]);
    row.extend(interval(day.muhurtas.abhijit.unwrap_or(EMPTY)));
    row.extend([
        flag(day.muhurtas.abhijit_effective),
        flag(day.muhurtas.brahma.is_some()),
    ]);
    row.extend(interval(day.muhurtas.brahma.unwrap_or(EMPTY)));
    row.extend(interval(day.moon.window));
    // The clock a zone stamped on the day, or the offset the answer states.
    let clock = day.clock.as_ref().or(stated);
    row.push(i64::from(clock.map_or(0, |clock| clock.offset.seconds())).into());
    row
}

/// How many rows of each per-day section belong to a day, in the order
/// `counts` declares them.
#[must_use]
fn count_row(day: &Panchanga) -> Vec<FixedValue> {
    [
        day.limbs.tithi.len(),
        day.limbs.nakshatra.len(),
        day.limbs.yoga.len(),
        day.limbs.karana.len(),
        day.omens.panchaka.len(),
        day.moon.signs.len(),
        day.sun.signs.len(),
        day.kaalas.len(),
        day.choghadiya.len(),
        day.horas.len(),
        day.muhurtas.daylight.len() + day.muhurtas.night.len(),
        day.moon.rises.len() + day.moon.sets.len(),
        day.omens.yogas.len(),
        day.omens.varjyam.len(),
        day.nakshatra_shool().len(),
        day.chandra_vasa().len(),
        day.chandrashtama().len(),
        day.omens.amrit_kalam.len(),
        day.lagnas.len(),
        day.agni_vasa().len(),
        day.rahu_vasa().len(),
        usize::from(day.punya_kala.is_some()),
        day.homa_ahuti.len(),
        day.ashubha_yogas().len(),
        day.bhadra_vasa().len(),
        day.shiva_vasa.len(),
        usize::from(day.named_panchaka.is_some()),
        day.markers.len(),
        day.gowri.len(),
        usize::from(day.uncertainty.is_some()),
        usize::from(maha_punya_kala(day).is_some()),
        day.velas.len(),
    ]
    .into_iter()
    .map(|count| u64::try_from(count).unwrap_or(u64::MAX).into())
    .collect()
}

/// An interval that stands for an absent one, beside a presence flag
/// that is what actually says so.
const EMPTY: Interval = Interval {
    from: teistro_core::quantity::JulianDay::literal(0.0),
    to: teistro_core::quantity::JulianDay::literal(0.0),
};

/// An interval as the two columns every section writes it in.
#[must_use]
fn interval(at: Interval) -> Vec<FixedValue> {
    vec![at.from.get().into(), at.to.get().into()]
}

/// A boolean as the byte a column carries, since the format has no
/// boolean of its own.
#[must_use]
fn flag(yes: bool) -> FixedValue {
    u64::from(yes).into()
}

/// One list's spans across the batch, days outermost.
///
/// Seven of the panchanga's lists are a `Span<T>` of some catalogue, so
/// this is written once and the member's id is the only thing that
/// differs.
fn span_rows<T>(
    days: &[Panchanga],
    list: impl Fn(&Panchanga) -> &[Span<T>],
    id: impl Fn(&T) -> u16,
) -> Result<Vec<Vec<FixedValue>>, Error> {
    let mut rows = Vec::new();
    for day in days {
        for span in list(day) {
            rows.push(span_row(day, span, &id)?);
        }
    }
    Ok(rows)
}

/// One span as the row every span section writes: its member, its whole
/// and the part inside the day, the sunrises it holds, where its whole
/// ends in ghatis, and its margin from the nearer sunrise (SR-95).
fn span_row<T>(
    day: &Panchanga,
    span: &Span<T>,
    id: impl Fn(&T) -> u16,
) -> Result<Vec<FixedValue>, Error> {
    let mut row = vec![u64::from(id(&span.member)).into()];
    row.extend(interval(span.whole));
    row.extend(interval(span.inside));
    row.push((TsSunrises::from(day.sunrises(span)) as u64).into());
    let ends = day.ghati_pala(span.whole.to)?;
    row.extend([ends.ghati, ends.pala, ends.vipala].map(|part| FixedValue::from(u64::from(part))));
    row.push(day.margin_minutes(span).into());
    Ok(row)
}

/// [`span_rows`] over a list a day reads off spans it holds rather than
/// keeps, such as the nakshatra shool from its nakshatras.
fn owned_span_rows<T>(
    days: &[Panchanga],
    list: impl Fn(&Panchanga) -> Vec<Span<T>>,
    id: impl Fn(&T) -> u16,
) -> Result<Vec<Vec<FixedValue>>, Error> {
    let mut rows = Vec::new();
    for day in days {
        for span in &list(day) {
            rows.push(span_row(day, span, &id)?);
        }
    }
    Ok(rows)
}

/// The seven lists that are a span of a catalogue's members.
type Spans = (
    Vec<Vec<FixedValue>>,
    Vec<Vec<FixedValue>>,
    Vec<Vec<FixedValue>>,
    Vec<Vec<FixedValue>>,
    Vec<Vec<FixedValue>>,
    Vec<Vec<FixedValue>>,
    Vec<Vec<FixedValue>>,
);

/// The six lists that are a period or an event.
type Periods = (
    Vec<Vec<FixedValue>>,
    Vec<Vec<FixedValue>>,
    Vec<Vec<FixedValue>>,
    Vec<Vec<FixedValue>>,
    Vec<Vec<FixedValue>>,
    Vec<Vec<FixedValue>>,
);

/// Every span list, concatenated days outermost.
fn spans(days: &[Panchanga]) -> Result<Spans, Error> {
    let tithi = span_rows(days, |day| &day.limbs.tithi, |m| m.id())?;
    let nakshatra = span_rows(days, |day| &day.limbs.nakshatra, |m| m.id())?;
    let yoga = span_rows(days, |day| &day.limbs.yoga, |m| m.id())?;
    let karana = span_rows(days, |day| &day.limbs.karana, |m| m.id())?;
    let panchaka = span_rows(days, |day| &day.omens.panchaka, |m| m.id())?;
    let moon_signs = span_rows(days, |day| &day.moon.signs, |m| m.id())?;
    let sun_signs = span_rows(days, |day| &day.sun.signs, |m| m.id())?;

    Ok((
        tithi, nakshatra, yoga, karana, panchaka, moon_signs, sun_signs,
    ))
}

/// One half of a day's muhurtas, each with whether it is the daylight's and
/// whether the day's vara censures it, which a durmuhurta names by its half
/// and its number in it from one.
fn muhurta_half<'a>(
    day: &'a Panchanga,
    half: &'a [Interval],
    daylight: bool,
) -> impl Iterator<Item = (Interval, bool, bool)> + 'a {
    (1_u8..).zip(half).map(move |(number, at)| {
        let censured = day
            .durmuhurtas
            .iter()
            .any(|durmuhurta| durmuhurta.is_daytime == daylight && durmuhurta.number == number);
        (*at, daylight, censured)
    })
}

/// Every period and event list, concatenated days outermost.
fn periods(days: &[Panchanga]) -> Periods {
    let kaalas: Vec<Vec<FixedValue>> = days
        .iter()
        .flat_map(|day| day.kaalas.iter())
        .map(|kaala| {
            let mut row = vec![u64::from(kaala.kaala.id()).into()];
            row.extend(interval(kaala.at));
            row
        })
        .collect();
    let choghadiya: Vec<Vec<FixedValue>> = days
        .iter()
        .flat_map(|day| day.choghadiya.iter())
        .map(|part| {
            let mut row = vec![
                u64::from(part.choghadiya.id()).into(),
                u64::from(part.lord.id()).into(),
            ];
            row.extend(interval(part.at));
            row.push(flag(part.is_daytime));
            row
        })
        .collect();
    let horas: Vec<Vec<FixedValue>> = days
        .iter()
        .flat_map(|day| day.horas.iter())
        .map(|hora| {
            vec![
                u64::from(hora.number).into(),
                u64::from(hora.lord.id()).into(),
                hora.start.get().into(),
                hora.end.get().into(),
            ]
        })
        .collect();
    // The daylight's fifteen then the night's, per day, so a reader
    // walking the section in order walks the day in order. A durmuhurta
    // is one of these by its half and its number in it, so it is marked
    // on its row rather than written again.
    let muhurtas: Vec<Vec<FixedValue>> = days
        .iter()
        .flat_map(|day| {
            muhurta_half(day, &day.muhurtas.daylight, true).chain(muhurta_half(
                day,
                &day.muhurtas.night,
                false,
            ))
        })
        .map(|(at, daylight, censured)| {
            let mut row = interval(at);
            row.extend([flag(daylight), flag(censured)]);
            row
        })
        .collect();
    let moon_events: Vec<Vec<FixedValue>> = days
        .iter()
        .flat_map(|day| {
            day.moon
                .rises
                .iter()
                .map(|at| (at, TsMoonEvent::Rise))
                .chain(day.moon.sets.iter().map(|at| (at, TsMoonEvent::Set)))
        })
        .map(|(at, kind)| vec![(kind as u64).into(), at.get().into()])
        .collect();
    let muhurta_yogas: Vec<Vec<FixedValue>> = days
        .iter()
        .flat_map(|day| day.omens.yogas.iter())
        .map(|held| {
            let kind = TsYogaCause::from(held.because);
            let (vara, tithi, nakshatra) = match held.because {
                YogaCause::VaraNakshatra { vara, nakshatra } => (vara.id(), 0, nakshatra.id()),
                YogaCause::VaraTithiNakshatra {
                    vara,
                    tithi,
                    nakshatra,
                } => (vara.id(), tithi.id(), nakshatra.id()),
            };
            let mut row = vec![u64::from(held.yoga.id()).into()];
            row.extend(interval(held.at));
            let tail: [FixedValue; 4] = [
                (kind as u64).into(),
                u64::from(vara).into(),
                u64::from(tithi).into(),
                u64::from(nakshatra).into(),
            ];
            row.extend(tail);
            row
        })
        .collect();

    (
        kaalas,
        choghadiya,
        horas,
        muhurtas,
        moon_events,
        muhurta_yogas,
    )
}

/// Every ragged section's rows, concatenated across the batch.
///
/// Days outermost, so a day's share of each list is the slice its
/// `counts` row names. Built in one pass so `encode` reads as the order
/// the sections are written rather than as thirteen loops.
struct RaggedRows {
    tithi: Vec<Vec<FixedValue>>,
    nakshatra: Vec<Vec<FixedValue>>,
    yoga: Vec<Vec<FixedValue>>,
    karana: Vec<Vec<FixedValue>>,
    panchaka: Vec<Vec<FixedValue>>,
    moon_signs: Vec<Vec<FixedValue>>,
    sun_signs: Vec<Vec<FixedValue>>,
    kaalas: Vec<Vec<FixedValue>>,
    choghadiya: Vec<Vec<FixedValue>>,
    horas: Vec<Vec<FixedValue>>,
    muhurtas: Vec<Vec<FixedValue>>,
    moon_events: Vec<Vec<FixedValue>>,
    muhurta_yogas: Vec<Vec<FixedValue>>,
    varjyam: Vec<Vec<FixedValue>>,
    nakshatra_shool: Vec<Vec<FixedValue>>,
    chandra_vasa: Vec<Vec<FixedValue>>,
    chandrashtama: Vec<Vec<FixedValue>>,
    amrit_kalam: Vec<Vec<FixedValue>>,
    lagnas: Vec<Vec<FixedValue>>,
    agni_vasa: Vec<Vec<FixedValue>>,
    rahu_vasa: Vec<Vec<FixedValue>>,
    punya_kala: Vec<Vec<FixedValue>>,
    homa_ahuti: Vec<Vec<FixedValue>>,
    ashubha_yogas: Vec<Vec<FixedValue>>,
    bhadra_vasa: Vec<Vec<FixedValue>>,
    shiva_vasa: Vec<Vec<FixedValue>>,
    named_panchaka: Vec<Vec<FixedValue>>,
    markers: Vec<Vec<FixedValue>>,
    gowri: Vec<Vec<FixedValue>>,
    uncertainty: Vec<Vec<FixedValue>>,
    maha_punya_kala: Vec<Vec<FixedValue>>,
    velas: Vec<Vec<FixedValue>>,
}

impl RaggedRows {
    fn of(days: &[Panchanga]) -> Result<RaggedRows, Error> {
        let (tithi, nakshatra, yoga, karana, panchaka, moon_signs, sun_signs) = spans(days)?;
        let (kaalas, choghadiya, horas, muhurtas, moon_events, muhurta_yogas) = periods(days);
        Ok(RaggedRows {
            tithi,
            nakshatra,
            yoga,
            karana,
            panchaka,
            moon_signs,
            sun_signs,
            kaalas,
            choghadiya,
            horas,
            muhurtas,
            moon_events,
            muhurta_yogas,
            varjyam: span_rows(days, |day| &day.omens.varjyam, |m| m.id())?,
            nakshatra_shool: owned_span_rows(days, Panchanga::nakshatra_shool, |m| m.id())?,
            chandra_vasa: owned_span_rows(days, Panchanga::chandra_vasa, |m| m.id())?,
            chandrashtama: owned_span_rows(days, Panchanga::chandrashtama, |m| m.id())?,
            amrit_kalam: span_rows(days, |day| &day.omens.amrit_kalam, |m| m.id())?,
            lagnas: span_rows(days, |day| &day.lagnas, |m| m.id())?,
            agni_vasa: owned_span_rows(days, Panchanga::agni_vasa, |m| m.id())?,
            rahu_vasa: owned_span_rows(days, Panchanga::rahu_vasa, |m| m.id())?,
            punya_kala: owned_span_rows(
                days,
                |day| day.punya_kala.iter().map(|kala| kala.span).collect(),
                |m| m.id(),
            )?,
            homa_ahuti: span_rows(days, |day| &day.homa_ahuti, |m| m.id())?,
            ashubha_yogas: owned_span_rows(days, Panchanga::ashubha_yogas, |m| m.id())?,
            bhadra_vasa: owned_span_rows(days, Panchanga::bhadra_vasa, |m| m.id())?,
            shiva_vasa: span_rows(days, |day| &day.shiva_vasa, |m| m.id())?,
            named_panchaka: owned_span_rows(
                days,
                |day| day.named_panchaka.into_iter().collect(),
                |m| m.id(),
            )?,
            markers: span_rows(days, |day| &day.markers, |m| m.id())?,
            gowri: days
                .iter()
                .flat_map(|day| day.gowri.iter())
                .map(|part| {
                    let mut row = vec![u64::from(part.gowri.id()).into()];
                    row.extend(interval(part.at));
                    row.push(flag(part.is_daytime));
                    row
                })
                .collect(),
            velas: days
                .iter()
                .flat_map(|day| day.velas.iter())
                .map(|part| {
                    let mut row = vec![u64::from(part.vela.id()).into()];
                    row.extend(interval(part.at));
                    row.push(flag(part.is_daytime));
                    row
                })
                .collect(),
            uncertainty: days
                .iter()
                .filter_map(|day| day.uncertainty)
                .map(|band| {
                    // A band Delta T does not state crosses as zero, with
                    // `stated` 0 saying so.
                    let sigma = |value: Option<f64>| FixedValue::from(value.unwrap_or(0.0));
                    vec![
                        band.delta_t_seconds.into(),
                        u64::from(crate::time::TsDeltaTBand::from(band.band) as u8).into(),
                        flag(band.limbs_seconds.is_some()),
                        sigma(band.limbs_seconds),
                        sigma(band.sunrise_seconds),
                        sigma(band.moonrise_seconds),
                    ]
                })
                .collect(),
            maha_punya_kala: owned_span_rows(
                days,
                |day| maha_punya_kala(day).into_iter().collect(),
                |m| m.id(),
            )?,
        })
    }
}

/// The day's maha punya kala as the span its section writes.
fn maha_punya_kala(day: &Panchanga) -> Option<Span<teistro_core::catalogue::Rashi>> {
    day.punya_kala.as_ref().and_then(PunyaKala::maha_span)
}

/// The JSON sections answered beside the days, each the canonical
/// envelope a section carries and empty when it was not asked for.
///
/// ```
/// use teistro_ffi::panchanga::Beside;
///
/// // Nothing asked beside the days.
/// let beside = Beside::default();
/// assert!(beside.muhurta.is_empty() && beside.festivals.is_empty());
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct Beside<'a> {
    /// The `muhurta` section.
    pub muhurta: &'a str,
    /// The `festivals` section.
    pub festivals: &'a str,
    /// The `years` section.
    pub years: &'a str,
    /// The `eclipses` section.
    pub eclipses: &'a str,
    /// The `nepal_sambat` section.
    pub nepal_sambat: &'a str,
    /// The `sky` section.
    pub sky: &'a str,
}

/// A batch of almanacs as the blob its schema describes.
///
/// Every per-day list runs days outermost and is concatenated across the
/// batch, with `counts` saying how many rows are each day's. A batch of
/// one is the ordinary case and the counts say so.
///
/// ```
/// use teistro_core::catalogue::Calendar;
/// use teistro_core::envelope::{Hash, Provenance, Version};
/// use teistro_core::quantity::{Altitude, Latitude, Longitude, Place};
/// use teistro_ffi::panchanga::{Beside, encode};
///
/// let place = Place::new(Latitude::literal(27.7172), Longitude::literal(85.324), Altitude::literal(1400.0));
/// let provenance = Provenance::new(
///     Version::new(0, 1, 0), 1, 1, "nepali-drik",
///     Hash::of(b"settings"), Hash::of(b"input"),
/// );
/// // A batch of no days is still a blob, its counts saying so.
/// let blob = encode(&[], &place, Calendar::Gregorian, &provenance, &[], &Beside::default())?;
/// assert_eq!(blob[..4], *b"TSRB");
/// # Ok::<(), teistro_core::error::Error>(())
/// ```
///
/// # Errors
///
/// Whatever the writer refuses: a section the schema does not have, or a
/// column of the wrong length. Neither can happen for a value this crate
/// built, so a failure here is a schema that has drifted from this
/// function rather than a caller's mistake.
pub fn encode(
    days: &[Panchanga],
    place: &Place,
    calendar: Calendar,
    provenance: &Provenance,
    hashes: &[teistro::Hash],
    beside: &Beside<'_>,
) -> Result<Vec<u8>, Error> {
    let hashes = crate::support::hashes_text(hashes, days.len())?;
    let schema = crate::schemas::panchanga();
    let mut writer = Writer::new(&schema);
    let day_count = u64::try_from(days.len()).unwrap_or(u64::MAX);
    let first = days.first();
    let convention = first
        .and_then(|day| TsLunarMonth::of(day.month.convention))
        .map_or(u64::from(u8::MAX), |month| month as u64);
    let model = first.map_or("", |day| day.day.model.as_str());

    let ragged = RaggedRows::of(days)?;
    let stated = provenance.time.clock.as_ref();
    let day_rows: Vec<Vec<FixedValue>> = days.iter().map(|day| day_row(day, stated)).collect();
    let count_rows: Vec<Vec<FixedValue>> = days.iter().map(count_row).collect();
    let local_days: Vec<Vec<FixedValue>> = days
        .iter()
        .map(|day| crate::day::day_values(&day.day))
        .collect();

    let write = || -> Result<Vec<u8>, teistro_idl::blob::BlobError> {
        writer.fixed(
            "summary",
            &[
                day_count.into(),
                place.latitude.get().into(),
                place.longitude.get().into(),
                place.altitude.get().into(),
                u64::from(calendar.id()).into(),
                convention.into(),
            ],
        )?;
        writer.rows("days", &day_rows)?;
        writer.rows("counts", &count_rows)?;
        writer.rows("day", &local_days)?;
        writer.rows("tithi", &ragged.tithi)?;
        writer.rows("nakshatra", &ragged.nakshatra)?;
        writer.rows("yoga", &ragged.yoga)?;
        writer.rows("karana", &ragged.karana)?;
        writer.rows("panchaka", &ragged.panchaka)?;
        writer.rows("moon_signs", &ragged.moon_signs)?;
        writer.rows("sun_signs", &ragged.sun_signs)?;
        writer.rows("kaalas", &ragged.kaalas)?;
        writer.rows("choghadiya", &ragged.choghadiya)?;
        writer.rows("horas", &ragged.horas)?;
        writer.rows("muhurtas", &ragged.muhurtas)?;
        writer.rows("moon_events", &ragged.moon_events)?;
        writer.rows("muhurta_yogas", &ragged.muhurta_yogas)?;
        writer.bytes("model", model.as_bytes())?;
        writer.bytes(
            "provenance_json",
            teistro_core::envelope::canonical_json(provenance).as_bytes(),
        )?;
        writer.bytes("content_hashes", hashes.as_bytes())?;
        writer.bytes("muhurta", beside.muhurta.as_bytes())?;
        writer.bytes("festivals", beside.festivals.as_bytes())?;
        writer.bytes("years", beside.years.as_bytes())?;
        writer.bytes("eclipses", beside.eclipses.as_bytes())?;
        writer.bytes("nepal_sambat", beside.nepal_sambat.as_bytes())?;
        writer.rows("varjyam", &ragged.varjyam)?;
        writer.rows("nakshatra_shool", &ragged.nakshatra_shool)?;
        writer.rows("chandra_vasa", &ragged.chandra_vasa)?;
        writer.rows("chandrashtama", &ragged.chandrashtama)?;
        writer.rows("amrit_kalam", &ragged.amrit_kalam)?;
        writer.rows("lagnas", &ragged.lagnas)?;
        writer.rows("agni_vasa", &ragged.agni_vasa)?;
        writer.rows("rahu_vasa", &ragged.rahu_vasa)?;
        writer.rows("punya_kala", &ragged.punya_kala)?;
        writer.rows("homa_ahuti", &ragged.homa_ahuti)?;
        writer.rows("ashubha_yogas", &ragged.ashubha_yogas)?;
        writer.rows("bhadra_vasa", &ragged.bhadra_vasa)?;
        writer.rows("shiva_vasa", &ragged.shiva_vasa)?;
        writer.rows("named_panchaka", &ragged.named_panchaka)?;
        writer.bytes("sky", beside.sky.as_bytes())?;
        writer.rows("markers", &ragged.markers)?;
        writer.rows("gowri", &ragged.gowri)?;
        writer.rows("uncertainty", &ragged.uncertainty)?;
        writer.rows("maha_punya_kala", &ragged.maha_punya_kala)?;
        writer.rows("velas", &ragged.velas)?;
        writer.finish()
    };
    write().map_err(|error| {
        Error::new(
            Status::Internal,
            format!("the panchanga blob could not be written: {error}"),
        )
    })
}

/// `beside` with the sky `sections` asks for, at `step` minutes, zero for
/// the default; a step with no sky asked is refused rather than ignored.
fn with_sky(
    beside: teistro::AlmanacRequest,
    sections: u32,
    step: u16,
) -> Result<teistro::AlmanacRequest, Error> {
    if sections & TS_PANCHANGA_SKY == TS_PANCHANGA_SKY {
        let step = match step {
            0 => SkyStep::default(),
            minutes => SkyStep::of_minutes(minutes)?,
        };
        Ok(beside.with_sky(step))
    } else if step == 0 {
        Ok(beside)
    } else {
        Err(
            Error::invalid_arg("a sky step asks for no sky without `TS_PANCHANGA_SKY`")
                .with_field("sky_step_minutes"),
        )
    }
}

/// `beside` with every section a bit of `sections` asks for, beside the
/// day's sky, which also reads its step.
fn with_sections(mut beside: teistro::AlmanacRequest, sections: u32) -> teistro::AlmanacRequest {
    type Ask = fn(teistro::AlmanacRequest) -> teistro::AlmanacRequest;
    let asks: [(u32, Ask); 10] = [
        (TS_PANCHANGA_YEARS, teistro::AlmanacRequest::with_years),
        (
            TS_PANCHANGA_ECLIPSES,
            teistro::AlmanacRequest::with_eclipses,
        ),
        (
            TS_PANCHANGA_NEPAL_SAMBAT,
            teistro::AlmanacRequest::with_nepal_sambat,
        ),
        (TS_PANCHANGA_LAGNAS, teistro::AlmanacRequest::with_lagnas),
        (
            TS_PANCHANGA_HOMA_AHUTI,
            teistro::AlmanacRequest::with_homa_ahuti,
        ),
        (TS_PANCHANGA_MARKERS, teistro::AlmanacRequest::with_markers),
        (TS_PANCHANGA_GOWRI, teistro::AlmanacRequest::with_gowri),
        (TS_PANCHANGA_VELAS, teistro::AlmanacRequest::with_velas),
        (
            TS_PANCHANGA_UNCERTAINTY,
            teistro::AlmanacRequest::with_uncertainty,
        ),
        (
            TS_PANCHANGA_WITHOUT_DAYS,
            teistro::AlmanacRequest::without_days,
        ),
    ];
    for (bit, ask) in asks {
        if sections & bit == bit {
            beside = ask(beside);
        }
    }
    beside
}

/// Founds the almanac of every day in a range at one place and answers
/// with its blob: the four moving limbs, the periods, the lunar month,
/// what the Moon and the Sun did, and what each day is said to be.
///
/// A **range** rather than a grid, because consecutive windows share a
/// boundary — day *n*'s next sunrise is day *n+1*'s sunrise — so a month
/// of days is much cheaper than thirty days computed separately. A caller
/// wanting one day passes a range of one. A range holding more than a
/// year and a day is `OUT_OF_RANGE` naming the limit.
///
/// Everything but the request is the context's settings, so two calls
/// under one context are comparable and the settings hash says why.
///
/// A context without an ephemeris is `CAPABILITY`; a provider failure is
/// `PROVIDER` with the provider's own code in the last error. A polar day
/// under `day.polar_day_policy = UNDEFINED` is `UNSUPPORTED` naming the
/// policies that would synthesise one.
///
/// `api: blob=panchanga`
///
/// ```
/// # #[cfg(feature = "builtin-ephemeris")] {
/// # use teistro_ffi::context::{OptionTexts, TsContext};
/// #
/// # let ctx = TsContext::build(&OptionTexts::default(), teistro::Ephemeris::Builtin)?;
/// # fn bytes(mut blob: teistro_ffi::blob::TsBlob) -> Vec<u8> {
/// #     // SAFETY: the library wrote `len` bytes at `data`.
/// #     let bytes = unsafe { core::slice::from_raw_parts(blob.data, blob.len) }.to_vec();
/// #     // SAFETY: a descriptor the library wrote, freed once.
/// #     unsafe { teistro_ffi::blob::ts_blob_free(&raw mut blob) };
/// #     bytes
/// # }
/// use teistro_core::Status;
/// use teistro_ffi::blob::TsBlob;
/// use teistro_ffi::panchanga::{TsPanchangaRequest, ts_panchanga_days};
/// use teistro_idl::blob::Reader;
///
/// // A week of September 2026 at Kathmandu.
/// let request = TsPanchangaRequest {
///     struct_size: u32::try_from(size_of::<TsPanchangaRequest>())?,
///     calendar: 0, sky_step_minutes: 0,
///     from_year: 2026, from_month: 9, from_day: 1,
///     to_month: 9, to_day: 7, to_year: 2026,
///     latitude_deg: 27.7172, longitude_deg: 85.324, altitude_m: 1400.0,
///     utc_offset_seconds: 20_700, sections: 0,
///     muhurta_json: core::ptr::null(), festivals_json: core::ptr::null(), zone_json: core::ptr::null(),
/// };
/// let mut blob = TsBlob::empty();
/// // SAFETY: a live context, a sized request and a writable slot.
/// assert_eq!(unsafe { ts_panchanga_days(&raw const ctx, &raw const request, &raw mut blob) }, Status::Ok);
/// let bytes = bytes(blob);
/// let schema = teistro_ffi::schemas::panchanga();
/// let reader = Reader::parse(&bytes, &schema)?;
/// assert_eq!(reader.field("summary", "day_count")?.as_i64(), 7);
/// # }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Safety
///
/// `context` must be a live handle; `request` valid for a read; `out_blob`
/// valid for a write.
#[cfg_attr(not(test), unsafe(no_mangle))]
pub unsafe extern "C" fn ts_panchanga_days(
    context: *const TsContext,
    request: *const TsPanchangaRequest,
    out_blob: *mut TsBlob,
) -> Status {
    with_context(context, |ctx| {
        // SAFETY: the caller promises a readable request; `read_in`
        // checks the handshake before anything else reads a field.
        let asked = *unsafe { read_in(request, "request") }?;
        let place = Place::new(
            Latitude::try_new(asked.latitude_deg)
                .map_err(|e| Error::from(e).with_field("latitude_deg"))?,
            Longitude::try_new(asked.longitude_deg)
                .map_err(|e| Error::from(e).with_field("longitude_deg"))?,
            Altitude::try_new(asked.altitude_m)
                .map_err(|e| Error::from(e).with_field("altitude_m"))?,
        );
        let asked_calendar = Calendar::from_id(asked.calendar).ok_or_else(|| {
            Error::new(
                Status::InvalidArg,
                format!("no calendar with id {}", asked.calendar),
            )
            .with_field("calendar")
        })?;
        let clock = UtcOffset::try_from_seconds(asked.utc_offset_seconds)
            .map_err(|e| Error::from(e).with_field("utc_offset_seconds"))?;
        let from = CalendarDate::defined(
            asked_calendar,
            asked.from_year,
            asked.from_month,
            asked.from_day,
        );
        let to = CalendarDate::defined(asked_calendar, asked.to_year, asked.to_month, asked.to_day);
        // Each end read on its own first, so a refusal says which: a
        // date names its `month`, and a range has two.
        for (date, end) in [(&from, "from"), (&to, "to")] {
            ctx.sdk().calendar().fixed_of(date).map_err(|error| {
                let field = error
                    .field()
                    .map_or_else(|| format!("{end}_date"), |inner| format!("{end}_{inner}"));
                error.with_field(field)
            })?;
        }
        // **The façade computes it**, as `ts_chart_found` has it found:
        // this entry point was the almanac's second composition, and the
        // calendar it resolved by hand is the one `AlmanacArea::of`
        // takes from the range's own `from.calendar` — which is
        // `asked_calendar`, so the two agreed by construction and by
        // nothing enforcing it.
        // SAFETY: the caller promises null or a NUL-terminated string.
        let muhurta = unsafe { crate::family::muhurta::request_of(asked.muhurta_json) }?;
        // SAFETY: as above.
        let festivals = unsafe { optional_text(asked.festivals_json, "festivals_json") }?
            .map(teistro::FestivalRequest::from_json)
            .transpose()?;
        let mut beside = crate::family::muhurta::asking(teistro::AlmanacRequest::new(), muhurta);
        if let Some(festivals) = festivals {
            beside = beside.with_festivals(festivals);
        }
        beside = with_sky(
            with_sections(beside, asked.sections),
            asked.sections,
            asked.sky_step_minutes,
        )?;
        // The façade founds the days once for everything asked beside them.
        // SAFETY: as above.
        let zone = unsafe { optional_text(asked.zone_json, "zone_json") }?
            .map(|json| teistro_core::strict::read(json, "zone_json"))
            .transpose()?;
        let answered = match zone {
            Some(zone) => ctx
                .sdk()
                .almanac()
                .in_zone(&from, &to, &place, &zone, &beside)?,
            None => ctx
                .sdk()
                .almanac()
                .asked(&from, &to, &place, clock, &beside)?,
        };
        // Each section written and sealed by the façade's one writer,
        // which the agent server's `almanac.days` answers with too.
        let sections = answered.sections()?;
        let json = |section: &Option<teistro::Envelope<serde_json::Value>>| {
            section
                .as_ref()
                .map(teistro_core::envelope::canonical_json)
                .unwrap_or_default()
        };
        let encoded = encode(
            &answered.days.value,
            &place,
            asked_calendar,
            &answered.days.provenance,
            &answered.day_hashes,
            &Beside {
                muhurta: &json(&sections.muhurta),
                festivals: &json(&sections.festivals),
                years: &json(&sections.years),
                eclipses: &json(&sections.eclipses),
                nepal_sambat: &json(&sections.nepal_sambat),
                sky: &json(&sections.sky),
            },
        )?;
        // SAFETY: the entry point's contract.
        unsafe { write_plain(out_blob, "out_blob", TsBlob::from_vec(encoded)) }
    })
}

/// Compares this context's reckoning of a range with another's at one
/// place (`03-design/setup-disagreements.md`) and answers with
/// `{days, festivals}` as canonical JSON, each the `{value, provenance}`
/// of one comparison asked, sealed by this context's provenance, and null
/// when not asked.
///
/// `days` is `{otherProfile, otherSettingsHash, compared, months, days}`:
/// `months` the lunations the two name or decide apart, each `{first,
/// last, official, other, reason, marginMinutes}` with each side `{amanta,
/// kind, margin}`; `days` only the days on which some limb's member at
/// sunrise differs, each `{date, tithi, nakshatra, yoga, karana}` with a
/// limb null where both name one member, and otherwise `{official, other,
/// reason, marginMinutes}`, each side `{member, span,
/// sunrise, change}`: the member it names at its sunrise, that member's
/// span under its sky, its sunrise, and `change`, `{at,
/// minutesFromSunrise}`, the instant the two members meet under that sky,
/// null when the two members are not neighbours. `festivals` is
/// `{otherProfile, otherSettingsHash, compared, observances, ekadashis}`:
/// each occurrence whose day or month differs, or which only one side
/// gives, as `{rule, month, adhika, official, other, reason,
/// marginMinutes}` (an Ekadashi with its `tithi` too), each side the
/// observance or fast that side's festival answer gives, or null. Every
/// row's `reason` is one of `MONTH_DECISION`, `LIMB_AT_SUNRISE`,
/// `SUNRISE`, `MODEL` or `RULE`, and its `marginMinutes` the minutes the
/// difference turned on.
///
/// `request_json` is `{"calendar", "first", "last", "latitudeDeg",
/// "longitudeDeg", "altitudeM", "utcOffsetSeconds" or "zone", "days",
/// "festivals"}`: the days as `{"year", "month", "day"}`, `days` true
/// when left out, `festivals` a festival request, and everything but
/// `first`, the place and the offset optional. A key it does not read, a
/// place or offset out of range, a festival request its reader refuses or
/// a request comparing nothing is `INVALID_ARG`, named under
/// `disagreements`; a null `other` is `INVALID_ARG` naming `other`. A
/// range of more than a year and a day is `OUT_OF_RANGE`, and either
/// context without an ephemeris `CAPABILITY`. A failure of either
/// context's reckoning is recorded on this one.
///
/// ```
/// # #[cfg(feature = "builtin-ephemeris")] {
/// # use teistro_ffi::context::{OptionTexts, TsContext};
/// #
/// # let official = TsContext::build_chain(&OptionTexts { profile: Some("nepali-committee"), ..OptionTexts::default() }, vec![teistro::Ephemeris::SuryaSiddhanta, teistro::Ephemeris::Builtin])?;
/// # let modern = TsContext::build(&OptionTexts { profile: Some("nepali-drik"), ..OptionTexts::default() }, teistro::Ephemeris::Builtin)?;
/// # fn owned(mut out: teistro_ffi::string::TsString) -> String {
/// #     // SAFETY: the library wrote `len` bytes of UTF-8 at `data`.
/// #     let text = String::from_utf8_lossy(unsafe { core::slice::from_raw_parts(out.data, out.len) }).into_owned();
/// #     // SAFETY: a descriptor the library wrote, freed once.
/// #     unsafe { teistro_ffi::string::ts_string_free(&raw mut out) };
/// #     text
/// # }
/// use teistro_core::Status;
/// use teistro_ffi::panchanga::ts_almanac_disagreements;
/// use teistro_ffi::string::TsString;
///
/// // November 2025 at Kathmandu, by the text and by the modern sky.
/// let month = c"{\"first\": {\"year\": 2025, \"month\": 11, \"day\": 1}, \"last\": {\"year\": 2025, \"month\": 11, \"day\": 30}, \"latitudeDeg\": 27.7172, \"longitudeDeg\": 85.324, \"altitudeM\": 1400, \"utcOffsetSeconds\": 20700, \"festivals\": {\"rules\": \"NEPAL\"}}";
/// let mut out = TsString::empty();
/// // SAFETY: two live contexts, a NUL-terminated request and a writable slot.
/// let status = unsafe { ts_almanac_disagreements(&raw const official, &raw const modern, month.as_ptr(), &raw mut out) };
/// assert_eq!(status, Status::Ok);
/// let answer: serde_json::Value = serde_json::from_str(&owned(out))?;
/// // The tithi differs on several of the month's days.
/// let days = answer["days"]["value"]["days"].as_array().ok_or("days")?;
/// assert!(!days.is_empty());
/// // Each says why: the two skies differ, so never by rule alone.
/// let tithis = days.iter().filter_map(|day| day["tithi"]["reason"].as_str());
/// assert!(tithis.into_iter().all(|reason| ["LIMB_AT_SUNRISE", "SUNRISE", "MODEL"].contains(&reason)));
/// # }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Safety
///
/// `context` and `other` must be live handles; `request_json`
/// NUL-terminated; `out_json` valid for a write.
#[cfg_attr(not(test), unsafe(no_mangle))]
pub unsafe extern "C" fn ts_almanac_disagreements(
    context: *const TsContext,
    other: *const TsContext,
    request_json: *const c_char,
    out_json: *mut TsString,
) -> Status {
    with_context(context, |ctx| {
        // SAFETY: the caller promises null or a live handle.
        let other = unsafe { crate::support::context(other) }.ok_or_else(|| {
            Error::new(Status::InvalidArg, "the context to compare with is null")
                .with_field("other")
        })?;
        // SAFETY: the entry point's contract.
        let asked = teistro::DisagreementRequest::from_json(unsafe {
            crate::support::text(request_json, "request_json")
        }?)?;
        let answer = ctx
            .sdk()
            .almanac()
            .disagreements_request(other.sdk(), &asked)?;
        let json = TsString::from_string(teistro_core::envelope::canonical_json(&answer));
        // SAFETY: the entry point's contract.
        unsafe { write_plain(out_json, "out_json", json) }
    })
}

/// Says why each published day of a festival answer differs from the
/// rule's (`03-design/published-overrides.md` §4) and answers with
/// `{value, provenance}` as canonical JSON, sealed by this context's
/// provenance, every catalogue member a full key.
///
/// `value` is `{reasons}`: one per occurrence a `SET` moved, each `{rule,
/// set, day, computed, reason, tried}`, `day` the published day and
/// `computed` the rule's here. `tried` lists each change in the order
/// tried, `{change, day, reproduces}`, `day` the rule's day under the
/// change (absent when it gives none within seven days), and `reason` is
/// the first change that reproduces the published day, or `{"by":
/// "PUBLISHER"}`, the publisher's own choice, when none does. A change is
/// `{"by": "PLACE", "name"}`, `{"by": "SKY", "profile", "settingsHash"}`
/// (`other`'s) or `{"by": "RULE", "pack"}` (each shipped pack whose rule
/// of the key differs).
///
/// `request_json` is `{"calendar", "first", "last", "latitudeDeg",
/// "longitudeDeg", "altitudeM", "utcOffsetSeconds" or "zone", "festivals",
/// "places"}`: the days as `{"year", "month", "day"}`, `festivals` a
/// festival request with its `published` sets, and `places` the places
/// the publisher may have reckoned at, each `{"name", "latitudeDeg",
/// "longitudeDeg", "altitudeM", "utcOffsetSeconds"}`. `other` is the
/// publisher's sky, another context; `context` itself, or null, tries
/// none. A key it does
/// not read, a place or offset out of range or a festival request its
/// reader refuses is `INVALID_ARG`, named under `publishedReasons`.
///
/// ```
/// # #[cfg(feature = "builtin-ephemeris")] {
/// # use teistro_ffi::context::{OptionTexts, TsContext};
/// #
/// # let modern = TsContext::build(&OptionTexts { profile: Some("nepali-drik"), ..OptionTexts::default() }, teistro::Ephemeris::Builtin)?;
/// # fn owned(mut out: teistro_ffi::string::TsString) -> String {
/// #     // SAFETY: the library wrote `len` bytes of UTF-8 at `data`.
/// #     let text = String::from_utf8_lossy(unsafe { core::slice::from_raw_parts(out.data, out.len) }).into_owned();
/// #     // SAFETY: a descriptor the library wrote, freed once.
/// #     unsafe { teistro_ffi::string::ts_string_free(&raw mut out) };
/// #     text
/// # }
/// use teistro_core::Status;
/// use teistro_ffi::panchanga::ts_almanac_published_reasons;
/// use teistro_ffi::string::TsString;
///
/// // October 2026 at Kathmandu with no set: nothing moved, nothing to say.
/// let month = c"{\"first\": {\"year\": 2026, \"month\": 10, \"day\": 1}, \"last\": {\"year\": 2026, \"month\": 10, \"day\": 31}, \"latitudeDeg\": 27.7172, \"longitudeDeg\": 85.324, \"altitudeM\": 1400, \"utcOffsetSeconds\": 20700, \"festivals\": {\"rules\": \"NEPAL\"}}";
/// let mut out = TsString::empty();
/// // SAFETY: a live context, no other, a NUL-terminated request and a writable slot.
/// let status = unsafe { ts_almanac_published_reasons(&raw const modern, core::ptr::null(), month.as_ptr(), &raw mut out) };
/// assert_eq!(status, Status::Ok);
/// let answer: serde_json::Value = serde_json::from_str(&owned(out))?;
/// assert_eq!(answer["value"]["reasons"], serde_json::json!([]));
/// # }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Safety
///
/// `context` must be a live handle; `other` null or a live handle, which
/// may be `context`; `request_json` NUL-terminated; `out_json` valid for
/// a write.
#[cfg_attr(not(test), unsafe(no_mangle))]
pub unsafe extern "C" fn ts_almanac_published_reasons(
    context: *const TsContext,
    other: *const TsContext,
    request_json: *const c_char,
    out_json: *mut TsString,
) -> Status {
    with_context(context, |ctx| {
        // This context itself names no other sky.
        let other = if core::ptr::eq(other, context) {
            None
        } else {
            // SAFETY: the caller promises null or a live handle.
            unsafe { crate::support::context(other) }
        };
        // SAFETY: the entry point's contract.
        let asked = teistro::PublishedReasonsRequest::from_json(unsafe {
            crate::support::text(request_json, "request_json")
        }?)?;
        let skies: Vec<&teistro::Context> = other.map(TsContext::sdk).into_iter().collect();
        let answer = ctx
            .sdk()
            .almanac()
            .published_reasons_request(&skies, &asked)?;
        let json = TsString::from_string(teistro_core::envelope::canonical_json(&answer));
        // SAFETY: the entry point's contract.
        unsafe { write_plain(out_json, "out_json", json) }
    })
}

/// The time a sankalpa recites at an instant and a place
/// (`03-design/sankalpa.md`), answered with `{value, provenance}` as
/// canonical JSON, every catalogue member a full key.
///
/// `value` is `{at, day, year, ayana, ayanaReckoning, ritu,
/// rituReckoning, month, paksha, tithi, nakshatra, yoga, karana, sun,
/// moon, jupiter}`: `day` the civil day whose sunrise the instant follows,
/// so a rite before dawn is the day before's; `year`, `ayana`, `ritu`
/// and `month` as that day's sunrise has them, the lunar year with its
/// samvatsara, Vikrama and Shaka numbers and the month under both
/// conventions; the limbs and the Sun's, Moon's and Jupiter's sidereal
/// signs as they stand at the instant.
///
/// `request_json` is `{"at", "latitudeDeg", "longitudeDeg", "altitudeM",
/// "utcOffsetSeconds" or "zone", "ayana"}`: `at` a UTC Julian day, `altitudeM` 0
/// and `ayana` `SIDEREAL` (turning at Makara and Karka sankranti) when
/// left out, or `TROPICAL` (at the solstices). A key it does not read or
/// an instant, place or offset out of range is `INVALID_ARG`, named under
/// `sankalpa`; a context without an ephemeris is `CAPABILITY`, and an
/// instant in no day's window (a polar day the policy leaves undefined)
/// `OUT_OF_RANGE`.
///
/// ```
/// # #[cfg(feature = "builtin-ephemeris")] {
/// # use teistro_ffi::context::{OptionTexts, TsContext};
/// #
/// # let ctx = TsContext::build(&OptionTexts { profile: Some("nepali-drik"), ..OptionTexts::default() }, teistro::Ephemeris::Builtin)?;
/// # fn owned(mut out: teistro_ffi::string::TsString) -> String {
/// #     // SAFETY: the library wrote `len` bytes of UTF-8 at `data`.
/// #     let text = String::from_utf8_lossy(unsafe { core::slice::from_raw_parts(out.data, out.len) }).into_owned();
/// #     // SAFETY: a descriptor the library wrote, freed once.
/// #     unsafe { teistro_ffi::string::ts_string_free(&raw mut out) };
/// #     text
/// # }
/// use teistro_core::Status;
/// use teistro_ffi::string::TsString;
/// use teistro_ffi::panchanga::ts_almanac_sankalpa;
///
/// let request = c"{\"at\": 2461055.59375, \"latitudeDeg\": 27.7172, \"longitudeDeg\": 85.324, \"altitudeM\": 1400, \"utcOffsetSeconds\": 20700, \"ayana\": \"TROPICAL\"}";
/// let mut out = TsString::empty();
/// // SAFETY: a live context, a NUL-terminated request and a writable slot.
/// let status = unsafe { ts_almanac_sankalpa(&raw const ctx, request.as_ptr(), &raw mut out) };
/// assert_eq!(status, Status::Ok);
/// let answer: serde_json::Value = serde_json::from_str(&owned(out))?;
/// // The Sun's sign at the instant, the ayana by the tropical reckoning.
/// assert_eq!(answer["value"]["sun"], "rashi.CAPRICORN");
/// assert_eq!(answer["value"]["ayanaReckoning"], "TROPICAL");
/// # }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Safety
///
/// `context` must be a live handle; `request_json` NUL-terminated;
/// `out_json` valid for a write.
#[cfg_attr(not(test), unsafe(no_mangle))]
pub unsafe extern "C" fn ts_almanac_sankalpa(
    context: *const TsContext,
    request_json: *const c_char,
    out_json: *mut TsString,
) -> Status {
    with_context(context, |ctx| {
        // SAFETY: the entry point's contract.
        let asked = teistro::SankalpaRequest::from_json(unsafe {
            crate::support::text(request_json, "request_json")
        }?)?;
        let answer = ctx.sdk().almanac().sankalpa_request(&asked)?;
        let json = TsString::from_string(teistro_core::envelope::canonical_json(&answer));
        // SAFETY: the entry point's contract.
        unsafe { write_plain(out_json, "out_json", json) }
    })
}

/// A sankalpa said in words by a tradition's template
/// (`03-design/sankalpa.md` §5, SR-29), answered with `{value,
/// provenance}` as canonical JSON: `value` is `{tradition, locale, params,
/// text}`, `params` the slots the template was given (each as
/// `ts_intl_render` takes it, to say it again in another locale) and
/// `text` the words; the provenance is the time's.
///
/// `request_json` is `ts_almanac_sankalpa`'s request with `"slots"`
/// (`{performer, gotra, purpose, river?, kshetra?, pitris?}`, `pitris`
/// `{father, grandfather, greatGrandfather}`), and optionally
/// `"tradition"` (a template's message key, `sdk.sankalpa.himavatkhande`
/// when left out) and `"locale"` (the context's when left out). A key it
/// does not read, an instant, place or offset out of range, or a slot left
/// blank is `INVALID_ARG`, named under `sankalpaWords`; a locale not
/// loaded or a tradition no loaded pack carries is `UNSUPPORTED` on
/// `sankalpaWords.locale` or `sankalpaWords.tradition`; otherwise as
/// `ts_almanac_sankalpa`.
///
/// ```
/// # #[cfg(feature = "builtin-ephemeris")] {
/// # use teistro_ffi::context::{OptionTexts, TsContext};
/// #
/// # let ctx = TsContext::build(&OptionTexts { profile: Some("nepali-drik"), ..OptionTexts::default() }, teistro::Ephemeris::Builtin)?;
/// # fn owned(mut out: teistro_ffi::string::TsString) -> String {
/// #     // SAFETY: the library wrote `len` bytes of UTF-8 at `data`.
/// #     let text = String::from_utf8_lossy(unsafe { core::slice::from_raw_parts(out.data, out.len) }).into_owned();
/// #     // SAFETY: a descriptor the library wrote, freed once.
/// #     unsafe { teistro_ffi::string::ts_string_free(&raw mut out) };
/// #     text
/// # }
/// use teistro_core::Status;
/// use teistro_ffi::panchanga::ts_almanac_sankalpa_words;
/// use teistro_ffi::string::TsString;
///
/// let request = c"{\"at\": 2461055.59375, \"latitudeDeg\": 27.7172, \"longitudeDeg\": 85.324, \"utcOffsetSeconds\": 20700, \"locale\": \"en-Latn\", \"slots\": {\"performer\": \"Harinatha\", \"gotra\": \"Kaundinya\", \"purpose\": \"puja\"}}";
/// let mut out = TsString::empty();
/// // SAFETY: a live context, a NUL-terminated request and a writable slot.
/// let status = unsafe { ts_almanac_sankalpa_words(&raw const ctx, request.as_ptr(), &raw mut out) };
/// assert_eq!(status, Status::Ok);
/// let answer: serde_json::Value = serde_json::from_str(&owned(out))?;
/// assert_eq!(answer["value"]["tradition"], "sdk.sankalpa.himavatkhande");
/// assert!(answer["value"]["text"].as_str().is_some_and(|text| text.starts_with("hariḥ oṃ tatsat")));
/// # }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Safety
///
/// `context` must be a live handle; `request_json` NUL-terminated;
/// `out_json` valid for a write.
#[cfg_attr(not(test), unsafe(no_mangle))]
pub unsafe extern "C" fn ts_almanac_sankalpa_words(
    context: *const TsContext,
    request_json: *const c_char,
    out_json: *mut TsString,
) -> Status {
    with_context(context, |ctx| {
        // SAFETY: the entry point's contract.
        let asked = teistro::SankalpaWordsRequest::from_json(unsafe {
            crate::support::text(request_json, "request_json")
        }?)?;
        let answer = ctx.sdk().almanac().sankalpa_words_request(&asked)?;
        let json = TsString::from_string(teistro_core::envelope::canonical_json(&answer));
        // SAFETY: the entry point's contract.
        unsafe { write_plain(out_json, "out_json", json) }
    })
}

/// The period of impurity after a birth or a death at a place
/// (`03-design/ashauch.md`), answered with `{value, provenance}` as
/// canonical JSON.
///
/// `value` is `{key, kind, relation, sex, start, dayOne, dayOneBy, end,
/// lastDay, length, days, clause, overlap, ritesFrom, table}`: `start`
/// the instant counted from (the event, the cremation, or the hearing),
/// `dayOne` the civil day counted as the first and `dayOneBy` why
/// (daylight, or the night rule that gave it), `end` the instant it ends
/// (a sunrise, a nightfall, or `start` for a bath), `lastDay` the last
/// day it touches, `clause` the table's row or the rule (`REMAINDER`,
/// `LATE`, `ROW_HEARD_LATE`, `BIRTH_PERIOD_RUNS` and the rest) with its
/// text, `overlap` what a period already running did, and `ritesFrom`
/// when the mother of a birth may take part in rites again.
///
/// `request_json` is `{"latitudeDeg", "longitudeDeg", "altitudeM",
/// "utcOffsetSeconds" or "zone", "table", "tradition", "request"}`: `table` the
/// *Dharmasindhu*'s when left out, every row data, or `tradition` a
/// shipped table by name (`DHARMASINDHU`, `MITAKSHARA`), never both;
/// `request` `{key,
/// event, relation, heardAt, abroad, at, fullDays, during}`, its
/// instants UTC Julian days and `fullDays` ten when left out. A key it
/// does not read, or a table or request that cannot be counted, is
/// `INVALID_ARG` named under `ashauch`, as is a fact of the deceased a
/// band needs and the request leaves out; a relation the table names no
/// row for is `UNSUPPORTED`; a context without an ephemeris is
/// `CAPABILITY`, and a polar day `OUT_OF_RANGE`.
///
/// ```
/// # #[cfg(feature = "builtin-ephemeris")] {
/// # use teistro_ffi::context::{OptionTexts, TsContext};
/// #
/// # let ctx = TsContext::build(&OptionTexts { profile: Some("nepali-drik"), ..OptionTexts::default() }, teistro::Ephemeris::Builtin)?;
/// # fn owned(mut out: teistro_ffi::string::TsString) -> String {
/// #     // SAFETY: the library wrote `len` bytes of UTF-8 at `data`.
/// #     let text = String::from_utf8_lossy(unsafe { core::slice::from_raw_parts(out.data, out.len) }).into_owned();
/// #     // SAFETY: a descriptor the library wrote, freed once.
/// #     unsafe { teistro_ffi::string::ts_string_free(&raw mut out) };
/// #     text
/// # }
/// use teistro_core::Status;
/// use teistro_ffi::string::TsString;
/// use teistro_ffi::panchanga::ts_almanac_ashauch;
///
/// let request = c"{\"latitudeDeg\": 27.7172, \"longitudeDeg\": 85.324, \"altitudeM\": 1337, \"utcOffsetSeconds\": 20700, \"request\": {\"key\": \"grandfather\", \"relation\": \"SAPINDA\", \"event\": {\"event\": \"DEATH\", \"at\": 2461051.677083}}}";
/// let mut out = TsString::empty();
/// // SAFETY: a live context, a NUL-terminated request and a writable slot.
/// let status = unsafe { ts_almanac_ashauch(&raw const ctx, request.as_ptr(), &raw mut out) };
/// assert_eq!(status, Status::Ok);
/// let answer: serde_json::Value = serde_json::from_str(&owned(out))?;
/// // Ten days for a sapinda, by the clause the relation reads.
/// assert_eq!(answer["value"]["days"], 10);
/// assert_eq!(answer["value"]["clause"]["clause"], "RELATION");
/// # }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Safety
///
/// `context` must be a live handle; `request_json` NUL-terminated;
/// `out_json` valid for a write.
#[cfg_attr(not(test), unsafe(no_mangle))]
pub unsafe extern "C" fn ts_almanac_ashauch(
    context: *const TsContext,
    request_json: *const c_char,
    out_json: *mut TsString,
) -> Status {
    with_context(context, |ctx| {
        // SAFETY: the entry point's contract.
        let asked = teistro::AshauchQuery::from_json(unsafe {
            crate::support::text(request_json, "request_json")
        }?)?;
        let answer = ctx.sdk().almanac().ashauch_query(&asked)?;
        let json = TsString::from_string(teistro_core::envelope::canonical_json(&answer));
        // SAFETY: the entry point's contract.
        unsafe { write_plain(out_json, "out_json", json) }
    })
}

/// Several births and deaths and several observers at a place
/// (`03-design/ashauch.md` §11), answered with `{value, provenance}` as
/// canonical JSON.
///
/// `value` is `{observers}`, each `{key, periods, pureAt}`: `periods` an
/// ashauch answer for each tie, in the order the news reached that
/// observer, each overlap resolved against those before it, and `pureAt`
/// the instant the last ends.
///
/// `request_json` is `{"latitudeDeg", "longitudeDeg", "altitudeM",
/// "utcOffsetSeconds" or "zone", "table", "tradition", "household"}`: `household`
/// `{events, observers}`, an event `{key, event}` and an observer `{key,
/// ties}`, a tie `{event, relation, heardAt, abroad, nearness, fullDays,
/// fireGiver}`. A household that does not hold together, or a key it
/// does not read, is `INVALID_ARG` named under `household`; a relation
/// the table names no row for is `UNSUPPORTED`; a context without an
/// ephemeris is `CAPABILITY`.
///
/// ```
/// # #[cfg(feature = "builtin-ephemeris")] {
/// # use teistro_ffi::context::{OptionTexts, TsContext};
/// #
/// # let ctx = TsContext::build(&OptionTexts { profile: Some("nepali-drik"), ..OptionTexts::default() }, teistro::Ephemeris::Builtin)?;
/// # fn owned(mut out: teistro_ffi::string::TsString) -> String {
/// #     // SAFETY: the library wrote `len` bytes of UTF-8 at `data`.
/// #     let text = String::from_utf8_lossy(unsafe { core::slice::from_raw_parts(out.data, out.len) }).into_owned();
/// #     // SAFETY: a descriptor the library wrote, freed once.
/// #     unsafe { teistro_ffi::string::ts_string_free(&raw mut out) };
/// #     text
/// # }
/// use teistro_core::Status;
/// use teistro_ffi::string::TsString;
/// use teistro_ffi::panchanga::ts_almanac_household;
///
/// let request = c"{\"latitudeDeg\": 27.7172, \"longitudeDeg\": 85.324, \"altitudeM\": 1337, \"utcOffsetSeconds\": 20700, \"household\": {\"events\": [{\"key\": \"grandfather\", \"event\": {\"event\": \"DEATH\", \"at\": 2461051.677083}}], \"observers\": [{\"key\": \"son\", \"ties\": [{\"event\": \"grandfather\", \"relation\": \"CHILD\"}]}]}}";
/// let mut out = TsString::empty();
/// // SAFETY: a live context, a NUL-terminated request and a writable slot.
/// let status = unsafe { ts_almanac_household(&raw const ctx, request.as_ptr(), &raw mut out) };
/// assert_eq!(status, Status::Ok);
/// let answer: serde_json::Value = serde_json::from_str(&owned(out))?;
/// assert_eq!(answer["value"]["observers"][0]["periods"][0]["days"], 10);
/// # }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Safety
///
/// `context` must be a live handle; `request_json` NUL-terminated;
/// `out_json` valid for a write.
#[cfg_attr(not(test), unsafe(no_mangle))]
pub unsafe extern "C" fn ts_almanac_household(
    context: *const TsContext,
    request_json: *const c_char,
    out_json: *mut TsString,
) -> Status {
    with_context(context, |ctx| {
        // SAFETY: the entry point's contract.
        let asked = teistro::HouseholdQuery::from_json(unsafe {
            crate::support::text(request_json, "request_json")
        }?)?;
        let answer = ctx.sdk().almanac().household_query(&asked)?;
        let json = TsString::from_string(teistro_core::envelope::canonical_json(&answer));
        // SAFETY: the entry point's contract.
        unsafe { write_plain(out_json, "out_json", json) }
    })
}

/// The ashauch relation and sapinda degree a path in a family gives
/// (`03-design/ashauch.md` §10), answered as canonical JSON.
///
/// The answer is `{relation, keeps, degree, withinGirlsReach, clause,
/// table}`: `relation` what `ts_almanac_ashauch` asks with, absent when
/// no period is kept; `keeps` `PERIOD`, `BATH` or `NOTHING`; `degree`,
/// for one line, `{observer, person, reach}` counted from the kūṭastha,
/// who is 1.
///
/// `request_json` is `{"table", "kin"}`: `table` the *Dharmasindhu*'s
/// when left out, every row data; `kin` `{path, observer, personMarried,
/// livingForebears}`, `path` the steps `FATHER`, `MOTHER`, `SON`,
/// `DAUGHTER`, `HUSBAND`, `WIFE` from the observer to the person. A path
/// that steps back, or a fact a row turns on and the request leaves out,
/// is `INVALID_ARG` named under `kin`.
///
/// ```
/// # #[cfg(feature = "builtin-ephemeris")] {
/// # use teistro_ffi::context::{OptionTexts, TsContext};
/// #
/// # let ctx = TsContext::build(&OptionTexts { profile: Some("nepali-drik"), ..OptionTexts::default() }, teistro::Ephemeris::Builtin)?;
/// # fn owned(mut out: teistro_ffi::string::TsString) -> String {
/// #     // SAFETY: the library wrote `len` bytes of UTF-8 at `data`.
/// #     let text = String::from_utf8_lossy(unsafe { core::slice::from_raw_parts(out.data, out.len) }).into_owned();
/// #     // SAFETY: a descriptor the library wrote, freed once.
/// #     unsafe { teistro_ffi::string::ts_string_free(&raw mut out) };
/// #     text
/// # }
/// use teistro_core::Status;
/// use teistro_ffi::string::TsString;
/// use teistro_ffi::panchanga::ts_almanac_ashauch_kin;
///
/// let request = c"{\"kin\": {\"path\": [\"FATHER\", \"SON\"], \"observer\": {\"sex\": \"MALE\"}}}";
/// let mut out = TsString::empty();
/// // SAFETY: a live context, a NUL-terminated request and a writable slot.
/// let status = unsafe { ts_almanac_ashauch_kin(&raw const ctx, request.as_ptr(), &raw mut out) };
/// assert_eq!(status, Status::Ok);
/// let answer: serde_json::Value = serde_json::from_str(&owned(out))?;
/// assert_eq!(answer["relation"], "SAPINDA");
/// # }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Safety
///
/// `context` must be a live handle; `request_json` NUL-terminated;
/// `out_json` valid for a write.
#[cfg_attr(not(test), unsafe(no_mangle))]
pub unsafe extern "C" fn ts_almanac_ashauch_kin(
    context: *const TsContext,
    request_json: *const c_char,
    out_json: *mut TsString,
) -> Status {
    with_context(context, |ctx| {
        let _ = ctx;
        // SAFETY: the entry point's contract.
        let asked = teistro::KinQuery::from_json(unsafe {
            crate::support::text(request_json, "request_json")
        }?)?;
        let json = TsString::from_string(teistro_core::envelope::canonical_json(&asked.answer()?));
        // SAFETY: the entry point's contract.
        unsafe { write_plain(out_json, "out_json", json) }
    })
}

/// Whether a rite may go on during a period of impurity
/// (`03-design/ashauch.md` §12), answered as canonical JSON.
///
/// The answer is `{rite, verdict, beginning, row, clause, table}`:
/// `verdict` `GOES_ON`, `IN_PART` or `BARRED`, `beginning` what opens
/// this rite when the texts name it.
///
/// `request_json` is `{"table", "rite"}`: `table` the *Dharmasindhu*'s
/// when left out, every row data; `rite` `{rite, begun, noOtherWay,
/// calamity, kind}`. A key it does not read is `INVALID_ARG` named under
/// `rite`; a rite the table names no row for is `UNSUPPORTED`.
///
/// ```
/// # #[cfg(feature = "builtin-ephemeris")] {
/// # use teistro_ffi::context::{OptionTexts, TsContext};
/// #
/// # let ctx = TsContext::build(&OptionTexts { profile: Some("nepali-drik"), ..OptionTexts::default() }, teistro::Ephemeris::Builtin)?;
/// # fn owned(mut out: teistro_ffi::string::TsString) -> String {
/// #     // SAFETY: the library wrote `len` bytes of UTF-8 at `data`.
/// #     let text = String::from_utf8_lossy(unsafe { core::slice::from_raw_parts(out.data, out.len) }).into_owned();
/// #     // SAFETY: a descriptor the library wrote, freed once.
/// #     unsafe { teistro_ffi::string::ts_string_free(&raw mut out) };
/// #     text
/// # }
/// use teistro_core::Status;
/// use teistro_ffi::string::TsString;
/// use teistro_ffi::panchanga::ts_almanac_ashauch_rite;
///
/// let request = c"{\"rite\": {\"rite\": \"MARRIAGE\", \"begun\": true, \"noOtherWay\": true}}";
/// let mut out = TsString::empty();
/// // SAFETY: a live context, a NUL-terminated request and a writable slot.
/// let status = unsafe { ts_almanac_ashauch_rite(&raw const ctx, request.as_ptr(), &raw mut out) };
/// assert_eq!(status, Status::Ok);
/// let answer: serde_json::Value = serde_json::from_str(&owned(out))?;
/// assert_eq!(answer["verdict"], "GOES_ON");
/// # }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Safety
///
/// `context` must be a live handle; `request_json` NUL-terminated;
/// `out_json` valid for a write.
#[cfg_attr(not(test), unsafe(no_mangle))]
pub unsafe extern "C" fn ts_almanac_ashauch_rite(
    context: *const TsContext,
    request_json: *const c_char,
    out_json: *mut TsString,
) -> Status {
    with_context(context, |ctx| {
        let _ = ctx;
        // SAFETY: the entry point's contract.
        let asked = teistro::RiteQuery::from_json(unsafe {
            crate::support::text(request_json, "request_json")
        }?)?;
        let json = TsString::from_string(teistro_core::envelope::canonical_json(&asked.answer()?));
        // SAFETY: the entry point's contract.
        unsafe { write_plain(out_json, "out_json", json) }
    })
}

/// The death-time check at a place (`03-design/death-time.md`), answered
/// with `{value, provenance}` as canonical JSON.
///
/// `value` is `{death, cremation, rites, table}`: `death` and `cremation`
/// each `{at, nakshatra, tithi, vara, moon, panchaka, feet, pushkara}`,
/// `rites` each `{rite, clause}`. With no cremation given, the cremation
/// is taken to fall as the death did.
///
/// `request_json` is `{"latitudeDeg", "longitudeDeg", "altitudeM",
/// "utcOffsetSeconds" or "zone", "at", "crematedAt", "table"}`, the instants UTC
/// Julian days and `table` the *Dharmasindhu*'s lists when left out. A
/// cremation before the death, or a key it does not read, is
/// `INVALID_ARG` named under `deathTime`; a context without an ephemeris
/// is `CAPABILITY`.
///
/// ```
/// # #[cfg(feature = "builtin-ephemeris")] {
/// # use teistro_ffi::context::{OptionTexts, TsContext};
/// #
/// # let ctx = TsContext::build(&OptionTexts { profile: Some("nepali-drik"), ..OptionTexts::default() }, teistro::Ephemeris::Builtin)?;
/// # fn owned(mut out: teistro_ffi::string::TsString) -> String {
/// #     // SAFETY: the library wrote `len` bytes of UTF-8 at `data`.
/// #     let text = String::from_utf8_lossy(unsafe { core::slice::from_raw_parts(out.data, out.len) }).into_owned();
/// #     // SAFETY: a descriptor the library wrote, freed once.
/// #     unsafe { teistro_ffi::string::ts_string_free(&raw mut out) };
/// #     text
/// # }
/// use teistro_core::Status;
/// use teistro_ffi::string::TsString;
/// use teistro_ffi::panchanga::ts_almanac_death_time;
///
/// let request = c"{\"latitudeDeg\": 27.7172, \"longitudeDeg\": 85.324, \"altitudeM\": 1337, \"utcOffsetSeconds\": 20700, \"at\": 2461051.677083}";
/// let mut out = TsString::empty();
/// // SAFETY: a live context, a NUL-terminated request and a writable slot.
/// let status = unsafe { ts_almanac_death_time(&raw const ctx, request.as_ptr(), &raw mut out) };
/// assert_eq!(status, Status::Ok);
/// let answer: serde_json::Value = serde_json::from_str(&owned(out))?;
/// assert_eq!(answer["value"]["table"], "DHARMASINDHU");
/// # }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Safety
///
/// `context` must be a live handle; `request_json` NUL-terminated;
/// `out_json` valid for a write.
#[cfg_attr(not(test), unsafe(no_mangle))]
pub unsafe extern "C" fn ts_almanac_death_time(
    context: *const TsContext,
    request_json: *const c_char,
    out_json: *mut TsString,
) -> Status {
    with_context(context, |ctx| {
        // SAFETY: the entry point's contract.
        let asked = teistro::DeathTimeQuery::from_json(unsafe {
            crate::support::text(request_json, "request_json")
        }?)?;
        let answer = ctx.sdk().almanac().death_time_query(&asked)?;
        let json = TsString::from_string(teistro_core::envelope::canonical_json(&answer));
        // SAFETY: the entry point's contract.
        unsafe { write_plain(out_json, "out_json", json) }
    })
}

/// A death's first year at a place (`03-design/shraddha.md` §3.3),
/// answered with `{value, provenance}` as canonical JSON.
///
/// `value` is `{key, origin, dayOne, dayOneBy, eleventhDay, sapindana,
/// rites}`: `origin` the death's lunar date, `dayOne` the ashauch's first
/// day and `dayOneBy` why, and `rites` each of the *Dharmasindhu*'s
/// sixteen, the first abdika and the sapindana as `{rite, place, month,
/// year, adhika, day, form, drawnTo, bars, observance, clause}`, in the
/// order of their days: `place` its place among the sixteen, `month` the
/// month a monthly closes, `year` which yearly shraddha, `form`
/// `EKODDISHTA` or `PARVANA`, `drawnTo` the sapindana's day when it is
/// first done there, and `bars` what the text bars an *ūna* rite's day
/// for.
///
/// `request_json` is `{"latitudeDeg", "longitudeDeg", "altitudeM",
/// "utcOffsetSeconds" or "zone", "request"}`: `request` `{key, at, night,
/// firstAbdika, firstYearAdhika, sapindana, una, window}`, `at` the death
/// as a UTC Julian day and every reading the *Dharmasindhu*'s when left
/// out. A key it does not read or an empty `key` is `INVALID_ARG` named
/// under `firstYear`; a context without an ephemeris is `CAPABILITY`, and
/// a polar day `OUT_OF_RANGE`.
///
/// ```
/// # #[cfg(feature = "builtin-ephemeris")] {
/// # use teistro_ffi::context::{OptionTexts, TsContext};
/// #
/// # let ctx = TsContext::build(&OptionTexts { profile: Some("nepali-drik"), ..OptionTexts::default() }, teistro::Ephemeris::Builtin)?;
/// # fn owned(mut out: teistro_ffi::string::TsString) -> String {
/// #     // SAFETY: the library wrote `len` bytes of UTF-8 at `data`.
/// #     let text = String::from_utf8_lossy(unsafe { core::slice::from_raw_parts(out.data, out.len) }).into_owned();
/// #     // SAFETY: a descriptor the library wrote, freed once.
/// #     unsafe { teistro_ffi::string::ts_string_free(&raw mut out) };
/// #     text
/// # }
/// use teistro_core::Status;
/// use teistro_ffi::string::TsString;
/// use teistro_ffi::panchanga::ts_almanac_first_year;
///
/// let request = c"{\"latitudeDeg\": 27.7172, \"longitudeDeg\": 85.324, \"altitudeM\": 1337, \"utcOffsetSeconds\": 20700, \"request\": {\"key\": \"grandfather\", \"at\": 2461333.677083}}";
/// let mut out = TsString::empty();
/// // SAFETY: a live context, a NUL-terminated request and a writable slot.
/// let status = unsafe { ts_almanac_first_year(&raw const ctx, request.as_ptr(), &raw mut out) };
/// assert_eq!(status, Status::Ok);
/// let answer: serde_json::Value = serde_json::from_str(&owned(out))?;
/// // Sixteen of the first year's rites fall at a place.
/// let rites = answer["value"]["rites"].as_array().ok_or("rites")?;
/// assert_eq!(rites.iter().filter(|rite| rite.get("place").is_some()).count(), 16);
/// # }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Safety
///
/// `context` must be a live handle; `request_json` NUL-terminated;
/// `out_json` valid for a write.
#[cfg_attr(not(test), unsafe(no_mangle))]
pub unsafe extern "C" fn ts_almanac_first_year(
    context: *const TsContext,
    request_json: *const c_char,
    out_json: *mut TsString,
) -> Status {
    with_context(context, |ctx| {
        // SAFETY: the entry point's contract.
        let asked = teistro::FirstYearQuery::from_json(unsafe {
            crate::support::text(request_json, "request_json")
        }?)?;
        let answer = ctx.sdk().almanac().first_year_query(&asked)?;
        let json = TsString::from_string(teistro_core::envelope::canonical_json(&answer));
        // SAFETY: the entry point's contract.
        unsafe { write_plain(out_json, "out_json", json) }
    })
}

/// A range's observances and Ekadashi fasts at one place as an iCalendar
/// feed (RFC 5545, `03-design/icalendar.md`): one whole-day event each,
/// ordered by day and then rule, its `SUMMARY` the festival's name in the
/// context's locale, its `DESCRIPTION` the rule's source and the answer's
/// provenance, and its `UID` stable for the rule, the day and the place.
///
/// `request_json` is `{"calendar", "first", "last", "latitudeDeg",
/// "longitudeDeg", "altitudeM", "utcOffsetSeconds" or "zone", "festivals",
/// "stampUnixSeconds", "name", "product", "refreshMinutes"}`: the days as
/// `{"year", "month", "day"}`, `festivals` a festival request,
/// `stampUnixSeconds` every event's `DTSTAMP`, and `calendar`, `last`,
/// `altitudeM`, `name`, `product` and `refreshMinutes` optional
/// (`refreshMinutes` a day when left out, none when zero). A key it does
/// not read or one it needs left out, a place or offset out of range, or a
/// festival request its reader refuses is `INVALID_ARG`, named under
/// `festivalCalendar`. A range of more than a year and a day, or a day
/// outside the years 1 to 9999, is `OUT_OF_RANGE`, and a context without
/// an ephemeris `CAPABILITY`. `out_text` is the feed, CRLF lines.
///
/// ```
/// # #[cfg(feature = "builtin-ephemeris")] {
/// # use teistro_ffi::context::{OptionTexts, TsContext};
/// #
/// # let ctx = TsContext::build(&OptionTexts { profile: Some("nepali-committee"), ..OptionTexts::default() }, teistro::Ephemeris::SuryaSiddhanta)?;
/// # fn owned(mut out: teistro_ffi::string::TsString) -> String {
/// #     // SAFETY: the library wrote `len` bytes of UTF-8 at `data`.
/// #     let text = String::from_utf8_lossy(unsafe { core::slice::from_raw_parts(out.data, out.len) }).into_owned();
/// #     // SAFETY: a descriptor the library wrote, freed once.
/// #     unsafe { teistro_ffi::string::ts_string_free(&raw mut out) };
/// #     text
/// # }
/// use teistro_core::Status;
/// use teistro_ffi::panchanga::ts_almanac_festival_calendar;
/// use teistro_ffi::string::TsString;
///
/// let season = c"{\"first\": {\"year\": 2025, \"month\": 9, \"day\": 20}, \"last\": {\"year\": 2025, \"month\": 11, \"day\": 10}, \"latitudeDeg\": 27.7172, \"longitudeDeg\": 85.324, \"altitudeM\": 1400, \"utcOffsetSeconds\": 20700, \"festivals\": {\"rules\": \"NEPAL_PANCHANGA\"}, \"stampUnixSeconds\": 1767225600}";
/// let mut out = TsString::empty();
/// // SAFETY: a live context, a NUL-terminated request and a writable slot.
/// assert_eq!(unsafe { ts_almanac_festival_calendar(&raw const ctx, season.as_ptr(), &raw mut out) }, Status::Ok);
/// // An iCalendar feed, the season's festivals whole-day events.
/// let feed = owned(out);
/// assert!(feed.starts_with("BEGIN:VCALENDAR\r\n"));
/// assert!(feed.contains("SUMMARY:Vijaya Dashami\r\n"));
/// # }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Safety
///
/// `context` must be a live handle; `request_json` NUL-terminated;
/// `out_text` valid for a write.
#[cfg_attr(not(test), unsafe(no_mangle))]
pub unsafe extern "C" fn ts_almanac_festival_calendar(
    context: *const TsContext,
    request_json: *const c_char,
    out_text: *mut TsString,
) -> Status {
    with_context(context, |ctx| {
        // SAFETY: the entry point's contract.
        let asked = teistro::FestivalCalendarRequest::from_json(unsafe {
            crate::support::text(request_json, "request_json")
        }?)?;
        let feed = ctx.sdk().almanac().festival_calendar_request(&asked)?;
        // SAFETY: the entry point's contract.
        unsafe { write_plain(out_text, "out_text", TsString::from_string(feed.value)) }
    })
}

/// What a digest's span is (`03-design/digest-format.md`), a number the
/// `digest` blob's `spans.kind` holds. The numbers are the format's.
///
/// ```
/// use teistro_ffi::panchanga::TsDigestSpan;
///
/// assert_eq!(TsDigestSpan::Tithi as u8, teistro::DigestSpan::Tithi as u8);
/// assert_eq!(TsDigestSpan::SunSign as u8, 18);
/// ```
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TsDigestSpan {
    /// The tithi.
    Tithi = 1,
    /// The nakshatra.
    Nakshatra = 2,
    /// The nitya yoga.
    Yoga = 3,
    /// The karana.
    Karana = 4,
    /// Rahu kaala.
    RahuKaala = 5,
    /// Yamaghanda.
    Yamaghanda = 6,
    /// Gulika kaala.
    GulikaKaala = 7,
    /// A choghadiya.
    Choghadiya = 8,
    /// A hora, named by its lord.
    Hora = 9,
    /// Abhijit muhurta.
    Abhijit = 10,
    /// Bhadra, named by where she dwells.
    Bhadra = 11,
    /// Brahma muhurta.
    BrahmaMuhurta = 12,
    /// A durmuhurta.
    Durmuhurta = 13,
    /// The varjyam.
    Varjyam = 14,
    /// The amrita kalam.
    AmritKalam = 15,
    /// The panchaka.
    Panchaka = 16,
    /// The sign the Moon stood in.
    MoonSign = 17,
    /// The sign the Sun stood in.
    SunSign = 18,
}

/// **The N-day digest** (`03-design/digest-format.md`): the days from
/// `first`, every limb and window, the Moon and the observances, as a
/// `digest` blob a process with no engine reads with `bindings/c/digest`.
/// The same request writes the same bytes on every platform.
///
/// `api: blob=digest`
///
/// `request_json` is `{"first", "calendar", "days", "latitudeDeg",
/// "longitudeDeg", "altitudeM", "utcOffsetSeconds", "festivals"}`: `first`
/// `{year, month, day}` in `calendar` (Gregorian when left out), `days` 1 to
/// 366 and 60 when left out, `altitudeM` optional and `festivals` an
/// optional festival request. A key it does not read, a place or offset
/// out of range or a festival request its reader refuses is `INVALID_ARG`,
/// named under `digest`; a count out of range `OUT_OF_RANGE` on `days`.
///
/// ```
/// # #[cfg(feature = "builtin-ephemeris")] {
/// # use teistro_ffi::context::{OptionTexts, TsContext};
/// #
/// # let ctx = TsContext::build(&OptionTexts { profile: Some("nepali-committee"), ..OptionTexts::default() }, teistro::Ephemeris::SuryaSiddhanta)?;
/// use teistro_core::Status;
/// use teistro_ffi::blob::{TsBlob, ts_blob_free};
/// use teistro_ffi::panchanga::ts_almanac_digest;
///
/// let week = c"{\"first\": {\"year\": 2026, \"month\": 1, \"day\": 1}, \"days\": 7, \"latitudeDeg\": 27.7172, \"longitudeDeg\": 85.324, \"utcOffsetSeconds\": 20700}";
/// let mut blob = TsBlob::empty();
/// // SAFETY: a live context, a NUL-terminated request and a writable slot.
/// assert_eq!(unsafe { ts_almanac_digest(&raw const ctx, week.as_ptr(), &raw mut blob) }, Status::Ok);
/// assert!(blob.len > 0);
/// // SAFETY: a descriptor the library wrote, freed once.
/// unsafe { ts_blob_free(&raw mut blob) };
/// # }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Safety
///
/// `context` must be a live handle; `request_json` NUL-terminated;
/// `out_blob` valid for a write.
#[cfg_attr(not(test), unsafe(no_mangle))]
pub unsafe extern "C" fn ts_almanac_digest(
    context: *const TsContext,
    request_json: *const c_char,
    out_blob: *mut TsBlob,
) -> Status {
    with_context(context, |ctx| {
        // SAFETY: the entry point's contract.
        let asked = teistro::DigestRequest::from_json(unsafe {
            crate::support::text(request_json, "request_json")
        }?)?;
        let digest = ctx.sdk().almanac().digest(&asked)?;
        // SAFETY: the entry point's contract.
        unsafe { write_plain(out_blob, "out_blob", TsBlob::from_vec(digest.value)) }
    })
}

/// The next day a festival rule or a kind of day falls on after an
/// instant at a place, with no year asked (`03-design/next-occurrence.md`),
/// as canonical JSON `{value, provenance}`: `value` is `{day, keys,
/// festivals, from, limitDays, searchedDays}`, the day in the request's
/// calendar, the keys of the rules that fall on it, the festival
/// reckoning's entries for them on that day, the first day searched (the
/// civil day holding the instant, which counts), the limit and the days
/// reckoned, every catalogue member a full key.
///
/// `request_json` is `{"after", "latitudeDeg", "longitudeDeg",
/// "altitudeM", "utcOffsetSeconds" or "zone", "calendar", "kind", "rule",
/// "festivals", "limitDays"}`: `after` a UTC Julian day; either `kind`
/// (`EKADASHI`, `PURNIMA`, `AMAVASYA` or `SANKRANTI`, each read by rules
/// the SDK states) or `rule`, a key of `festivals`, a festival request;
/// `calendar` the answer's days' (Gregorian when left out), `altitudeM`
/// optional and `limitDays` 1 to 3660, 400 when left out. A key it does
/// not read, neither or both of `kind` and `rule`, a rule the festivals
/// lack, a place or offset out of range or a festival request its reader
/// refuses is `INVALID_ARG`, named under `next`; a limit out of range
/// `OUT_OF_RANGE`; nothing within the limit `LIMIT`, naming `limitDays`;
/// a context without an ephemeris `CAPABILITY`.
///
/// ```
/// # #[cfg(feature = "builtin-ephemeris")] {
/// # use teistro_ffi::context::{OptionTexts, TsContext};
/// #
/// # let ctx = TsContext::build(&OptionTexts { profile: Some("nepali-committee"), ..OptionTexts::default() }, teistro::Ephemeris::SuryaSiddhanta)?;
/// # fn owned(mut out: teistro_ffi::string::TsString) -> String {
/// #     // SAFETY: the library wrote `len` bytes of UTF-8 at `data`.
/// #     let text = String::from_utf8_lossy(unsafe { core::slice::from_raw_parts(out.data, out.len) }).into_owned();
/// #     // SAFETY: a descriptor the library wrote, freed once.
/// #     unsafe { teistro_ffi::string::ts_string_free(&raw mut out) };
/// #     text
/// # }
/// use teistro_core::Status;
/// use teistro_ffi::panchanga::ts_almanac_next;
/// use teistro_ffi::string::TsString;
///
/// // From noon of 1 January 2026 at Kathmandu, the next Sankranti: Maghe
/// // sankranti on 1 Magh 2082, 15 January 2026.
/// let asked = c"{\"after\": 2461042.0, \"latitudeDeg\": 27.7172, \"longitudeDeg\": 85.324, \"altitudeM\": 1400, \"utcOffsetSeconds\": 20700, \"kind\": \"SANKRANTI\"}";
/// let mut out = TsString::empty();
/// // SAFETY: a live context, a NUL-terminated request and a writable slot.
/// assert_eq!(unsafe { ts_almanac_next(&raw const ctx, asked.as_ptr(), &raw mut out) }, Status::Ok);
/// let answer: serde_json::Value = serde_json::from_str(&owned(out))?;
/// assert_eq!(answer["value"]["keys"][0], "MAKARA_SANKRANTI");
/// assert_eq!((answer["value"]["day"]["month"].as_u64(), answer["value"]["day"]["day"].as_u64()), (Some(1), Some(15)));
/// # }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Safety
///
/// `context` must be a live handle; `request_json` NUL-terminated;
/// `out_json` valid for a write.
#[cfg_attr(not(test), unsafe(no_mangle))]
pub unsafe extern "C" fn ts_almanac_next(
    context: *const TsContext,
    request_json: *const c_char,
    out_json: *mut TsString,
) -> Status {
    with_context(context, |ctx| {
        // SAFETY: the entry point's contract.
        let asked = teistro::NextRequest::from_json(unsafe {
            crate::support::text(request_json, "request_json")
        }?)?;
        let answer = ctx.sdk().almanac().next_in_full(&asked)?;
        let json = TsString::from_string(teistro_core::envelope::canonical_json(&answer));
        // SAFETY: the entry point's contract.
        unsafe { write_plain(out_json, "out_json", json) }
    })
}

/// Every day a festival rule or a kind of day falls on, year by year
/// over a span of years (`03-design/rule-years.md`), as canonical JSON
/// `{value, provenance}`: `value` is `{keys, years}`, the keys looked for
/// and each year of the span in order as `{year, first, last, days,
/// festivals}`, its first and last days, each day the target falls on
/// with the keys there (none, one or several), and the festival
/// reckoning's entries for the keys in the year, every catalogue member a
/// full key. The span's days are founded once.
///
/// `request_json` is `{"fromYear", "years", "latitudeDeg",
/// "longitudeDeg", "altitudeM", "utcOffsetSeconds" or "zone", "calendar",
/// "kind", "rule", "group", "festivals"}`: `years` 1 to 50, counted in
/// `calendar` (Gregorian when left out), which the days are written in
/// too; one of `kind` (`EKADASHI`, `PURNIMA`, `AMAVASYA` or `SANKRANTI`),
/// `rule` or `group`, the last two keys of `festivals`, a festival
/// request. A key it does not read, none or two of `kind`, `rule` and
/// `group`, a rule or group the festivals lack, a place or offset out of
/// range or a festival request its reader refuses is `INVALID_ARG`, named
/// under `occurrences` (a missing rule as `rule`, a missing group as
/// `group`); `years` out of range `OUT_OF_RANGE`, naming
/// `occurrences.years`; a context without an ephemeris `CAPABILITY`.
///
/// ```
/// # #[cfg(feature = "builtin-ephemeris")] {
/// # use teistro_ffi::context::{OptionTexts, TsContext};
/// #
/// # let ctx = TsContext::build(&OptionTexts { profile: Some("nepali-committee"), ..OptionTexts::default() }, teistro::Ephemeris::SuryaSiddhanta)?;
/// # fn owned(mut out: teistro_ffi::string::TsString) -> String {
/// #     // SAFETY: the library wrote `len` bytes of UTF-8 at `data`.
/// #     let text = String::from_utf8_lossy(unsafe { core::slice::from_raw_parts(out.data, out.len) }).into_owned();
/// #     // SAFETY: a descriptor the library wrote, freed once.
/// #     unsafe { teistro_ffi::string::ts_string_free(&raw mut out) };
/// #     text
/// # }
/// use teistro_core::Status;
/// use teistro_ffi::panchanga::ts_almanac_occurrences;
/// use teistro_ffi::string::TsString;
///
/// // Pausha's bright Ekadashi at Kathmandu: twice in 2025, so not in 2026.
/// let asked = c"{\"fromYear\": 2025, \"years\": 2, \"latitudeDeg\": 27.7172, \"longitudeDeg\": 85.324, \"altitudeM\": 1400, \"utcOffsetSeconds\": 20700, \"rule\": \"PAUSHA_PUTRADA_EKADASHI\", \"festivals\": {\"rules\": \"NEPAL_PANCHANGA\"}}";
/// let mut out = TsString::empty();
/// // SAFETY: a live context, a NUL-terminated request and a writable slot.
/// assert_eq!(unsafe { ts_almanac_occurrences(&raw const ctx, asked.as_ptr(), &raw mut out) }, Status::Ok);
/// let answer: serde_json::Value = serde_json::from_str(&owned(out))?;
/// let count = |k: usize| answer["value"]["years"][k]["days"].as_array().map(Vec::len);
/// assert_eq!((count(0), count(1)), (Some(2), Some(0)));
/// # }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Safety
///
/// `context` must be a live handle; `request_json` NUL-terminated;
/// `out_json` valid for a write.
#[cfg_attr(not(test), unsafe(no_mangle))]
pub unsafe extern "C" fn ts_almanac_occurrences(
    context: *const TsContext,
    request_json: *const c_char,
    out_json: *mut TsString,
) -> Status {
    with_context(context, |ctx| {
        // SAFETY: the entry point's contract.
        let asked = teistro::OccurrencesRequest::from_json(unsafe {
            crate::support::text(request_json, "request_json")
        }?)?;
        let answer = ctx.sdk().almanac().occurrences_in_full(&asked)?;
        let json = TsString::from_string(teistro_core::envelope::canonical_json(&answer));
        // SAFETY: the entry point's contract.
        unsafe { write_plain(out_json, "out_json", json) }
    })
}

/// One day's facts as short declarative sentences
/// (`03-design/day-in-sentences.md`), as canonical JSON: an envelope whose
/// value is `{locale, draft, sentences, withheld}`, each sentence `{key,
/// params, text}`, `draft` true while the locale's templates wait for a
/// native reviewer (Q42), and `withheld` the facts a polar day holds
/// elsewhere.
///
/// `request_json` is `{date, calendar?, latitudeDeg, longitudeDeg,
/// altitudeM?, utcOffsetSeconds or zone, locale?}`. A key it does not read, or a
/// place or offset out of range, is `INVALID_ARG`, named under
/// `sentences`; a locale not loaded, or one without the templates, is
/// `UNSUPPORTED` on `locale`; a context without an ephemeris is
/// `CAPABILITY`; otherwise as the day.
///
/// ```
/// # #[cfg(feature = "builtin-ephemeris")] {
/// # use teistro_ffi::context::{OptionTexts, TsContext};
/// #
/// # let ctx = TsContext::build(&OptionTexts { profile: Some("nepali-committee"), ..OptionTexts::default() }, teistro::Ephemeris::SuryaSiddhanta)?;
/// # fn owned(mut out: teistro_ffi::string::TsString) -> String {
/// #     // SAFETY: the library wrote `len` bytes of UTF-8 at `data`.
/// #     let text = String::from_utf8_lossy(unsafe { core::slice::from_raw_parts(out.data, out.len) }).into_owned();
/// #     // SAFETY: a descriptor the library wrote, freed once.
/// #     unsafe { teistro_ffi::string::ts_string_free(&raw mut out) };
/// #     text
/// # }
/// use teistro_core::Status;
/// use teistro_ffi::panchanga::ts_almanac_sentences;
/// use teistro_ffi::string::TsString;
///
/// let asked = c"{\"date\": {\"year\": 2026, \"month\": 3, \"day\": 18}, \"latitudeDeg\": 27.7172, \"longitudeDeg\": 85.324, \"altitudeM\": 1400, \"utcOffsetSeconds\": 20700}";
/// let mut out = TsString::empty();
/// // SAFETY: a live context, a NUL-terminated request and a writable slot.
/// assert_eq!(unsafe { ts_almanac_sentences(&raw const ctx, asked.as_ptr(), &raw mut out) }, Status::Ok);
/// let answer: serde_json::Value = serde_json::from_str(&owned(out))?;
/// assert_eq!(answer["value"]["sentences"][0]["key"], "sdk.day.vara");
/// # }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Safety
///
/// `context` must be a live handle; `request_json` NUL-terminated;
/// `out_json` valid for a write.
#[cfg_attr(not(test), unsafe(no_mangle))]
pub unsafe extern "C" fn ts_almanac_sentences(
    context: *const TsContext,
    request_json: *const c_char,
    out_json: *mut TsString,
) -> Status {
    with_context(context, |ctx| {
        // SAFETY: the entry point's contract.
        let asked = teistro::SentencesRequest::from_json(unsafe {
            crate::support::text(request_json, "request_json")
        }?)?;
        let answer = ctx.sdk().almanac().sentences(&asked)?;
        let json = TsString::from_string(teistro_core::envelope::canonical_json(&answer));
        // SAFETY: the entry point's contract.
        unsafe { write_plain(out_json, "out_json", json) }
    })
}

/// Anniversaries kept by the tithi over a span of years, for many people
/// in one call (`03-design/anniversary-span.md`), as canonical JSON
/// `{value, provenance}`: `value` is a festival answer whose
/// `anniversaries` hold each person's days in the order their tithis
/// begin, each `{key, count, kind, origin, monthBy, dayRule, observance}`
/// as a festival request's (`festivals_json`), `dayRule` being `{tithi, at,
/// clause, source}`: the tithi `ORDINARY`, `KSHAYA` or `VRIDDHI`, the
/// window read, the clause that chose the day and where it is stated.
/// Occurrences no day could judge are in `unjudged`.
///
/// `request_json` is `{"fromYear", "years", "latitudeDeg", "longitudeDeg",
/// "altitudeM", "utcOffsetSeconds" or "zone", "calendar", "anniversaries"}`:
/// `fromYear` and `years` (1 to 100) counted in `calendar`, Gregorian when
/// left out, the span running from month 1, day 1 of the first year to the
/// day before month 1 of the year after the last; `altitudeM` optional;
/// `anniversaries` at most 1000, each as a festival request writes one. A
/// key it does not read, a place or offset out of range, an anniversary
/// its check refuses or a key given twice is `INVALID_ARG`, named under
/// `anniversaries`; a `years` out of range `OUT_OF_RANGE`; too many
/// anniversaries `LIMIT`; a context without an ephemeris `CAPABILITY`.
///
/// ```
/// # #[cfg(feature = "builtin-ephemeris")] {
/// # use teistro_ffi::context::{OptionTexts, TsContext};
/// #
/// # let ctx = TsContext::build(&OptionTexts { profile: Some("nepali-committee"), ..OptionTexts::default() }, teistro::Ephemeris::SuryaSiddhanta)?;
/// # fn owned(mut out: teistro_ffi::string::TsString) -> String {
/// #     // SAFETY: the library wrote `len` bytes of UTF-8 at `data`.
/// #     let text = String::from_utf8_lossy(unsafe { core::slice::from_raw_parts(out.data, out.len) }).into_owned();
/// #     // SAFETY: a descriptor the library wrote, freed once.
/// #     unsafe { teistro_ffi::string::ts_string_free(&raw mut out) };
/// #     text
/// # }
/// use teistro_core::Status;
/// use teistro_ffi::panchanga::ts_almanac_anniversaries;
/// use teistro_ffi::string::TsString;
///
/// // A grandfather's barkhi, Kartika's bright 10th, over two years.
/// let asked = c"{\"fromYear\": 2026, \"years\": 2, \"latitudeDeg\": 27.7172, \"longitudeDeg\": 85.324, \"utcOffsetSeconds\": 20700, \"anniversaries\": [{\"key\": \"GRANDFATHER\", \"origin\": {\"by\": \"LUNAR\", \"month\": \"KARTIKA\", \"tithi\": \"SHUKLA_DASHAMI\"}}]}";
/// let mut out = TsString::empty();
/// // SAFETY: a live context, a NUL-terminated request and a writable slot.
/// assert_eq!(unsafe { ts_almanac_anniversaries(&raw const ctx, asked.as_ptr(), &raw mut out) }, Status::Ok);
/// let answer: serde_json::Value = serde_json::from_str(&owned(out))?;
/// let days = answer["value"]["anniversaries"].as_array().ok_or("a list")?;
/// assert_eq!(days.len(), 2);
/// assert_eq!(days[0]["key"], "GRANDFATHER");
/// # }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Safety
///
/// `context` must be a live handle; `request_json` NUL-terminated;
/// `out_json` valid for a write.
#[cfg_attr(not(test), unsafe(no_mangle))]
pub unsafe extern "C" fn ts_almanac_anniversaries(
    context: *const TsContext,
    request_json: *const c_char,
    out_json: *mut TsString,
) -> Status {
    with_context(context, |ctx| {
        // SAFETY: the entry point's contract.
        let asked = teistro::AnniversariesRequest::from_json(unsafe {
            crate::support::text(request_json, "request_json")
        }?)?;
        let answer = ctx.sdk().almanac().anniversaries_in_full(&asked)?;
        let json = TsString::from_string(teistro_core::envelope::canonical_json(&answer));
        // SAFETY: the entry point's contract.
        unsafe { write_plain(out_json, "out_json", json) }
    })
}

/// Every rule of a festival pack with what it is
/// (`03-design/festival-metadata.md` §3), as canonical JSON `{pack, rules}`:
/// each row `{key, form, source, meta, unsourced}`, `form` how its day is
/// found (`LUNAR`, `EKADASHI`, `FOLLOWING`, `DATED`, `PUBLISHED`), `meta`
/// its kind, tradition, communities, regions and fast (each reading
/// `{kind, ifUnable, start, end, source}`), `unsourced` the fields no
/// source gives, and a published row's `subjectTo` and `lastYear`.
///
/// `request_json` is `{"pack"}`, a pack the SDK ships. Nothing is
/// reckoned, so a context without an ephemeris answers. A key it does not
/// read or a pack it does not ship is `INVALID_ARG`, named under `pack`.
///
/// ```
/// # use teistro_ffi::context::{OptionTexts, TsContext};
/// # let ctx = TsContext::build(&OptionTexts::default(), teistro::Ephemeris::None)?;
/// # fn owned(mut out: teistro_ffi::string::TsString) -> String {
/// #     // SAFETY: the library wrote `len` bytes of UTF-8 at `data`.
/// #     let text = String::from_utf8_lossy(unsafe { core::slice::from_raw_parts(out.data, out.len) }).into_owned();
/// #     // SAFETY: a descriptor the library wrote, freed once.
/// #     unsafe { teistro_ffi::string::ts_string_free(&raw mut out) };
/// #     text
/// # }
/// use teistro_core::Status;
/// use teistro_ffi::panchanga::ts_almanac_festival_pack;
/// use teistro_ffi::string::TsString;
///
/// let mut out = TsString::empty();
/// // SAFETY: a live context, a NUL-terminated request and a writable slot.
/// let status = unsafe { ts_almanac_festival_pack(&raw const ctx, c"{\"pack\": \"INDIA_CENTRAL\"}".as_ptr(), &raw mut out) };
/// assert_eq!(status, Status::Ok);
/// let answer: serde_json::Value = serde_json::from_str(&owned(out))?;
/// assert_eq!(answer["pack"], "INDIA_CENTRAL");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Safety
///
/// `context` must be a live handle; `request_json` NUL-terminated;
/// `out_json` valid for a write.
#[cfg_attr(not(test), unsafe(no_mangle))]
pub unsafe extern "C" fn ts_almanac_festival_pack(
    context: *const TsContext,
    request_json: *const c_char,
    out_json: *mut TsString,
) -> Status {
    with_context(context, |ctx| {
        // SAFETY: the entry point's contract.
        let asked = teistro::PackRequest::from_json(unsafe {
            crate::support::text(request_json, "request_json")
        }?)?;
        let answer = ctx.sdk().almanac().festival_pack(&asked);
        let json = TsString::from_string(teistro_core::envelope::canonical_json(&answer));
        // SAFETY: the entry point's contract.
        unsafe { write_plain(out_json, "out_json", json) }
    })
}

/// Every instant in a range at which something changes, as sealed JSON
/// (`03-design/change-points.md`). `request_json` is the record: `first`,
/// optional `last`, `calendar`, `latitudeDeg`, `longitudeDeg`, `altitudeM`,
/// `utcOffsetSeconds` or `zone`, and optional `kinds`.
///
/// ```
/// # use teistro_ffi::context::{OptionTexts, TsContext};
/// #
/// # let ctx = TsContext::build(&OptionTexts::default(), teistro::Ephemeris::Test)?;
/// use teistro_core::Status;
/// use teistro_ffi::panchanga::ts_almanac_changes;
/// use teistro_ffi::string::TsString;
///
/// let asked = c"{\"first\": {\"year\": 2026, \"month\": 11, \"day\": 1}, \"latitudeDeg\": 27.7172, \"longitudeDeg\": 85.324, \"utcOffsetSeconds\": 20700}";
/// let mut out = TsString::empty();
/// // SAFETY: a live context, a NUL-terminated request and a writable slot.
/// assert_eq!(unsafe { ts_almanac_changes(&raw const ctx, asked.as_ptr(), &raw mut out) }, Status::Ok);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Safety
///
/// `context` must be a live handle; `request_json` NUL-terminated;
/// `out_json` valid for a write.
#[cfg_attr(not(test), unsafe(no_mangle))]
pub unsafe extern "C" fn ts_almanac_changes(
    context: *const TsContext,
    request_json: *const c_char,
    out_json: *mut TsString,
) -> Status {
    with_context(context, |ctx| {
        // SAFETY: the entry point's contract.
        let asked = teistro::ChangesRequest::from_json(unsafe {
            crate::support::text(request_json, "request_json")
        }?)?;
        let answer = ctx.sdk().almanac().changes(&asked)?;
        let json = TsString::from_string(teistro_core::envelope::canonical_json(&answer));
        // SAFETY: the entry point's contract.
        unsafe { write_plain(out_json, "out_json", json) }
    })
}

/// What a month grid prints of every date in a range, as sealed JSON
/// (`03-design/month-cells.md`). `request_json` is the record: `first`,
/// optional `last`, `calendar`, `latitudeDeg`, `longitudeDeg`,
/// `altitudeM`, `utcOffsetSeconds` or `zone`, and optional `festivals`, a
/// festival request. The answer is `{cells, observances}`: each cell
/// `{date, vara, sunrise, nextSunrise, normal, tithi, paksha, month, ends,
/// kind, festivals}`, `observances` only when festivals were asked.
///
/// ```
/// # use teistro_ffi::context::{OptionTexts, TsContext};
/// #
/// # let ctx = TsContext::build(&OptionTexts::default(), teistro::Ephemeris::Test)?;
/// use teistro_core::Status;
/// use teistro_ffi::panchanga::ts_almanac_cells;
/// use teistro_ffi::string::TsString;
///
/// let asked = c"{\"first\": {\"year\": 2026, \"month\": 11, \"day\": 1}, \"latitudeDeg\": 27.7172, \"longitudeDeg\": 85.324, \"utcOffsetSeconds\": 20700}";
/// let mut out = TsString::empty();
/// // SAFETY: a live context, a NUL-terminated request and a writable slot.
/// assert_eq!(unsafe { ts_almanac_cells(&raw const ctx, asked.as_ptr(), &raw mut out) }, Status::Ok);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Safety
///
/// `context` must be a live handle; `request_json` NUL-terminated;
/// `out_json` valid for a write.
#[cfg_attr(not(test), unsafe(no_mangle))]
pub unsafe extern "C" fn ts_almanac_cells(
    context: *const TsContext,
    request_json: *const c_char,
    out_json: *mut TsString,
) -> Status {
    with_context(context, |ctx| {
        // SAFETY: the entry point's contract.
        let asked = teistro::CellsRequest::from_json(unsafe {
            crate::support::text(request_json, "request_json")
        }?)?;
        let answer = ctx.sdk().almanac().cells(&asked)?;
        let json = TsString::from_string(teistro_core::envelope::canonical_json(&answer));
        // SAFETY: the entry point's contract.
        unsafe { write_plain(out_json, "out_json", json) }
    })
}

/// The sky at a place and an instant (`03-design/sky-view.md`), answered
/// with `{value, provenance}` as canonical JSON.
///
/// `value` is `{at, siderealTimeDeg, obliquityDeg, atmosphere,
/// eclipticStepDeg, horizonStepDeg, grahas, stars, ecliptic, horizon}`:
/// each of `grahas` `{graha, raDeg, decDeg, altitudeDeg,
/// refractedAltitudeDeg, azimuthDeg}`, topocentric, apparent and of date,
/// the azimuth from north through east and Rahu and Ketu the node the
/// settings name; each of `stars` the same with `star`, `nakshatra` (the
/// nakshatra it is the yogatara of, or null) and `magnitude`; `ecliptic`
/// `{kind, longitudeDeg, altitudeDeg, refractedAltitudeDeg, azimuthDeg}`
/// at every step of tropical longitude and at the `ASCENDANT` and the
/// `DESCENDANT`, in the order of longitude; and `horizon` `{azimuthDeg,
/// raDeg, decDeg, longitudeDeg, latitudeDeg}` at every step of azimuth
/// from north.
///
/// `request_json` is `{"latitudeDeg", "longitudeDeg", "altitudeM", "at",
/// "grahas", "stars", "eclipticStepDeg", "horizonStepDeg", "pressureHpa",
/// "temperatureC"}`: `at` a UTC Julian day, `grahas` and `stars` lists of
/// keys (the nine and the twenty-seven yogataras when left out), each step
/// 0.1 to 90 degrees (5 when left out), and the air 1010 hPa and 10 °C
/// when left out, a pressure of 0 for no refraction. A key it does not
/// read, a place out of range, a step or an atmosphere out of range is
/// `INVALID_ARG`, named under `skyView`; a context without an ephemeris
/// is `CAPABILITY`, and one over a classical astronomy `UNSUPPORTED`
/// (C1185).
///
/// ```
/// # #[cfg(feature = "builtin-ephemeris")] {
/// # use teistro_ffi::context::{OptionTexts, TsContext};
/// #
/// # let ctx = TsContext::build(&OptionTexts::default(), teistro::Ephemeris::Builtin)?;
/// # fn owned(mut out: teistro_ffi::string::TsString) -> String {
/// #     // SAFETY: the library wrote `len` bytes of UTF-8 at `data`.
/// #     let text = String::from_utf8_lossy(unsafe { core::slice::from_raw_parts(out.data, out.len) }).into_owned();
/// #     // SAFETY: a descriptor the library wrote, freed once.
/// #     unsafe { teistro_ffi::string::ts_string_free(&raw mut out) };
/// #     text
/// # }
/// use teistro_core::Status;
/// use teistro_ffi::panchanga::ts_almanac_sky_view;
/// use teistro_ffi::string::TsString;
///
/// let request = c"{\"latitudeDeg\": 27.7172, \"longitudeDeg\": 85.324, \"altitudeM\": 1400, \"at\": 2461345.25}";
/// let mut out = TsString::empty();
/// // SAFETY: a live context, a NUL-terminated request and a writable slot.
/// let status = unsafe { ts_almanac_sky_view(&raw const ctx, request.as_ptr(), &raw mut out) };
/// assert_eq!(status, Status::Ok);
/// let answer: serde_json::Value = serde_json::from_str(&owned(out))?;
/// // The nine grahas and the twenty-seven junction stars.
/// assert_eq!(answer["value"]["grahas"].as_array().map(Vec::len), Some(9));
/// assert_eq!(answer["value"]["stars"].as_array().map(Vec::len), Some(27));
/// # }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Safety
///
/// `context` must be a live handle; `request_json` NUL-terminated;
/// `out_json` valid for a write.
#[cfg_attr(not(test), unsafe(no_mangle))]
pub unsafe extern "C" fn ts_almanac_sky_view(
    context: *const TsContext,
    request_json: *const c_char,
    out_json: *mut TsString,
) -> Status {
    with_context(context, |ctx| {
        // SAFETY: the entry point's contract.
        let asked = teistro::SkyViewRequest::from_json(unsafe {
            crate::support::text(request_json, "request_json")
        }?)?;
        let answer = ctx.sdk().almanac().sky_view_query(&asked)?;
        let json = TsString::from_string(teistro_core::envelope::canonical_json(&answer));
        // SAFETY: the entry point's contract.
        unsafe { write_plain(out_json, "out_json", json) }
    })
}

/// A device's camera pointed at the sky (`03-design/sky-pose.md`),
/// answered with `{value, provenance}` as canonical JSON.
///
/// `value` is `{sky, pose, verticalFovDeg, screen}`: `sky` is
/// `ts_almanac_sky_view`'s value for the same request, unchanged; `pose`
/// the pose asked, its azimuth in `[0, 360)`; and `screen` is `{grahas,
/// stars, ecliptic, horizon}`, one placement `{inView, x, y, offAxisDeg}`
/// for each point of `sky`'s list of the same name, in its order. `x` and
/// `y` are the point in the rectilinear (gnomonic) picture, normalised to
/// `[0, 1]` with the origin at the top left, outside it beyond the frame
/// and null behind the camera; a graha, a star and an ecliptic point are
/// placed at their refracted altitude, a horizon point at nought. The
/// rising lagna point is `sky.ecliptic`'s `ASCENDANT`.
///
/// `request_json` is `ts_almanac_sky_view`'s request with `"pose"`
/// beside it: `{"azimuthDeg", "altitudeDeg", "rollDeg",
/// "horizontalFovDeg", "aspectRatio"}`, the line of sight's azimuth from
/// true north through east (−360 to 360) and altitude (−90 to 90), the
/// roll about it (−180 to 180, positive as the phone turns clockwise seen
/// from its screen), the field across the picture (above 0 and below
/// 180) and the picture's width over its height (0.1 to 10). A missing or
/// out-of-range pose field is `INVALID_ARG` named under `skyPose.pose`,
/// the sky view's own under `skyPose`; the context's refusals are
/// `ts_almanac_sky_view`'s.
///
/// ```
/// # #[cfg(feature = "builtin-ephemeris")] {
/// # use teistro_ffi::context::{OptionTexts, TsContext};
/// #
/// # let ctx = TsContext::build(&OptionTexts::default(), teistro::Ephemeris::Builtin)?;
/// # fn owned(mut out: teistro_ffi::string::TsString) -> String {
/// #     // SAFETY: the library wrote `len` bytes of UTF-8 at `data`.
/// #     let text = String::from_utf8_lossy(unsafe { core::slice::from_raw_parts(out.data, out.len) }).into_owned();
/// #     // SAFETY: a descriptor the library wrote, freed once.
/// #     unsafe { teistro_ffi::string::ts_string_free(&raw mut out) };
/// #     text
/// # }
/// use teistro_core::Status;
/// use teistro_ffi::panchanga::ts_almanac_sky_pose;
/// use teistro_ffi::string::TsString;
///
/// let request = c"{\"latitudeDeg\": 27.7172, \"longitudeDeg\": 85.324, \"at\": 2461345.25, \"pose\": {\"azimuthDeg\": 90, \"altitudeDeg\": 20, \"rollDeg\": 0, \"horizontalFovDeg\": 60, \"aspectRatio\": 0.75}}";
/// let mut out = TsString::empty();
/// // SAFETY: a live context, a NUL-terminated request and a writable slot.
/// let status = unsafe { ts_almanac_sky_pose(&raw const ctx, request.as_ptr(), &raw mut out) };
/// assert_eq!(status, Status::Ok);
/// let answer: serde_json::Value = serde_json::from_str(&owned(out))?;
/// // One placement for each of the sky's twenty-seven yogataras.
/// assert_eq!(answer["value"]["screen"]["stars"].as_array().map(Vec::len), Some(27));
/// # }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Safety
///
/// `context` must be a live handle; `request_json` NUL-terminated;
/// `out_json` valid for a write.
#[cfg_attr(not(test), unsafe(no_mangle))]
pub unsafe extern "C" fn ts_almanac_sky_pose(
    context: *const TsContext,
    request_json: *const c_char,
    out_json: *mut TsString,
) -> Status {
    with_context(context, |ctx| {
        // SAFETY: the entry point's contract.
        let asked = teistro::SkyPoseRequest::from_json(unsafe {
            crate::support::text(request_json, "request_json")
        }?)?;
        let answer = ctx.sdk().almanac().sky_pose_query(&asked)?;
        let json = TsString::from_string(teistro_core::envelope::canonical_json(&answer));
        // SAFETY: the entry point's contract.
        unsafe { write_plain(out_json, "out_json", json) }
    })
}

/// The Sun's and the Moon's sidereal longitudes at instants as the
/// panchanga's limbs read them (SR-137, `03-design/panchanga-reach.md`
/// §3), answered with `{value, provenance}` as canonical JSON.
///
/// `value` is a list, one `{at, sunDeg, moonDeg, elongationDeg, yogaDeg}`
/// for each instant asked and in its order: the two sidereal longitudes,
/// the Moon less the Sun (the tithi's and the karana's angle) and the
/// Moon plus the Sun (the yoga's), each in degrees from 0 to 360, read in
/// the sky every almanac day's limbs are found in. Every knob of the
/// profile is honoured as the limbs honour it: the ayanamsha and its
/// basis, a custom ayanamsha, the panchanga's centre, true or apparent
/// positions and a provider that defines its own zodiac; so at a limb's
/// end the day's search found, the angle sits on the limb's grid to the
/// search's tolerance.
///
/// `request_json` is `{"instants", "latitudeDeg", "longitudeDeg",
/// "altitudeM"}`: one to 4096 UTC Julian days and the place, whose Moon a
/// topocentric panchanga reads; `altitudeM` is 0 when left out. No
/// instants, too many, an instant that is not finite or a place out of
/// range is `INVALID_ARG`, named under `limbAngles`; a context without an
/// ephemeris is `CAPABILITY`.
///
/// ```
/// # #[cfg(feature = "builtin-ephemeris")] {
/// # use teistro_ffi::context::{OptionTexts, TsContext};
/// #
/// # let ctx = TsContext::build(&OptionTexts::default(), teistro::Ephemeris::Builtin)?;
/// # fn owned(mut out: teistro_ffi::string::TsString) -> String {
/// #     // SAFETY: the library wrote `len` bytes of UTF-8 at `data`.
/// #     let text = String::from_utf8_lossy(unsafe { core::slice::from_raw_parts(out.data, out.len) }).into_owned();
/// #     // SAFETY: a descriptor the library wrote, freed once.
/// #     unsafe { teistro_ffi::string::ts_string_free(&raw mut out) };
/// #     text
/// # }
/// use teistro_core::Status;
/// use teistro_ffi::panchanga::ts_almanac_limb_angles;
/// use teistro_ffi::string::TsString;
///
/// let request = c"{\"instants\": [2461345.25, 2461345.75], \"latitudeDeg\": 27.7172, \"longitudeDeg\": 85.324}";
/// let mut out = TsString::empty();
/// // SAFETY: a live context, a NUL-terminated request and a writable slot.
/// let status = unsafe { ts_almanac_limb_angles(&raw const ctx, request.as_ptr(), &raw mut out) };
/// assert_eq!(status, Status::Ok);
/// let answer: serde_json::Value = serde_json::from_str(&owned(out))?;
/// // One reading for each instant, the Moon less the Sun on the circle.
/// let angles = answer["value"].as_array().ok_or("a list")?;
/// assert_eq!(angles.len(), 2);
/// let (sun, moon) = (angles[0]["sunDeg"].as_f64().ok_or("sun")?, angles[0]["moonDeg"].as_f64().ok_or("moon")?);
/// let elongation = angles[0]["elongationDeg"].as_f64().ok_or("elongation")?;
/// assert!((elongation - (moon - sun).rem_euclid(360.0)).abs() < 1e-9);
/// # }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Safety
///
/// `context` must be a live handle; `request_json` NUL-terminated;
/// `out_json` valid for a write.
#[cfg_attr(not(test), unsafe(no_mangle))]
pub unsafe extern "C" fn ts_almanac_limb_angles(
    context: *const TsContext,
    request_json: *const c_char,
    out_json: *mut TsString,
) -> Status {
    with_context(context, |ctx| {
        // SAFETY: the entry point's contract.
        let asked = teistro::LimbAnglesRequest::from_json(unsafe {
            crate::support::text(request_json, "request_json")
        }?)?;
        let answer = ctx.sdk().almanac().limb_angles_request(&asked)?;
        let json = TsString::from_string(teistro_core::envelope::canonical_json(&answer));
        // SAFETY: the entry point's contract.
        unsafe { write_plain(out_json, "out_json", json) }
    })
}

/// The Sun's crossings of any altitudes on every date of a range (#547),
/// answered with `{value, provenance}` as canonical JSON.
///
/// `value` is one `{date, altitudes}` a date, in order; each of
/// `altitudes` is `{altitudeDeg, rises, sets, state}` in the order the
/// altitudes were asked: the UTC Julian days the Sun's centre rises and
/// sets through that altitude in the date's civil day, and `state`,
/// `CROSSES`, `ALWAYS_ABOVE` or `ALWAYS_BELOW`. The altitude is geometric,
/// of the disc's centre, without refraction: −6, −12 and −18 for the
/// civil, nautical and astronomical twilights, +6 for the golden hour's
/// edge. The day's own sunrise is not moved.
///
/// `request_json` is `{"first", "last", "calendar", "latitudeDeg",
/// "longitudeDeg", "altitudeM", "utcOffsetSeconds" | "zone",
/// "altitudesDeg"}`: dates as `{year, month, day}` in `calendar`
/// (Gregorian when left out), `last` the first when left out, at most 366
/// dates, and one to 16 altitudes between −90 and 90. A refusal is
/// `INVALID_ARG` named under `sunCrossings`, or `OUT_OF_RANGE` on `to`; a
/// context without an ephemeris is `CAPABILITY`.
///
/// ```
/// # #[cfg(feature = "builtin-ephemeris")] {
/// # use teistro_ffi::context::{OptionTexts, TsContext};
/// #
/// # let ctx = TsContext::build(&OptionTexts::default(), teistro::Ephemeris::Builtin)?;
/// # fn owned(mut out: teistro_ffi::string::TsString) -> String {
/// #     // SAFETY: the library wrote `len` bytes of UTF-8 at `data`.
/// #     let text = String::from_utf8_lossy(unsafe { core::slice::from_raw_parts(out.data, out.len) }).into_owned();
/// #     // SAFETY: a descriptor the library wrote, freed once.
/// #     unsafe { teistro_ffi::string::ts_string_free(&raw mut out) };
/// #     text
/// # }
/// use teistro_core::Status;
/// use teistro_ffi::panchanga::ts_almanac_sun_crossings;
/// use teistro_ffi::string::TsString;
///
/// let request = c"{\"first\": {\"year\": 2026, \"month\": 12, \"day\": 14}, \"latitudeDeg\": 27.7172, \"longitudeDeg\": 85.324, \"utcOffsetSeconds\": 20700, \"altitudesDeg\": [-6, 6]}";
/// let mut out = TsString::empty();
/// // SAFETY: a live context, a NUL-terminated request and a writable slot.
/// let status = unsafe { ts_almanac_sun_crossings(&raw const ctx, request.as_ptr(), &raw mut out) };
/// assert_eq!(status, Status::Ok);
/// let answer: serde_json::Value = serde_json::from_str(&owned(out))?;
/// // One date, and civil dawn before the Sun clears six degrees.
/// let [dusk, golden] = &answer["value"][0]["altitudes"].as_array().ok_or("a list")?[..] else { panic!("two") };
/// assert_eq!(dusk["state"], "CROSSES");
/// assert!(dusk["rises"][0].as_f64() < golden["rises"][0].as_f64());
/// # }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Safety
///
/// `context` must be a live handle; `request_json` NUL-terminated;
/// `out_json` valid for a write.
#[cfg_attr(not(test), unsafe(no_mangle))]
pub unsafe extern "C" fn ts_almanac_sun_crossings(
    context: *const TsContext,
    request_json: *const c_char,
    out_json: *mut TsString,
) -> Status {
    with_context(context, |ctx| {
        // SAFETY: the entry point's contract.
        let asked = teistro::SunCrossingsRequest::from_json(unsafe {
            crate::support::text(request_json, "request_json")
        }?)?;
        let answer = ctx.sdk().almanac().sun_crossings(&asked)?;
        let json = TsString::from_string(teistro_core::envelope::canonical_json(&answer));
        // SAFETY: the entry point's contract.
        unsafe { write_plain(out_json, "out_json", json) }
    })
}

/// Each day's limbs explained over a range of dates (#557), answered with
/// `{value, provenance}` as canonical JSON.
///
/// `value` is one record a date, in order: `date`, `sunrise` and
/// `nextSunrise` (UTC Julian days), `atSunrise` (the Sun's and the Moon's
/// sidereal longitudes then, with the elongation and the yoga's sum, in
/// degrees), and `tithi`, `nakshatra`, `yoga` and `karana`, each a list of
/// the members the day holds in order. A member is `{member, index, count,
/// fromDeg, toDeg, whole, inside, sunrises}`: its place in its cycle from
/// 1 (a karana's half-tithi of the month, 1 to 60), the cycle's length,
/// the arc of the angle it stands for, when it ran and the part inside the
/// day, and which of the day's two sunrises it held (`OPENING`, `NEXT`,
/// `BOTH` a vriddhi, `NEITHER` a kshaya). A nakshatra adds `padas`, four
/// `{pada, sign, fromDeg, toDeg, at}`: the navamsha sign and when the Moon
/// was in it.
///
/// `request_json` is `{"first", "last", "calendar", "latitudeDeg",
/// "longitudeDeg", "altitudeM", "utcOffsetSeconds" | "zone"}`: dates as
/// `{year, month, day}` in `calendar` (Gregorian when left out), `last`
/// the first when left out, at most 366 dates. A refusal is `INVALID_ARG`
/// named under `limbDetails`, or `OUT_OF_RANGE` on `to`; a context without
/// an ephemeris is `CAPABILITY`.
///
/// ```
/// # #[cfg(feature = "builtin-ephemeris")] {
/// # use teistro_ffi::context::{OptionTexts, TsContext};
/// #
/// # let ctx = TsContext::build(&OptionTexts::default(), teistro::Ephemeris::Builtin)?;
/// # fn owned(mut out: teistro_ffi::string::TsString) -> String {
/// #     // SAFETY: the library wrote `len` bytes of UTF-8 at `data`.
/// #     let text = String::from_utf8_lossy(unsafe { core::slice::from_raw_parts(out.data, out.len) }).into_owned();
/// #     // SAFETY: a descriptor the library wrote, freed once.
/// #     unsafe { teistro_ffi::string::ts_string_free(&raw mut out) };
/// #     text
/// # }
/// use teistro_core::Status;
/// use teistro_ffi::panchanga::ts_almanac_limb_details;
/// use teistro_ffi::string::TsString;
///
/// let request = c"{\"first\": {\"year\": 2026, \"month\": 12, \"day\": 14}, \"latitudeDeg\": 27.7172, \"longitudeDeg\": 85.324, \"utcOffsetSeconds\": 20700}";
/// let mut out = TsString::empty();
/// // SAFETY: a live context, a NUL-terminated request and a writable slot.
/// let status = unsafe { ts_almanac_limb_details(&raw const ctx, request.as_ptr(), &raw mut out) };
/// assert_eq!(status, Status::Ok);
/// let answer: serde_json::Value = serde_json::from_str(&owned(out))?;
/// // The tithi of the sunrise is one of thirty, and a nakshatra has four padas.
/// assert_eq!(answer["value"][0]["tithi"][0]["count"], 30);
/// assert_eq!(answer["value"][0]["nakshatra"][0]["padas"].as_array().map(Vec::len), Some(4));
/// # }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Safety
///
/// `context` must be a live handle; `request_json` NUL-terminated;
/// `out_json` valid for a write.
#[cfg_attr(not(test), unsafe(no_mangle))]
pub unsafe extern "C" fn ts_almanac_limb_details(
    context: *const TsContext,
    request_json: *const c_char,
    out_json: *mut TsString,
) -> Status {
    with_context(context, |ctx| {
        // SAFETY: the entry point's contract.
        let asked = teistro::LimbDetailsRequest::from_json(unsafe {
            crate::support::text(request_json, "request_json")
        }?)?;
        let answer = ctx.sdk().almanac().limb_details(&asked)?;
        let json = TsString::from_string(teistro_core::envelope::canonical_json(&answer));
        // SAFETY: the entry point's contract.
        unsafe { write_plain(out_json, "out_json", json) }
    })
}

/// The spans of a range of days by kind (#555), answered with `{value,
/// provenance}` as canonical JSON.
///
/// `value` is a list of `{kind, member, from, to}`, each kind's spans in
/// the order the kinds were asked and each kind's in the order they
/// begin: UTC Julian days, joined across the days' boundaries where the
/// same member runs on and clipped to the range, from the first day's
/// opening to the last day's close. `kind` is `PANCHAKA` (one span a run,
/// `member` its name under `panchanga.panchaka_name`, left out when
/// unnamed or under `NONE`), `BHADRA` (the vishti karana, no member),
/// `KHARMAS` (the Sun in Sagittarius or Pisces, `member` the sign),
/// `MALMAS` (the adhika month, `member` its amanta name) or `RIKTA`
/// (`member` the tithi); a member is a full catalogue key.
///
/// `request_json` is `{"first", "last", "calendar", "latitudeDeg",
/// "longitudeDeg", "altitudeM", "utcOffsetSeconds" | "zone", "kinds"}`:
/// dates as `{year, month, day}` in `calendar` (Gregorian when left out),
/// `last` the first when left out, at most 366 dates, and at least one
/// kind. A refusal is `INVALID_ARG` named under `rangeSpans`, or
/// `OUT_OF_RANGE` on `to`; a context without an ephemeris is
/// `CAPABILITY`.
///
/// ```
/// # #[cfg(feature = "builtin-ephemeris")] {
/// # use teistro_ffi::context::{OptionTexts, TsContext};
/// #
/// # let ctx = TsContext::build(&OptionTexts::default(), teistro::Ephemeris::Builtin)?;
/// # fn owned(mut out: teistro_ffi::string::TsString) -> String {
/// #     // SAFETY: the library wrote `len` bytes of UTF-8 at `data`.
/// #     let text = String::from_utf8_lossy(unsafe { core::slice::from_raw_parts(out.data, out.len) }).into_owned();
/// #     // SAFETY: a descriptor the library wrote, freed once.
/// #     unsafe { teistro_ffi::string::ts_string_free(&raw mut out) };
/// #     text
/// # }
/// use teistro_core::Status;
/// use teistro_ffi::panchanga::ts_almanac_range_spans;
/// use teistro_ffi::string::TsString;
///
/// let request = c"{\"first\": {\"year\": 2026, \"month\": 12, \"day\": 1}, \"last\": {\"year\": 2026, \"month\": 12, \"day\": 7}, \"latitudeDeg\": 27.7172, \"longitudeDeg\": 85.324, \"utcOffsetSeconds\": 20700, \"kinds\": [\"RIKTA\"]}";
/// let mut out = TsString::empty();
/// // SAFETY: a live context, a NUL-terminated request and a writable slot.
/// let status = unsafe { ts_almanac_range_spans(&raw const ctx, request.as_ptr(), &raw mut out) };
/// assert_eq!(status, Status::Ok);
/// let answer: serde_json::Value = serde_json::from_str(&owned(out))?;
/// // A week holds a rikta tithi, named by its full key.
/// let first = &answer["value"][0];
/// assert_eq!(first["kind"], "RIKTA");
/// assert!(first["member"].as_str().is_some_and(|key| key.starts_with("tithi.")));
/// # }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Safety
///
/// `context` must be a live handle; `request_json` NUL-terminated;
/// `out_json` valid for a write.
#[cfg_attr(not(test), unsafe(no_mangle))]
pub unsafe extern "C" fn ts_almanac_range_spans(
    context: *const TsContext,
    request_json: *const c_char,
    out_json: *mut TsString,
) -> Status {
    with_context(context, |ctx| {
        // SAFETY: the entry point's contract.
        let asked = teistro::RangeSpansRequest::from_json(unsafe {
            crate::support::text(request_json, "request_json")
        }?)?;
        let answer = ctx.sdk().almanac().range_spans(&asked)?;
        let json = TsString::from_string(teistro_core::envelope::canonical_json(&answer));
        // SAFETY: the entry point's contract.
        unsafe { write_plain(out_json, "out_json", json) }
    })
}

/// The blackouts the Sun and the Moon make over a range of civil days by
/// the context's profile (SR-138, `03-design/panchanga-reach.md` §2),
/// answered with `{value, provenance}` as canonical JSON.
///
/// `value` is a list of `{kind, at}` in order of their start: `kind` a
/// `blackout_kind` key (`CHATURMAS`, `ADHIKA_MASA`, `SAMSARPA`,
/// `KSHAYA_MASA`, `KHARMAS`, `PITRU_PAKSHA`, `SANKRANTI` or
/// `HOLASHTAKA`), and `at` `{from, to}`, the UTC Julian days it holds
/// over, clipped to the range from the first day's local midnight to the
/// midnight after the last. The rule is the muhurta search's own season,
/// read in the profile's chart zodiac at the range's middle, geocentric,
/// and is in every build.
///
/// `request_json` is `{"first", "last", "calendar", "utcOffsetSeconds",
/// "zone", "kinds"}`: `first` and `last` (the first when left out) as
/// `{year, month, day}` in `calendar` (Gregorian when left out), the
/// offset or the zone the midnights are read on (one of them), and the
/// kinds wanted, every one when left out. A kind the Sun and the Moon do
/// not make (asta, an eclipse's star or vedha), both or neither clock
/// field, or a range the wrong way round is `INVALID_ARG`, named under
/// `blackouts`; a context without an ephemeris is `CAPABILITY`.
///
/// ```
/// # #[cfg(feature = "builtin-ephemeris")] {
/// # use teistro_ffi::context::{OptionTexts, TsContext};
/// #
/// # let ctx = TsContext::build(&OptionTexts::default(), teistro::Ephemeris::Builtin)?;
/// # fn owned(mut out: teistro_ffi::string::TsString) -> String {
/// #     // SAFETY: the library wrote `len` bytes of UTF-8 at `data`.
/// #     let text = String::from_utf8_lossy(unsafe { core::slice::from_raw_parts(out.data, out.len) }).into_owned();
/// #     // SAFETY: a descriptor the library wrote, freed once.
/// #     unsafe { teistro_ffi::string::ts_string_free(&raw mut out) };
/// #     text
/// # }
/// use teistro_core::Status;
/// use teistro_ffi::panchanga::ts_almanac_blackouts;
/// use teistro_ffi::string::TsString;
///
/// let request = c"{\"first\": {\"year\": 2026, \"month\": 7, \"day\": 1}, \"last\": {\"year\": 2026, \"month\": 12, \"day\": 31}, \"utcOffsetSeconds\": 20700, \"kinds\": [\"CHATURMAS\"]}";
/// let mut out = TsString::empty();
/// // SAFETY: a live context, a NUL-terminated request and a writable slot.
/// let status = unsafe { ts_almanac_blackouts(&raw const ctx, request.as_ptr(), &raw mut out) };
/// assert_eq!(status, Status::Ok);
/// let answer: serde_json::Value = serde_json::from_str(&owned(out))?;
/// // 2026's Chaturmas, Ashadha's bright eleventh to Kartika's.
/// assert_eq!(answer["value"][0]["kind"], "blackout_kind.CHATURMAS");
/// # }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Safety
///
/// `context` must be a live handle; `request_json` NUL-terminated;
/// `out_json` valid for a write.
#[cfg_attr(not(test), unsafe(no_mangle))]
pub unsafe extern "C" fn ts_almanac_blackouts(
    context: *const TsContext,
    request_json: *const c_char,
    out_json: *mut TsString,
) -> Status {
    with_context(context, |ctx| {
        // SAFETY: the entry point's contract.
        let asked = teistro::BlackoutsRequest::from_json(unsafe {
            crate::support::text(request_json, "request_json")
        }?)?;
        let answer = ctx.sdk().almanac().blackouts_request(&asked)?;
        let json = TsString::from_string(teistro_core::envelope::canonical_json(&answer));
        // SAFETY: the entry point's contract.
        unsafe { write_plain(out_json, "out_json", json) }
    })
}

/// The sky state at a place at some instants (#558), answered with
/// `{value, provenance}` as canonical JSON.
///
/// `value` is one `{at, utcOffsetSeconds, sun, moon, moonLight}` an
/// instant, in the order asked: `sun` and `moon` are `{altitudeDeg,
/// refractedAltitudeDeg, azimuthDeg}`, topocentric, the azimuth from north
/// through east; `moonLight` is `{phaseAngleDeg, litFraction,
/// brightLimbDeg, parallacticAngleDeg}`, the phase, lit fraction and
/// bright limb geocentric (Meeus, *Astronomical Algorithms*, ch. 48).
///
/// `request_json` is `{"instants", "latitudeDeg", "longitudeDeg",
/// "altitudeM", "utcOffsetSeconds" | "zone"}`: one to 64 UTC Julian days.
/// A refusal is `INVALID_ARG` named under `skyState`; a context without
/// an ephemeris is `CAPABILITY`, a classical one `UNSUPPORTED`.
///
/// ```
/// # #[cfg(feature = "builtin-ephemeris")] {
/// # use teistro_ffi::context::{OptionTexts, TsContext};
/// #
/// # let ctx = TsContext::build(&OptionTexts::default(), teistro::Ephemeris::Builtin)?;
/// # fn owned(mut out: teistro_ffi::string::TsString) -> String {
/// #     // SAFETY: the library wrote `len` bytes of UTF-8 at `data`.
/// #     let text = String::from_utf8_lossy(unsafe { core::slice::from_raw_parts(out.data, out.len) }).into_owned();
/// #     // SAFETY: a descriptor the library wrote, freed once.
/// #     unsafe { teistro_ffi::string::ts_string_free(&raw mut out) };
/// #     text
/// # }
/// use teistro_core::Status;
/// use teistro_ffi::panchanga::ts_almanac_sky_state;
/// use teistro_ffi::string::TsString;
///
/// // 06:00 UTC on 14 December 2026: a quarter to noon in Kathmandu.
/// let request = c"{\"instants\": [2461388.75], \"latitudeDeg\": 27.7172, \"longitudeDeg\": 85.324, \"utcOffsetSeconds\": 20700}";
/// let mut out = TsString::empty();
/// // SAFETY: a live context, a NUL-terminated request and a writable slot.
/// let status = unsafe { ts_almanac_sky_state(&raw const ctx, request.as_ptr(), &raw mut out) };
/// assert_eq!(status, Status::Ok);
/// let answer: serde_json::Value = serde_json::from_str(&owned(out))?;
/// let now = &answer["value"][0];
/// // Near noon the Sun is up and in the south.
/// assert!(now["sun"]["altitudeDeg"].as_f64() > Some(30.0));
/// assert!(now["moonLight"]["litFraction"].as_f64() <= Some(1.0));
/// # }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Safety
///
/// `context` must be a live handle; `request_json` NUL-terminated;
/// `out_json` valid for a write.
#[cfg_attr(not(test), unsafe(no_mangle))]
pub unsafe extern "C" fn ts_almanac_sky_state(
    context: *const TsContext,
    request_json: *const c_char,
    out_json: *mut TsString,
) -> Status {
    with_context(context, |ctx| {
        // SAFETY: the entry point's contract.
        let asked = teistro::SkyStateRequest::from_json(unsafe {
            crate::support::text(request_json, "request_json")
        }?)?;
        let answer = ctx.sdk().almanac().sky_state(&asked)?;
        let json = TsString::from_string(teistro_core::envelope::canonical_json(&answer));
        // SAFETY: the entry point's contract.
        unsafe { write_plain(out_json, "out_json", json) }
    })
}

/// A day's full series from sunrise to sunrise (#556), answered with
/// `{value, provenance}` as canonical JSON.
///
/// `value` is `{date, sunrise, sunset, nextSunrise, windows}`: each window
/// `{kind, member?, number?, from, to, daytime, nature?, counted?}` in the
/// order they begin, `kind` one of `CHOGHADIYA`, `MUHURTA`, `RAHU_KAALA`,
/// `YAMAGHANDA`, `GULIKA_KAALA`, `ABHIJIT`, `BRAHMA_MUHURTA`,
/// `DURMUHURTA`, `GODHULI`, `VARJYAM`, `AMRIT_KALAM`, `HORA`,
/// `VARA_VELA`, `KAALA_VELA`, `KAALA_RATRI`, `AGNI_VASA`, `SHIVA_VASA`,
/// `CHANDRA_VASA`, `RAHU_VASA` and `BHADRA_VASA`; `member` a catalogue full key, `nature`
/// a `period_nature` key and `counted` how a vasa is counted.
///
/// `request_json` is `{"date", "calendar"?, "latitudeDeg", "longitudeDeg",
/// "altitudeM", "utcOffsetSeconds" | "zone"}`. A refusal is `INVALID_ARG`
/// named under `daySeries`; a context without an ephemeris is
/// `CAPABILITY`.
///
/// ```
/// # #[cfg(feature = "builtin-ephemeris")] {
/// # use teistro_ffi::context::{OptionTexts, TsContext};
/// #
/// # let ctx = TsContext::build(&OptionTexts::default(), teistro::Ephemeris::Builtin)?;
/// # fn owned(mut out: teistro_ffi::string::TsString) -> String {
/// #     // SAFETY: the library wrote `len` bytes of UTF-8 at `data`.
/// #     let text = String::from_utf8_lossy(unsafe { core::slice::from_raw_parts(out.data, out.len) }).into_owned();
/// #     // SAFETY: a descriptor the library wrote, freed once.
/// #     unsafe { teistro_ffi::string::ts_string_free(&raw mut out) };
/// #     text
/// # }
/// use teistro_core::Status;
/// use teistro_ffi::panchanga::ts_almanac_day_series;
/// use teistro_ffi::string::TsString;
///
/// let request = c"{\"date\": {\"year\": 2026, \"month\": 12, \"day\": 14}, \"latitudeDeg\": 27.7172, \"longitudeDeg\": 85.324, \"utcOffsetSeconds\": 20700}";
/// let mut out = TsString::empty();
/// // SAFETY: a live context, a NUL-terminated request and a writable slot.
/// let status = unsafe { ts_almanac_day_series(&raw const ctx, request.as_ptr(), &raw mut out) };
/// assert_eq!(status, Status::Ok);
/// let answer: serde_json::Value = serde_json::from_str(&owned(out))?;
/// let windows = answer["value"]["windows"].as_array().ok_or("windows")?;
/// // Twenty-four horas among them.
/// assert_eq!(windows.iter().filter(|w| w["kind"] == "HORA").count(), 24);
/// # }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Safety
///
/// `context` must be a live handle; `request_json` NUL-terminated;
/// `out_json` valid for a write.
#[cfg_attr(not(test), unsafe(no_mangle))]
pub unsafe extern "C" fn ts_almanac_day_series(
    context: *const TsContext,
    request_json: *const c_char,
    out_json: *mut TsString,
) -> Status {
    with_context(context, |ctx| {
        // SAFETY: the entry point's contract.
        let asked = teistro::DaySeriesRequest::from_json(unsafe {
            crate::support::text(request_json, "request_json")
        }?)?;
        let answer = ctx.sdk().almanac().day_series(&asked)?;
        let json = TsString::from_string(teistro_core::envelope::canonical_json(&answer));
        // SAFETY: the entry point's contract.
        unsafe { write_plain(out_json, "out_json", json) }
    })
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    #![allow(
        clippy::panic,
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::float_cmp,
        clippy::cast_possible_wrap,
        reason = "a test fails by panicking, indexes its own blob and compares the numbers it wrote"
    )]

    use super::{Panchanga, TsLunarMonth, TsMoonEvent, TsYogaCause};
    // As in `chart`'s own tests: the entry point computes through the
    // façade now, and a test of the *encoder* builds the almanac itself.
    use teistro_astro::delta_t::DeltaTModel;
    use teistro_astro::precession::PrecessionModel;
    use teistro_calendar::solar::drik::DrikSun;
    use teistro_calendar::{CalendarDate, Gregorian};
    use teistro_core::catalogue::Ayanamsha;
    use teistro_core::catalogue::Calendar;
    use teistro_core::envelope::Provenance;
    use teistro_core::quantity::{Altitude, Latitude, Longitude, Place};
    use teistro_core::settings::{
        DEFAULT_PROFILE, LunarMonth, OverridePolicy, Profile, SettingsPatch, Sunrise,
    };
    use teistro_core::time::UtcOffset;
    use teistro_panchanga::almanac::Almanac;
    use teistro_port_ephemeris::test_provider::TestProvider;

    /// Kathmandu, where the corpus's own charts are.
    fn place() -> Place {
        Place::new(
            Latitude::literal(27.7172),
            Longitude::literal(85.3240),
            Altitude::literal(1400.0),
        )
    }

    /// A lunar month of days at Kathmandu, with the provenance the
    /// boundary would seal.
    ///
    /// A month rather than a day: the ragged layout cannot be told from a
    /// scalar one over a single day, and it takes a stretch of them for
    /// the limb counts to differ, which is what the offsets have to
    /// survive. Five was not enough — the first version of this test
    /// found its own sample too uniform to prove anything, which is what
    /// the guard at the end is for.
    fn founded() -> (Vec<Panchanga>, Provenance) {
        let provider = TestProvider;
        let resolved = Profile::shipped(DEFAULT_PROFILE)
            .expect("the default profile")
            .resolve(&SettingsPatch::default())
            .expect("it resolves");
        let model = DrikSun::new(
            &provider,
            Ayanamsha::Lahiri,
            Sunrise::CentreNoRefraction.into(),
            OverridePolicy::PreferNative,
            DeltaTModel::TableThenModel,
        );
        let clock = UtcOffset::literal(5, 45, 0);
        let founded = Almanac::new(
            &provider,
            &resolved,
            &model,
            &Gregorian,
            &clock,
            PrecessionModel::default(),
            DeltaTModel::TableThenModel,
        )
        .between(
            &CalendarDate::defined(Calendar::Gregorian, 2024, 6, 17),
            &CalendarDate::defined(Calendar::Gregorian, 2024, 6, 30),
            &place(),
        )
        .expect("a month of founded days");
        (founded.value, founded.provenance)
    }

    /// A batch of almanacs crosses, and each day's rows are where its
    /// counts say they are.
    ///
    #[test]
    fn a_digest_span_is_the_sdk_s_number() {
        use super::TsDigestSpan;
        for (boundary, sdk) in [
            (TsDigestSpan::Tithi, teistro::DigestSpan::Tithi),
            (TsDigestSpan::Nakshatra, teistro::DigestSpan::Nakshatra),
            (TsDigestSpan::Yoga, teistro::DigestSpan::Yoga),
            (TsDigestSpan::Karana, teistro::DigestSpan::Karana),
            (TsDigestSpan::RahuKaala, teistro::DigestSpan::RahuKaala),
            (TsDigestSpan::Yamaghanda, teistro::DigestSpan::Yamaghanda),
            (TsDigestSpan::GulikaKaala, teistro::DigestSpan::GulikaKaala),
            (TsDigestSpan::Choghadiya, teistro::DigestSpan::Choghadiya),
            (TsDigestSpan::Hora, teistro::DigestSpan::Hora),
            (TsDigestSpan::Abhijit, teistro::DigestSpan::Abhijit),
            (TsDigestSpan::Bhadra, teistro::DigestSpan::Bhadra),
            (
                TsDigestSpan::BrahmaMuhurta,
                teistro::DigestSpan::BrahmaMuhurta,
            ),
            (TsDigestSpan::Durmuhurta, teistro::DigestSpan::Durmuhurta),
            (TsDigestSpan::Varjyam, teistro::DigestSpan::Varjyam),
            (TsDigestSpan::AmritKalam, teistro::DigestSpan::AmritKalam),
            (TsDigestSpan::Panchaka, teistro::DigestSpan::Panchaka),
            (TsDigestSpan::MoonSign, teistro::DigestSpan::MoonSign),
            (TsDigestSpan::SunSign, teistro::DigestSpan::SunSign),
        ] {
            assert_eq!(boundary as u8, sdk as u8);
        }
    }

    /// The whole point of the module. A ragged section is only readable
    /// if the counts and the concatenation agree, and nothing else checks
    /// that: a blob whose offsets were off by a day would still parse,
    /// into another day's tithis.
    #[test]
    #[cfg_attr(
        miri,
        ignore = "a month's almanac computed in safe code, fifteen minutes under Miri; the blob writer is the chart round trip's"
    )]
    fn a_batch_of_almanacs_round_trips_through_its_blob() {
        use teistro_idl::blob::Reader;

        let (days, provenance) = founded();
        let bytes = super::encode(
            &days,
            &place(),
            Calendar::Gregorian,
            &provenance,
            &teistro_core::envelope::content_hashes(&days).1,
            &super::Beside::default(),
        )
        .expect("it encodes");
        let schema = crate::schemas::panchanga();
        let reader = Reader::parse(&bytes, &schema).expect("a well-formed blob");

        let summary = reader.fixed("summary").expect("the summary");
        assert_eq!(summary[0].as_i64(), days.len() as i64);
        assert_eq!(summary[1].as_f64(), place().latitude.get());

        // Every count column sums to its section's row count. This is
        // what makes the offsets meaningful at all.
        for (column, section) in [
            ("tithi", "tithi"),
            ("nakshatra", "nakshatra"),
            ("karana", "karana"),
            ("kaalas", "kaalas"),
            ("choghadiya", "choghadiya"),
            ("horas", "horas"),
            ("muhurtas", "muhurtas"),
            ("moon_events", "moon_events"),
        ] {
            let counts = reader.column("counts", column).expect("a count column");
            let total: i64 = counts.iter().map(|c| c.as_i64()).sum();
            assert_eq!(
                total,
                reader.count(section).unwrap_or(0) as i64,
                "`counts.{column}` must account for every row of `{section}`"
            );
        }

        // And each day's own rows are the ones its offset names. Walking
        // the counts is what a reader does, so the test walks them too.
        let counts = reader
            .column("counts", "karana")
            .expect("the karana counts");
        let members = reader
            .column("karana", "member")
            .expect("the karana members");
        let mut at = 0usize;
        for (index, day) in days.iter().enumerate() {
            let count = usize::try_from(counts[index].as_i64()).unwrap_or(0);
            assert_eq!(count, day.limbs.karana.len(), "day {index}'s karana count");
            for (row, span) in day.limbs.karana.iter().enumerate() {
                assert_eq!(
                    members[at + row].as_i64(),
                    i64::from(span.member.id()),
                    "day {index}, karana {row}"
                );
            }
            at += count;
        }
        // The sample must actually be ragged, or the walk above passes
        // over a rectangular layout too and proves nothing.
        assert_ne!(
            days.iter().map(|d| d.limbs.karana.len()).min(),
            days.iter().map(|d| d.limbs.karana.len()).max(),
            "the sample must hold days of differing karana counts"
        );

        // The day section is the shared one, and carries no field that
        // belongs to an instant.
        let vara = reader.column("day", "vara").expect("the varas");
        for (index, day) in days.iter().enumerate() {
            assert_eq!(vara[index].as_i64(), i64::from(day.day.vara.id()));
        }
        assert!(
            reader.column("day", "part").is_err(),
            "`part` belongs to a chart's instant, not to a day"
        );

        let model = reader.bytes("model").expect("the model");
        assert_eq!(model, days[0].day.model.as_bytes());
    }

    /// A range of one day is a blob, and the ordinary case.
    #[test]
    #[cfg_attr(
        miri,
        ignore = "the same month's almanac computed in safe code, twelve minutes under Miri"
    )]
    fn a_range_of_one_day_is_a_batch_of_one() {
        use teistro_idl::blob::Reader;

        let (days, provenance) = founded();
        let one = &days[..1];
        let bytes = super::encode(
            one,
            &place(),
            Calendar::Gregorian,
            &provenance,
            &teistro_core::envelope::content_hashes(one).1,
            &super::Beside::default(),
        )
        .expect("it encodes");
        let schema = crate::schemas::panchanga();
        let reader = Reader::parse(&bytes, &schema).expect("a well-formed blob");
        assert_eq!(reader.fixed("summary").expect("the summary")[0].as_i64(), 1);
        assert_eq!(
            reader.count("horas"),
            Some(24),
            "one day, twenty-four horas"
        );
    }

    /// Every member of the knob crosses, and to an id of its own.
    #[test]
    fn every_lunar_month_member_crosses_to_an_id_of_its_own() {
        let ids: Vec<u8> = LunarMonth::ALL
            .iter()
            .map(|member| {
                TsLunarMonth::of(*member)
                    .unwrap_or_else(|| panic!("`{member}` has no id at the boundary"))
                    as u8
            })
            .collect();
        assert_eq!(ids, vec![0, 1], "one id each, in order");
    }

    /// Every kind the calendar has crosses, and to an id of its own.
    ///
    /// `MonthKind` is the calendar's and exhaustive, so a kind added
    /// there stops this crate compiling rather than crossing as whatever
    /// came first — which is the guard the settings knobs cannot have
    /// (`chart.rs`) and this one can.
    #[test]
    fn every_month_kind_crosses_to_an_id_of_its_own() {
        use teistro_calendar::lunisolar::MonthKind;

        let ids: Vec<u8> = [MonthKind::Nija, MonthKind::Adhika, MonthKind::Kshaya]
            .into_iter()
            .map(|kind| super::TsMonthKind::from(kind) as u8)
            .collect();
        assert_eq!(ids, vec![0, 1, 2], "one id each, in order");
    }

    /// The two boundary-owned enums number from nought and do not
    /// collide with each other's meaning.
    #[test]
    fn the_boundary_enums_number_from_nought() {
        assert_eq!(TsMoonEvent::Rise as u8, 0);
        assert_eq!(TsMoonEvent::Set as u8, 1);
        assert_eq!(TsYogaCause::VaraNakshatra as u8, 0);
        assert_eq!(TsYogaCause::VaraTithiNakshatra as u8, 1);
    }
}
