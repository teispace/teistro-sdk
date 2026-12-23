//! The Teistro SDK for Rust: the surface a Rust consumer reads.
//!
//! Node, Dart and Python read `sdk.<area>.<operation>` off a context.
//! This crate is that, in Rust, and it is designed rather than improvised
//! — `docs/03-design/rust-consumer-surface.md` decides its shape, from
//! the measurement in `rust-consumer-surface-measured.md`.
//!
//! What the measurement found, and why this crate exists: a Rust consumer
//! could build a context before this — `TsContext::build` is `pub` — and
//! could not *use* one, because converting a date meant
//! `ts_calendar_convert` with three raw pointers. So Rust had a context
//! it could build and could not use, and two of the nine crates such a
//! context needs were held by the C boundary and by nothing else.
//!
//! ```
//! # // The built-in ephemeris is a feature, and a doctest sees the
//! # // crate's features, so this one compiles away with it rather than
//! # // failing a `--no-default-features` run.
//! # #[cfg(feature = "builtin-ephemeris")] fn run() -> Result<(), teistro::Error> {
//! use teistro::catalogue::Calendar;
//! use teistro::{CalendarDate, Context, Ephemeris};
//!
//! let sdk = Context::builder()
//!     .profile("nepali-drik")
//!     .locale("ne-Deva-NP")
//!     .ephemeris([Ephemeris::Builtin])
//!     .build()?;
//!
//! // 14 April 2015 is 1 Baisakh 2072 BS.
//! let day = CalendarDate::defined(Calendar::Gregorian, 2015, 4, 14);
//! let bs = sdk.calendar().convert(&day, Calendar::BikramSambat)?;
//! assert_eq!((bs.year, bs.month, bs.day), (2072, 1, 1));
//! # Ok(()) }
//! # #[cfg(feature = "builtin-ephemeris")] run().unwrap();
//! ```
//!
//! **It composes the crates; it does not call the SDK's own C ABI.** A
//! Rust consumer reaching itself through a C boundary would write a
//! request struct so the boundary could decode it, and decode a result
//! blob to read numbers the crates had already returned as `JulianDay`
//! and `Longitude`. Eight of the boundary's forty-six entry points are
//! that marshalling and nothing else.

#![cfg_attr(coverage_nightly, feature(coverage_attribute))]

mod area;
mod asked;
#[cfg(feature = "western")]
mod composites;
mod context;
mod coverage;
mod days_request;
mod dossier_names;
mod engine_request;
mod ephemeris;
#[cfg(feature = "chart")]
mod reading;
#[cfg(feature = "svg")]
mod render;
mod scale;
mod texts;
mod time_request;

#[cfg(feature = "muhurta")]
pub use area::MuhurtaDays;
#[cfg(feature = "numerology")]
pub use area::NumerologyArea;
#[cfg(feature = "research")]
pub use area::ResearchArea;
pub use area::VerifyArea;
pub use area::{
    AlmanacAnswer, AlmanacArea, AlmanacRequest, AlmanacSections, CalendarArea, DayDisagreement,
    DayDisagreements, DisagreementReason, DisagreementRequest, Disagreements, EkadashiDisagreement,
    EngineArea, FeedForm, FeedHint, FeedOptions, FeedSelector, FestivalCalendarRequest,
    FestivalDays, FestivalDisagreement, FestivalDisagreements, FrameArea, IntlArea, KeysArea,
    LimbChange, LimbDisagreement, MonthDisagreement, ReckonedLimb, ReckonedMonth, SuppliedEvent,
    TimeArea, ZoneDatabase, ZoneDatabaseSource,
};
pub use area::{
    AnniversariesRequest, CellsRequest, ChangesRequest, DayCells, DayClock, MOST_ANNIVERSARIES,
    MOST_OCCURRENCE_YEARS, MOST_YEARS, NextOccurrence, NextRequest, NextTarget, OccurrenceDay,
    OccurrenceYear, Occurrences, OccurrencesRequest, RangeSpansRequest, SunCrossingsRequest,
};
#[cfg(feature = "chart")]
pub use area::{Answers, ChartArea, InterpretArea, Interpreted, MatchingArea, NamingArea, Plans};
pub use area::{
    ChangeTried, PublishedCause, PublishedReason, PublishedReasons, PublishedReasonsRequest,
    ReckonedPlace,
};
#[cfg(feature = "chart")]
pub use area::{
    ChartDisagreementRequest, ChartDisagreements, DashaDisagreement, GrahaDisagreement,
    LagnaDisagreement, MoonStar, NakshatraDisagreement, RunningLord, SignPlacement,
    YogaDisagreement,
};
pub use area::{
    DIGEST_DEFAULT_DAYS, DIGEST_FLAG_FAST, DIGEST_FLAG_PUBLISHED, DIGEST_FORMAT_MAJOR,
    DIGEST_FORMAT_MINOR, DIGEST_MAX_DAYS, DIGEST_NO_NAME, DIGEST_NO_TIME, DIGEST_SCHEMA,
    DigestRequest, DigestSpan, digest_schema,
};
pub use area::{DaySentence, DaySentences, SentencesRequest};
// What a context answers over, as data, and the mark a span, month, year
// or sky carries where the ephemeris's coverage cut it (SR-136).
pub use coverage::{BikramSambatSpan, Coverage, EphemerisSpan, HolidayYears};
pub use teistro_core::coverage::Clipped;
// The geo port: a place's zone, ground height and admin codes, resolved
// only when a caller asks (`03-design/geo-port.md`, SR-87), and the place
// catalogue: a search, a reverse, a place's names and a unit's places
// (§12, SR-141 and SR-129).
pub use area::{GeoArea, PlaceRequest};
pub use teistro_port_geo::{
    AdminUnit, ChosenName, FoundPlace, GeoBox, GeoPoint, GeoProvider, GeoSource, GeoTable,
    GreatCircle, GroundHeight, LookedUpPlace, NamedPlace, NearPlace, NearbyPlaces, ParentPlace,
    PlaceKind, PlaceListing, PlaceLookup, PlaceName, PlaceNames, PlaceNamesRequest, PlaceReverse,
    PlaceSearch, Population, PopulationKind, ResolvedPlace, SearchFocus, TableName, TablePlace,
    great_circle,
};
// The sankalpa said by a tradition's template (SR-29).
pub use area::{FestivalAbout, PackForm, PackListing, PackRequest, PackRow};
pub use area::{
    HIMAVATKHANDE, Pitris, SANKALPA_TRADITIONS, SankalpaFor, SankalpaWords, sankalpa_params,
};
pub use teistro_panchanga::festival::NextKind;
#[cfg(feature = "muhurta")]
mod aayadi_request;
#[cfg(feature = "western")]
mod antiscia;
mod ashauch_request;
#[cfg(feature = "chart")]
mod band_request;
mod blackouts_request;
#[cfg(feature = "chart")]
mod compose;
#[cfg(feature = "western")]
mod declinations;
mod festival_request;
mod first_year_request;
#[cfg(feature = "chart")]
mod found_request;
#[cfg(feature = "chart")]
mod gochar_request;
#[cfg(feature = "western")]
mod harmonics;
#[cfg(feature = "chart")]
mod hit_request;
#[cfg(feature = "remedies")]
mod ishta_devata;
#[cfg(feature = "kp")]
mod kp_request;
#[cfg(feature = "lalkitab")]
mod lalkitab_request;
mod limb_angles_request;
#[cfg(feature = "chart")]
mod matching_chart;
#[cfg(feature = "western")]
mod midpoints;
#[cfg(feature = "muhurta")]
mod muhurta_request;
#[cfg(feature = "chart")]
mod naam_request;
#[cfg(feature = "chart")]
mod naming_request;
#[cfg(feature = "muhurta")]
mod navatara_request;
#[cfg(feature = "numerology")]
mod numerology_request;
#[cfg(feature = "pakshi")]
mod pakshi_request;
#[cfg(feature = "chart")]
mod partner;
#[cfg(feature = "chart")]
mod plan_request;
mod positions_request;
#[cfg(feature = "prashna")]
mod prashna_request;
#[cfg(feature = "western")]
mod progressed;
#[cfg(feature = "western")]
mod progressions_request;
#[cfg(feature = "rashifal")]
mod rashifal_area;
#[cfg(feature = "rashifal")]
mod rashifal_request;
#[cfg(feature = "rectification")]
mod rectification_request;
#[cfg(feature = "rectification")]
mod rectify;
#[cfg(feature = "remedies")]
mod remedy_request;
mod render_request;
#[cfg(feature = "research")]
mod research_request;
mod sankalpa_request;
mod sky_view_request;
// The record entry points: every area a binding reaches with one JSON
// record, by name (`03-design/mcp-server.md` D3).
pub mod records;
// A consumer's own layouts and dasha systems, read from JSON.
#[cfg(feature = "western")]
mod mapping;
#[cfg(feature = "tajika")]
mod masa_pravesha;
#[cfg(feature = "chart")]
mod mundane;
pub mod registrations;
#[cfg(feature = "chart")]
mod returns;
#[cfg(feature = "chart")]
mod rule_request;
#[cfg(feature = "chart")]
mod rules_bridge;
#[cfg(feature = "chart")]
mod sade_sati_request;
#[cfg(feature = "chart")]
mod sarvatobhadra_request;
#[cfg(feature = "tajika")]
mod tithi_pravesha;
#[cfg(feature = "tajika")]
mod varsha;
#[cfg(feature = "western")]
mod western_aspects;
#[cfg(feature = "western")]
mod western_houses;

#[doc(hidden)]
pub use context::decoded_locales;
pub use context::{Context, ContextBuilder, NEPAL_OFFICIAL_PROFILE, SharedContext};
pub use ephemeris::Ephemeris;
#[cfg(feature = "chart")]
pub use reading::{ChartDrawing, ChartRequest};
pub use scale::{Conversion, Scale};

// The types an operation takes and answers with are the crates' own, and
// are re-exported so a consumer needs one dependency rather than five.
// Re-exported and **not** wrapped: a newtype over `JulianDay` would be a
// second type with the same invariant and no new one (ADR-0023).
//
// The rule this list keeps is checkable rather than a judgement:
// **every type an area's signature names is reachable from this crate
// root.** An operation answering a `CalendarResolution` a consumer
// cannot name is an operation whose answer cannot be matched on, and
// the examples found four of those before this list did —
// `CalendarResolution`, `Envelope`, `ChartFoundation` and `Panchanga`.
// `rust-consumer-surface-measured.md`'s *every type an area's signature
// names is reachable from the crate root* holds it now, born red on
// exactly those four.
pub use teistro_astro::DeltaTModel;
pub use teistro_astro::delta_t::DeltaT;
pub use teistro_calendar::arithmetic::{DateSpan, Overflow};
pub use teistro_calendar::hijri::HijriOffset;
/// What an iCalendar feed's events say (`03-design/icalendar.md`).
pub mod calendar_feed {
    pub use teistro_calendar::ical::{Alarm, Color, Hints, When};
}
pub use teistro_calendar::{CalendarDate, CalendarDay, FixedDay, Weekday};
pub use teistro_chart::day::ChartDay;
pub use teistro_chart::foundation::{
    Apogee, ChartAngles, ChartFoundation, GrahaPosition, LilithPosition,
};
pub use teistro_chart::moment::{BirthEclipse, Moment, MoonStay, RisingSign};
pub use teistro_core::catalogue;
// `canonical_json` and `content_hash` with them: a stored chart keeps
// the bytes the provenance was hashed from, and without these a
// consumer could hold an `Envelope` and not reproduce its own hash.
pub use teistro_core::envelope::{
    CalendarResolution, Envelope, Hash, Provenance, canonical_json, content_hash,
};
pub use teistro_core::error::{Error, Status};
// A house, 1 to 12: the rule language reads one, a placement names one,
// and a Tajika yoga is asked about one, so it lives in `core` and is
// named here once for all three.
pub use teistro_core::house::House;
pub use teistro_core::interval::Interval;
pub use teistro_core::key::KeyId;
// A KP chart's longitudes and spans are exact angles, which a consumer
// reads and compares without converting (`03-design/kp.md`).
pub use teistro_core::angle::Nas;
pub use teistro_core::quantity;
pub use teistro_core::settings;
pub use teistro_panchanga::almanac::Panchanga;
// Whether a day's lunar month is nija, adhika (Nepal's malmas) or kshaya:
// every almanac day carries it, a consumer matches on it, and
// `sdk.calendar.lunarMonth` says it (`03-design/calendar-indian-lunisolar.md` §9).
pub use teistro_calendar::lunisolar::{MonthKind, MonthMargin, NewMoonMargin};
pub use teistro_panchanga::festival;
// What a day is said to be: the panchaka, the muhurta yogas, the disha
// shool and the varjyam, with the tables that place them, so a consumer
// can read the varjyam's start for a star without computing a day.
pub use teistro_panchanga::omen;
// A sankranti's punya kala, which a day carries and a consumer reads, and
// the per-sign ghatis and rules that place it, so the window can be found
// for an entry a consumer holds.
pub use teistro_panchanga::punya;
// The periods a day is divided into, with what names and judges each: the
// thirty muhurtas' names, a hora's nature, and godhuli about a sunset a
// consumer holds, answered without computing a day.
pub use teistro_panchanga::period;
// Which of its day's two sunrises a limb's member held, which is how a
// patro marks vriddhi and kshaya, and the ghati-pala a day's instants
// read as: both answered by every almanac day.
pub use teistro_panchanga::span::{Span, Sunrises};
pub use teistro_time::ghati::GhatiPala;
// A lunar year, the name the sixty-year cycle gives it and the Jovian
// years that ran in it: what `sdk.almanac().years` answers with.
pub use teistro_calendar::samvatsara::JovianYear;
pub use teistro_panchanga::year::LunarYear;
// The year's office-bearers each year carries, and the offices, texts
// and day rules they are named by.
pub use teistro_panchanga::rulers;
// The time a sankalpa recites and how its ayana is reckoned: what
// `sdk.almanac().sankalpa` answers with and asks.
pub use teistro_panchanga::sankalpa::{AyanaReckoning, Sankalpa};
// A Tibetan year's rabjung place and element-animal name: what
// `sdk.calendar().tibetan_year` answers.
pub use teistro_calendar::tibetan::TibetanYear;
// The period of impurity after a birth or a death: what
// `sdk.almanac().ashauch` asks and answers with, every table row data.
pub use teistro_panchanga::ashauch;
// The death-time check: what `sdk.almanac().death_time` asks and answers
// with, every list data.
pub use teistro_panchanga::death_time;
// A death's first year: the sixteen shraddhas, the sapindana and the
// first abdika, what `sdk.almanac().first_year` asks and answers with.
pub use teistro_panchanga::first_year;
// A day's Nepal Sambat date, which `Panchanga::nepal_sambat` reads and
// `AlmanacRequest::with_nepal_sambat` answers beside the days.
pub use teistro_panchanga::nepal_sambat::NepalSambatDate;
// A day's sky, which `AlmanacRequest::with_sky` asks and
// `AlmanacAnswer::sky` answers (`03-design/day-sky.md`).
pub use teistro_astro::day_sky;
// A horizon profile and the rises and sets behind it, which
// `AlmanacRequest::with_visible` asks and `AlmanacAnswer::visible`
// answers (`03-design/terrain-horizon.md`).
pub use teistro_astro::terrain;
// The sky at a place and an instant (`03-design/sky-view.md`).
pub use crate::sky_view_request::{SkyPoseRequest, SkyViewRequest};
// The panchanga's own sidereal longitudes at instants (SR-137,
// `03-design/panchanga-reach.md` §3): what `sdk.almanac().limb_angles`
// asks and answers with.
pub use crate::limb_angles_request::LimbAnglesRequest;
pub use teistro_panchanga::limb::LimbAngles;
// A limb's next member, by its own rule (#548): the tithi, nakshatra and
// yoga round their circles, the karana by where in the month it falls.
pub use teistro_panchanga::limb::{Cycle, LimbsThen, karana_after, karana_index};
// The Sun's crossings of any altitude over a range of dates (#547): what
// `sdk.almanac().sun_crossings` answers with.
pub use teistro_panchanga::almanac::{CrossingState, SunCrossing, SunCrossingDay};
// The spans of a range of days, by kind (#555): what
// `sdk.almanac().range_spans` asks for and answers with.
pub use teistro_panchanga::almanac::{RangeSpan, RangeSpanKind};
// Each day's limbs explained over a range (#557): what
// `sdk.almanac().limb_details` asks and answers with.
pub use area::LimbDetailsRequest;
pub use teistro_panchanga::almanac::{LimbDetail, LimbDetailDay, PadaDetail};
// The sky state at a place and some instants (#558): what
// `sdk.almanac().sky_state` asks and answers with.
pub use area::SkyStateRequest;
pub use teistro_panchanga::almanac::{MOST_SKY_INSTANTS, MoonLight, SkyBody, SkyMoment};
// A day's full series from sunrise to sunrise (#556): what
// `sdk.almanac().day_series` asks and answers with.
pub use area::DaySeriesRequest;
pub use teistro_panchanga::almanac::{DaySeries, DayWindow, VasaCount, WindowKind};
// The season the Sun and the Moon make, in every build (SR-138,
// `03-design/panchanga-reach.md` §2): what `sdk.almanac().blackouts` asks
// and answers with, the rule the muhurta search's season reads.
pub use crate::blackouts_request::BlackoutsRequest;
// Positions in any frame as a binding asks them (SR-111 step 4,
// `03-design/frame-knobs.md` §4): what `sdk.frame().positions` asks.
pub use crate::positions_request::{FrameAsked, FramePositionsRequest, MOST_POSITION_INSTANTS};
pub use teistro_astro::sky_view;
pub use teistro_panchanga::season::{Blackout, SKY_KINDS};
// A device's camera pointed at that sky (`03-design/sky-pose.md`).
pub use teistro_astro::sky_pose;
// What a reading answers with, and the sections it holds: the document
// is `teistro-serial`'s, and an operation that answers one must let a
// consumer name it and every section of it.
pub use teistro_aspect::{Aspects, Drishti, RashiDrishti, SphutaDrishti};
pub use teistro_houses::Houses;
pub use teistro_points::Points;
// The derived points' own functions — the padas and the arudha lagna among
// them, which a consumer counting a pada to another lord needs
// (`points::arudha::arudha_by`, crux C135).
pub use teistro_points as points;
pub use teistro_port_ephemeris::native::{NativeFunction, NativeManifest};
#[cfg(feature = "chart")]
pub use teistro_serial::{Document, Sealed};
// The document's JSON Schema, for a consumer who stores one and wants to
// check it before reading it back (`03-design/document-schema.md`).
#[cfg(feature = "chart")]
pub use teistro_serial::schema;
// A chart as text for a language model (`03-design/dossier.md`).
#[cfg(feature = "chart")]
pub use teistro_serial::dossier;
// A chart's natal facts, kept beside its date-free dossier so its
// transits can be read on any later day (`03-design/gochar-sidecar.md`).
#[cfg(feature = "chart")]
pub use teistro_serial::sidecar::{self, GocharSidecar};
pub use teistro_state::{Anka, GrahaState, Sayanadi};
pub use teistro_vargas::chart::{Axis, VargaChart};
// Chart geometry: the layouts a chart is drawn in, a consumer's own, and a
// chart placed in one (`03-design/chart-geometry.md`).
pub use teistro_geometry as geometry;
pub use teistro_geometry::{Drawing, Layout, Layouts, Placed};
pub use teistro_panchanga::change::{ChangeKind, ChangePoint, ChangePoints};
// A sky's change points over a run of years, and what a context answers of
// the one it reads (`03-design/change-packs.md`).
pub use area::ChangePackInfo;
pub use teistro_panchanga::ChangePack;
// Some places' sunrises over a run of days, and what a context answers of
// the ones it reads (`03-design/sunrise-packs.md`).
pub use area::SunrisePackInfo;
pub use teistro_panchanga::SunrisePack;
// What a month grid prints of a date: `sdk.almanac().cells` answers with
// these (`03-design/month-cells.md`).
pub use teistro_panchanga::cell::{CellKind, DayCell, TithiEnd};
// The zone port, so an application can hand a context its own zone
// database (`ContextBuilder::time_zones`) without naming the crate under it.
pub use teistro_time::{
    FixedZone, LocalCandidates, LocalSeconds, OffsetInfo, TimeZoneProvider, ZONE_PACK_FORMAT,
    ZonePack,
};
// The first-party renderer: a drawing as SVG, themed as data
// (`03-design/render-svg.md`). Not behind a feature: it is pure Rust with
// no dependency the façade lacks, and a consumer who never calls it has
// its code removed by the linker.
#[cfg(feature = "svg")]
pub use teistro_render_svg as render_svg;
// Dashas: a system as a row, the balance at birth, and the period tree read
// without building it (`03-design/dasha-kernels.md`).
#[cfg(feature = "chart")]
pub use crate::plan_request::{PlanInputs, PlanRequest};
pub use crate::render_request::{RenderRequest, Said};
// A chart request composed whole, its records read beside it
// (`03-design/mcp-server.md`, step 2).
#[cfg(feature = "chart")]
pub use crate::compose::{ChartRecords, Composed};
#[cfg(feature = "western")]
pub use crate::compose::{WesternRecords, WesternTables};
#[cfg(feature = "chart")]
pub use crate::found_request::FoundRequest;
// The annual charts a birth is asked for, in one call
// (`03-design/annual-chart.md`).
#[cfg(feature = "chart")]
pub use crate::rule_request::{
    Longevity, LongevitySection, MarakaSection, Present, RuleReadings, RuleRequest, RuleSet,
    RulesReading, RulesSection, ShippedRules,
};
#[cfg(feature = "chart")]
pub use crate::rules_bridge::{
    MarakaWindow, RuleInputs, maraka_windows, rule_chart, rule_periods, rule_vargas,
};
#[cfg(feature = "tajika")]
pub use crate::varsha::{
    AnnualChart, AnnualPlace, Askable, Asked, SahamStrengthReadings, Varsha, VarshaRequest,
    VarshaYear,
};
#[cfg(feature = "chart")]
pub use teistro_dasha as dasha;
// The Jaimini reading a chart answers, named without its module path.
#[cfg(feature = "chart")]
pub use teistro_dasha::jaimini::JaiminiReading;
// Gochar: the transits read from the natal Moon (`03-design/gochar.md`).
#[cfg(feature = "chart")]
pub use crate::gochar_request::{GocharRequest, GocharSection};
#[cfg(feature = "chart")]
pub use crate::hit_request::{HitKind, HitRequest};
#[cfg(feature = "chart")]
pub use crate::sade_sati_request::SadeSatiRequest;
// Gochar's second layer, the Sarvatobhadra chakra's vedhas
// (`03-design/gochar.md` §8).
#[cfg(feature = "chart")]
pub use crate::sarvatobhadra_request::{SarvatobhadraMotion, SarvatobhadraRequest};
// Muhurta: an activity's windows over a range, judged clause by clause
// (`03-design/muhurta.md`), and how asta is seen.
pub use crate::festival_request::{DayOrder, FestivalPack, FestivalRequest};
// A range of days and what is asked beside them, read whole from JSON
// (`03-design/mcp-server.md`, step 2).
pub use crate::days_request::DaysRequest;
pub use crate::engine_request::{EngineCall, ManifestRequest};
// A civil time, an instant, a scale and a date, each read whole from JSON
// (`03-design/mcp-server.md`, step 3).
#[cfg(feature = "muhurta")]
pub use crate::muhurta_request::{Activity, MuhurtaRequest};
// The navatara chakra of a birth star (`03-design/navatara-chakra.md`).
#[cfg(feature = "muhurta")]
pub use crate::navatara_request::NavataraRequest;
// A building's measure read by remainders (`03-design/aayadi.md`).
#[cfg(feature = "muhurta")]
pub use crate::aayadi_request::AayadiRequest;
pub use crate::time_request::{
    AddRequest, BetweenRequest, CalendarReading, CalendarRequest, CivilReading, CivilRequest,
    InEraRequest, ResolveRequest, ScaleRequest,
};
pub use teistro_astro::visibility::Criterion;
// Eclipses: found over the sky, each with how a place sees it
// (`03-design/eclipses.md`); `almanac().eclipses` answers in these.
pub use teistro_astro::eclipse;
pub use teistro_astro::eclipse::EclipsesHere;
#[cfg(feature = "chart")]
pub use teistro_dasha::{
    DashaCursor, DashaDefinition, DashaReading, PeriodRow, RashiDefinition, Share, Timeline,
    UduDefinition, YearDasha, YearRing,
};
#[cfg(feature = "chart")]
pub use teistro_gochar as gochar;
#[cfg(feature = "chart")]
pub use teistro_gochar::GocharFrom;
#[cfg(feature = "muhurta")]
pub use teistro_muhurta as muhurta;
// A hit list answers `Hit`s and is asked about `NatalPoint`s, so a consumer
// names both without reaching into the module.
#[cfg(feature = "chart")]
pub use teistro_gochar::hits::{Hit, NatalPoint};
// Sade Sati answers in its own module's types (`03-design/sade-sati.md`).
#[cfg(feature = "chart")]
pub use teistro_gochar::sade_sati;
// KP: a chart as the KP Readers read it (`03-design/kp.md`).
#[cfg(feature = "kp")]
pub use crate::kp_request::{KP_AYANAMSHAS, KpRequest};
#[cfg(feature = "lalkitab")]
pub use crate::lalkitab_request::{LalKitabRequest, VarshphalRows};
#[cfg(feature = "prashna")]
pub use crate::prashna_request::PrashnaRequest;
#[cfg(feature = "rectification")]
pub use crate::rectification_request::{
    BaselineAsked, CircumstanceAsked, DashaAsked, Purify, Rectification, RectificationRequest,
    SensitivityAsked, SensitivityDasha, SvarodayaAround, SvarodayaAsked,
};
#[cfg(feature = "remedies")]
pub use crate::remedy_request::RemedyRequest;
// The essential dignities of the Hellenistic and later Western tradition:
// the terms, the triplicities, the faces and the sect that chooses among
// them (`03-design/essential-dignities.md`).
#[cfg(feature = "chart")]
pub use teistro_hellenistic as hellenistic;
#[cfg(feature = "chart")]
pub use teistro_hellenistic::{
    Accident, AccidentalRules, AccidentalScores, Almuten, AlmutenRules, Almutens, Application,
    ApplicationKind, AscendantClause, AspectTimeline, ChainEnd, Collection, ConsiderationRules,
    Considerations, Contact, Dignities, DignityKind, DignityRequest, DignityRules, Dispositions,
    DispositorChain, Distance, EssentialDignity, FortitudeRequest, Fortitudes, FortuneRule,
    Impediment, ImpedimentKind, Lot, LotArc, LotFormula, LotPlace, LotPoint, LotReading,
    LotRequest, Matter, MoonClause, MoonCourse, Partile, Perfection, PerfectionRequest,
    PerfectionRules, PlaceReading, PlacedLot, PlanetAccidents, PlanetDignity, PtolemaicAspect,
    RadicalGround, Radicality, Reception, Rulers, Scores, Sect, SectRule, Separation,
    SeventhClause, Siege, SignificatorPlace, Standing, Station, Temperament, Terms, TermsTable,
    Translation, Triplicities, Way, Ways,
};
// Progressions and directions, the modern Western measures held to Leo's
// *The Progressed Horoscope* (`03-design/western-progressions.md`).
#[cfg(feature = "western")]
pub use crate::progressed::{
    ContactRequest, Directed, DirectedPlanet, DirectionArc, MutualContact, Progressed,
    ProgressedContact, ProgressedParallel, ProgressionRequest,
};
#[cfg(feature = "western")]
pub use crate::progressions_request::{ContactWindow, Progressions, ProgressionsRequest};
#[cfg(feature = "chart")]
pub use teistro_interpret as interpret;
#[cfg(feature = "chart")]
pub use teistro_interpret::Plan;
pub use teistro_intl::Item;
#[cfg(feature = "kp")]
pub use teistro_kp as kp;
#[cfg(feature = "kp")]
pub use teistro_kp::{KpChart, KpNumber, KpReading};
#[cfg(feature = "chart")]
pub use teistro_rules as rules;
#[cfg(feature = "chart")]
pub use teistro_rules::longevity::{
    AshtakavargaAyusRules, AyurdayaRules, ChakrayusRules, RasmiRules,
};
#[cfg(feature = "chart")]
pub use teistro_rules::{HouseReading, RuleChart, RuleResult, Strengths, ThreePairsRules};
#[cfg(feature = "tajika")]
pub use teistro_tajika as tajika;
#[cfg(feature = "tajika")]
pub use teistro_tajika::{
    Affliction, AnnualDasha, AnnualDashaRules, AnnualStates, Bala, Between, Chosen, Claim,
    Drishti as TajikaDrishti, DrishtiRules, Favour, Held, MoonBenefic, MoonMayRule, MoonPartner,
    MuddaBalance, Muntha, MunthaDegree, Natal, NoneAspects, Office, OfficeBearers, Panchavargiya,
    Pravesha, Qualification, Reading as VarshaReading, Relation as TajikaRelation, Strength,
    SubDegree, TambiraMover, Tied as VarsheshaTied, Varshesha, VarsheshaRules, YearClock, YearYoga,
    YearYogas, Yoga as TajikaYoga, YogaRules,
};
#[cfg(feature = "western")]
pub use teistro_western as western;
#[cfg(feature = "western")]
pub use teistro_western::{AngleMethod, ArcMeasure, Progression};
// The Western aspects a chart holds, under Leo's orbs or Lilly's moieties
// (`03-design/western-aspects.md`), and those between two charts
// (`03-design/western-synastry.md`).
#[cfg(feature = "western")]
pub use teistro_western::{
    AspectOrb, AspectRequest, BodyOrb, OrbModel, SynastryRequest, SynastryRow, SynastryZodiac,
    WesternAspect, WesternAspectRow,
};
#[cfg(feature = "western")]
pub use western_aspects::{PartnerReading, PartnerSynastry};
// The shapes several aspects make together: the grand trine, T-square,
// grand cross, yod, kite, mystic rectangle and stellium
// (`03-design/western-configurations.md`).
#[cfg(feature = "western")]
pub use teistro_western::{
    Configuration, ConfigurationKind, ConfigurationRequest, ConfigurationRules,
};
// The declinations a chart's points stand at and Leo's parallels among
// its planets (`03-design/western-declinations.md`).
#[cfg(feature = "western")]
pub use declinations::Declinations;
#[cfg(feature = "western")]
pub use teistro_western::{
    Declined, DeclinedPoint, ParallelRequest, ParallelRow, SynastryParallelRow,
};
// Each planet's reflections about the solstices and the equinoxes, and the
// pairs standing in one (`03-design/western-antiscia.md`).
#[cfg(feature = "western")]
pub use teistro_western::{
    Antiscia, AntisciaRequest, Antiscion, AntiscionRow, CuspAntiscion, PlanetAt, antiscion_deg,
    contrantiscion_deg,
};
// A planet equally distant from two others along the zodiac, on either
// point of their midpoint axis (`03-design/western-midpoints.md`).
#[cfg(feature = "western")]
pub use teistro_western::{
    DEFAULT_MIDPOINT_ORB_DEG, MidpointRequest, MidpointRow, SynastryMidpointRow,
};
// A chart's Western houses: Placidus unless asked, and Leo's ascendant
// reaching one sidereal hour above it (`03-design/western-houses.md`).
#[cfg(feature = "western")]
pub use teistro_western::{
    ASCENDANT_REACH_DEG, HouseFrame, HouseOverlay, HouseOverlays, HousePlacement, HouseRequest,
    LEO_HOUSE_SYSTEM, LILLY_HOUSE_SYSTEM, OverlayCusps, WesternHouses,
};
// A chart's harmonics after Addey: every point multiplied by a whole
// number, and the points meeting in it (`03-design/western-harmonics.md`).
#[cfg(feature = "western")]
pub use teistro_western::{
    ADDEY_HARMONIC_ORB_DEG, HarmonicChart, HarmonicPlaced, HarmonicPoint, HarmonicRequest,
    HarmonicRow, MAX_HARMONIC, MAX_HARMONIC_ORB_DEG,
};
// Matching: the Ashta Koota and the ten considerations of two charts'
// Moons, the Kuja dosha of their Mars, and naam milan of two names, which
// needs no chart (`03-design/matching.md`).
#[cfg(feature = "chart")]
pub use matching_chart::{Matched, PartnerMatching};
#[cfg(feature = "chart")]
pub use naam_request::NaamRequest;
// A guna total graded into bands and said in words (SR-39).
#[cfg(feature = "chart")]
pub use band_request::{BandRequest, BandWords};
// Naming a child (nāmakaraṇa) by the same cakra, and a consumer's name
// book, which read no sky (`03-design/namakarana.md`).
#[cfg(feature = "chart")]
pub use naming_request::{
    LoadedBook, NameChecked, NameRead, NamingCheckRequest, NamingLoadRequest, NamingOfRequest,
    NamingReadRequest, NamingSuggestRequest, NamingSyllablesRequest,
};
#[cfg(feature = "numerology")]
pub use numerology_request::NumerologyRequest;
#[cfg(feature = "chart")]
pub use partner::Partner;
#[cfg(feature = "chart")]
pub use teistro_matching as matching;
#[cfg(feature = "chart")]
pub use teistro_matching::{
    AshtaKoota, Avakahada, BirthSyllable, KootaReading, KootaRow, KootaRules, Kuja, KujaLifts,
    KujaRules, MarriageDosha, MatchRole, NaamMilan, NaamRules, NameRules, NameSyllable, Native,
    Porutham, PoruthamReading, PoruthamRow, PoruthamRules, avakahada, birth_syllable, naam_milan,
    name_syllable,
};
// Numerology: a name and a civil date under Balliett's cycle and Cheiro's
// table, which reads no sky (`03-design/numerology.md`).
#[cfg(feature = "numerology")]
pub use teistro_numerology as numerology;
/// Studies over a batch of births (`03-design/research.md`): the
/// kernel's statistics, which read no sky, and the façade's studies,
/// which found the charts they are read on.
#[cfg(feature = "research")]
pub mod research {
    pub use crate::area::research::{
        Birth, DEFAULT_UNCERTAINTY_STEP_MINUTES, EventShuffle, EventStudy, Holds,
        MAX_UNCERTAINTY_MINUTES, Recombine, Referents, Study, Subject,
    };
    pub use teistro_research::*;
}
/// What a text claims of the time, checked against what the SDK computes
/// (`03-design/lexicon.md` §3): what `sdk.verify().claims` takes and
/// answers with; and receipts, a record's answer named so it can be
/// computed again, and the check of one (`03-design/receipts-and-datasets.md`
/// §1): what `sdk.verify().issue` and `sdk.verify().receipt` take and
/// answer with.
pub mod verify {
    pub use crate::area::receipt::{
        IssueRequest, Issued, Moved, NotRerun, NotRerunCause, ReceiptCheck, ReceiptVerdict, Side,
    };
    pub use crate::area::verify::{Claim, Claims, ClaimsRequest, Unread, Verdict};
    pub use teistro_core::receipt::{FORMAT, Receipt, ReceiptProvider};
}
/// The finders (A2-1): the times a muhurta rule set leaves
/// (`03-design/election-search.md`), when an observance falls under each
/// tradition (`03-design/observance-finder.md`) and a day for many people
/// (`03-design/people-digest.md`), each one record.
pub mod finders {
    #[cfg(feature = "muhurta")]
    pub use crate::area::almanac::elect::{ElectRequest, ElectedWindow, Elections};
    pub use crate::area::almanac::observance::{
        Difference, Kept, MOST_TRADITIONS, ObservanceFinding, ObservanceRequest, Occurrence,
        Parting, Reckoning, Tradition, TraditionReckoned, UnjudgedIn,
    };
    #[cfg(all(feature = "chart", feature = "muhurta"))]
    pub use crate::area::almanac::people::{
        DASHA_DEPTH, MOST_PEOPLE, PeopleDigest, PeopleRequest, Person, PersonDay, RunningPeriod,
    };
}
// Prashna: the query chart read as Shatpanchashika prints it
// (`03-design/prashna.md`).
#[cfg(feature = "prashna")]
pub use teistro_prashna as prashna;
// Rectification: the parts of a birth window the verses that test a
// birth time leave standing (`03-design/rectification.md`).
#[cfg(feature = "rectification")]
pub use teistro_rectification as rectification;
// Lal Kitab: the 1952 edition's teva, its reading and the 35-year cycle
// (`03-design/lalkitab.md`).
#[cfg(feature = "lalkitab")]
pub use teistro_lalkitab as lalkitab;
// Pancha Pakshi: the five birds' activities by yama and sub-period, the
// death birds and the relations (`03-design/pakshi.md`).
pub use crate::ashauch_request::{
    AshauchQuery, DeathTimeQuery, HouseholdQuery, KinQuery, RiteQuery,
};
pub use crate::first_year_request::FirstYearQuery;
#[cfg(feature = "pakshi")]
pub use crate::pakshi_request::{PakshiDay, PakshiNative, PakshiRequest};
#[cfg(feature = "research")]
pub use crate::research_request::{DatasetAnswer, ResearchAnswer, ResearchRequest, ResearchStudy};
pub use crate::sankalpa_request::{SankalpaRequest, SankalpaWordsRequest};
#[cfg(feature = "pakshi")]
pub use teistro_pakshi as pakshi;
// Remedies: a lagna's functional natures after Laghu Parashari and BPHS
// ch. 13 (`03-design/remedies.md`).
#[cfg(feature = "remedies")]
pub use teistro_remedies as remedies;
// Rashifal: one period read for each of the twelve signs from
// Phaladeepika ch. 26's gochar (`03-design/rashifal.md`).
#[cfg(feature = "rashifal")]
pub use crate::rashifal_request::{
    EVENT_GRAHAS, RashifalAnswer, RashifalBatch, RashifalPeriod, RashifalRequest, Snapshot,
};
#[cfg(feature = "rashifal")]
pub use teistro_rashifal as rashifal;
// A body's returns to its own natal place, the lunar return after Morin,
// and to a place an offset past it, the half- and quarter-returns
// (`03-design/western-returns.md`).
#[cfg(feature = "chart")]
pub use crate::returns::{BodyReturn, OffsetReturn};
// Mundane charts: an ingress, the lunation before one, an eclipse, a
// great conjunction or an event on record, cast for a place
// (`03-design/mundane-charts.md`).
#[cfg(feature = "chart")]
pub use crate::mundane::{
    CONJUNCTION_STEP_DAYS, MundaneChart, MundaneEvent, MundaneIngress, MundaneMoment,
    MundaneRequest,
};
// A chart recast at other places, and the astrocartography lines
// (`03-design/astrocartography.md`).
#[cfg(feature = "western")]
pub use crate::mapping::{
    Astrocartography, AstrocartographyRequest, RELOCATION_PLACES_MAX, RelocatedChart, Relocation,
    RelocationPlace, RelocationRequest,
};
// One year's months, or one month's days, as a chart request asks for
// them (`03-design/annual-chart.md`).
#[cfg(feature = "tajika")]
pub use crate::masa_pravesha::{MasaPraveshaRequest, MasaRow};
// Each year's instant the birth's tithi returns around the solar return,
// chosen by a named rule (`03-design/tithi-pravesha.md`).
#[cfg(feature = "tajika")]
pub use crate::tithi_pravesha::{
    TITHI_WINDOW_DAYS, TithiPravesha, TithiPraveshaRequest, TithiRule,
};
// One chart of two: the composite from the midpoints of their positions,
// and the Davison birth between them (`03-design/western-composites.md`).
#[cfg(feature = "western")]
pub use teistro_western::{ChartPoints, Composite};
// The sahams: a formula over a chart's points, the source's forty-one as a
// table of them, and the readings the tradition divides over
// (`03-design/tajika-sahams.md`).
#[cfg(feature = "tajika")]
pub use teistro_tajika::{
    AddSign, HousePoints, RogaReading, Saham, SahamFormula, SahamPlace, SahamPoint, SahamReading,
    SahamRules, SahamTerm, SahamTriple,
};
// The Harsha bala: four places a planet of the annual chart is happy in
// (`03-design/tajika-harsha.md`).
#[cfg(feature = "tajika")]
pub use teistro_tajika::{Harsha, HarshaGrade, HarshaRules, VenusPlace};
// A saham's strength, clause by clause, and the readings it is judged under
// (`03-design/tajika-saham-strength.md`).
#[cfg(feature = "tajika")]
pub use teistro_tajika::{
    Friendship, SahamNatures, SahamStrength, SahamStrengthRules, StrongClause, WeakClause,
};
// Strength measures: the Ashtakavarga, the Vimshopaka and the Shadbala, each
// with the rules it was read under (`03-design/strength-schemes.md`).
#[cfg(feature = "chart")]
pub use teistro_strength as strength;
// The typed accessor tree: every message of the SDK's locale as a value
// of its own parameters. A **module** tree, because that is what a
// namespace is in Rust — where Node writes
// `ctx.intl.messages.sdk.reason.grahaInBhava({ … })`.
pub use teistro_intl::messages;
// What the locale area takes and answers with.
pub use teistro_intl::source::{Entity, Tree};
pub use teistro_intl::translit::Script;
pub use teistro_intl::{Intl, Loaded, Params, Rendered, TypedMessage, Value, params};
// Numbers and amounts in words (`03-design/amounts-in-words.md`): what
// `intl().in_words` takes and answers with.
pub use teistro_intl::words::{
    AmountInWords, InWords, InWordsRequest, WordsAmount, WordsAmountValue, WordsDigits,
    WordsGrouping, WordsRounding, WordsStyle,
};
// A date or a time as text and parts: what `intl().time` and
// `intl().date` take and answer with.
pub use teistro_intl::ClockTime;
pub use teistro_intl::civil::{
    CivilPart, CivilPartKind, CivilText, DateStyle, DateTextRequest, TimeStyle, TimeTextRequest,
};
// The lexicon and its reverse (`03-design/lexicon.md`): what
// `intl().lexicon` and `intl().lookup` take and answer with.
pub use teistro_intl::lexicon::{
    Lexicon, LexiconEntry, LexiconForm, LexiconRequest, Lookup, LookupCandidate, LookupMatch,
    LookupRequest,
};
// Dates found in a text (`03-design/lexicon.md` §2): what `intl().dates`
// takes and answers with.
pub use teistro_intl::dates::{DateOrder, DateReading, DatesRequest, FoundDate, FoundDates};
// Making a pack, which is the other half of loading one. `Loaded` is what
// `load_pack` answers with and was published already; this is what a
// consumer with locale sources of its own — or with the SDK's readings
// corpus, which is loaded rather than embedded — builds one from
// (`03-design/interpretation-records.md` §3).
pub use teistro_intl::pack;
// What `positions` takes and answers with, and what an ephemeris of
// your own implements. Re-exported because a consumer needing five
// dependencies to call one operation is the thing this crate exists to
// stop -- and the test for `positions` reached past it before these
// were here, which is how the gap was noticed.
pub use teistro_astro::completion::{Completed, Completion};
pub use teistro_core::time::UtcOffset;
// And what an ephemeris of your own needs to *implement* the port, not
// merely to call it: writing a provider is a first-class use of this
// crate (ADR-0029 hands a Rust consumer the adapters as `rlib`s), so a
// consumer writing one should need this dependency and no other.
pub use teistro_port_ephemeris::capabilities::{Astronomy, DistanceUnit, SpeedModel};
pub use teistro_port_ephemeris::columns::{EphemerisKind, Source};
pub use teistro_port_ephemeris::provider::validate;
pub use teistro_port_ephemeris::{
    Body, Capabilities, Cell, CellStatus, Centre, Coordinates, Corrections, EphemerisProvider,
    Equinox, Frame, Identity, Overrides, PositionColumns, PositionRequest, ProviderError,
    TimeScale, Zodiac,
};
// A chart's day and an almanac's are one record, `LocalDay`, and a
// consumer reading either names its type from here rather than from the
// time crate underneath.
pub use teistro_time::{
    CivilDateTime, CivilTime, ClockReading, DayState, LocalDay, PolarKind, Resolved, ZoneEra,
    ZoneResolution, ZoneSource, ZoneSpec,
};

/// The Julian day at the UTC midnight that begins a fixed day.
///
/// A **free function** and not an area's operation, as it is in the
/// other three bindings: it takes no context, because a fixed day and a
/// Julian day are two spellings of the same integer and nothing about a
/// profile or a locale can change the arithmetic.
///
/// ```
/// use teistro::{FixedDay, jd_of_fixed};
/// // Fixed day 1 is 1 January of the year 1 (proleptic Gregorian).
/// assert_eq!(jd_of_fixed(FixedDay::new(1)), 1_721_425.5);
/// // J2000.0 is noon on fixed day 730 120.
/// assert_eq!(jd_of_fixed(FixedDay::new(730_120)) + 0.5, 2_451_545.0);
/// ```
#[must_use]
pub fn jd_of_fixed(fixed: FixedDay) -> f64 {
    #[expect(
        clippy::cast_precision_loss,
        reason = "a fixed day within any calendar's range is exact in an f64"
    )]
    let day = fixed.get() as f64;
    day + FixedDay::JD_EPOCH
}

/// The fixed day a Julian day falls in, and the fraction of that day
/// elapsed since its midnight.
///
/// ```
/// use teistro::{FixedDay, fixed_of_jd, jd_of_fixed};
/// // J2000.0 is half-way through its day.
/// assert_eq!(fixed_of_jd(2_451_545.0), (FixedDay::new(730_120), 0.5));
/// // A midnight begins its day, and reads back as it was written.
/// let day = FixedDay::new(739_534);
/// assert_eq!(fixed_of_jd(jd_of_fixed(day)), (day, 0.0));
/// ```
#[must_use]
pub fn fixed_of_jd(jd: f64) -> (FixedDay, f64) {
    FixedDay::from_local_jd(jd)
}

// `BUNDLES` and `LEFT_OUT`: the SDK's locales this build embeds and leaves
// out (SR-150), built from `i18n/` by this crate's build
// script so a consumer needs no files to render its messages (ADR-0010).
include!(concat!(env!("OUT_DIR"), "/bundles.rs"));

/// The README's examples, run as doctests so that the first page a
/// reader meets cannot drift from the crate. They open the built-in
/// ephemeris, so a build without it does not run them.
#[cfg(all(doctest, feature = "builtin-ephemeris"))]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
