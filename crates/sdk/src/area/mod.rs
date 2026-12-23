//! The areas: what a consumer reads operations off.
//!
//! An area is a **borrowing view** of a context, which is the Rust
//! equivalent of what it is in every other binding — a frozen instance
//! in Node, a `late final` field in Dart, a `cached_property` in Python.
//! It allocates nothing, it cannot outlive the context it came from, and
//! `sdk.calendar()` costs a pointer copy, so a consumer who wants to
//! keep one writes `let cal = sdk.calendar();` exactly as a Node
//! consumer writes `const cal = ctx.calendar`.
//!
//! The operations in an area are the ones
//! `03-design/surface-areas.md` puts there and no others. That is not
//! tidiness: `check-areas` holds every binding's list to the same
//! canonical paths, so an operation invented here would be an operation
//! the other three lack.
//!
//! One module per area, because eight of them in one file would be one
//! file nobody reads.

pub(crate) mod almanac;
mod calendar;
#[cfg(feature = "chart")]
mod chart;
mod engine;
mod frame;
mod geo;
#[cfg(feature = "chart")]
mod interpret;
pub(crate) mod intl;
mod keys;
#[cfg(feature = "chart")]
mod matching;
#[cfg(feature = "chart")]
mod naming;
#[cfg(feature = "numerology")]
mod numerology;
pub(crate) mod receipt;
#[cfg(feature = "research")]
pub(crate) mod research;
mod time;
pub(crate) mod verify;

use teistro_calendar::solar::drik::DrikSun;
use teistro_calendar::{CalendarSystem, shipped};
use teistro_core::catalogue::{Ayanamsha, Calendar};
use teistro_core::error::Error;
use teistro_panchanga::PackedSun;
use teistro_port_ephemeris::{EphemerisProvider, Models};

use crate::context::Context;

/// The calendar the SDK ships for an id, or the refusal that says why it
/// does not.
///
/// One reading, because two areas need it -- the calendar's six
/// operations and the time area's `civil_of` -- and each would
/// otherwise spell the refusal itself.
pub(crate) fn system_of(id: Calendar) -> Result<&'static dyn CalendarSystem, Error> {
    shipped(id).ok_or_else(|| {
        Error::unsupported(format!("the SDK does not ship the `{}` calendar", id.key()))
            .with_field("calendar")
    })
}

/// The solar model a context reckons its days with: its ayanamsha and its
/// basis, sunrise convention, override policy and Delta T model, over the
/// context's sunrise pack where it holds one.
///
/// One construction, because the chart founder, the almanac and the
/// muhurta search each need it and must agree on it. A custom ayanamsha
/// (a linear rate, a precessed value or a star held at a longitude) is
/// the model's zodiac as a catalogued one is: the Sun is asked tropical
/// and measured by the SDK's value of it (SR-112). Until SR-112 Lahiri
/// stood in for every custom definition here, so the sankrantis and solar
/// months kept Lahiri's zodiac while the chart took the custom one.
pub(crate) fn drik_sun<'p>(
    context: &Context,
    provider: &'p (dyn EphemerisProvider + 'p),
) -> PackedSun<DrikSun<'p, dyn EphemerisProvider + 'p>> {
    let settings = context.settings();
    let sun = DrikSun::new(
        provider,
        Ayanamsha::Lahiri,
        settings.day.sunrise,
        settings.provider.overrides,
        context.delta_t(),
    )
    .with_ayanamsha_choice(settings.frame.ayanamsha)
    // The settings' basis, as every other sidereal place the context
    // gives: without it the model's sankrantis, which the lunar month's
    // adhika test counts, kept the mean basis under every profile,
    // `conformance-baseline`'s true one included (SR-100, C1751).
    .with_ayanamsha_basis(settings.frame.ayanamsha_basis)
    // The engine's models and the horizon's (boundary audit, ranks 3
    // and 4): the sunrise and the sankrantis under the context's own.
    .under(Models::of(settings), settings.day.horizon);
    PackedSun::new(sun, context.sunrise_pack())
}

#[cfg(feature = "schema")]
pub(crate) use almanac::DigestAsked;
#[cfg(feature = "schema")]
pub(crate) use almanac::DisagreementAsked;
#[cfg(feature = "schema")]
pub(crate) use almanac::FestivalCalendarAsked;
pub use almanac::LimbDetailsRequest;
#[cfg(feature = "muhurta")]
pub use almanac::MuhurtaDays;
#[cfg(feature = "schema")]
pub(crate) use almanac::PackAsked;
#[cfg(feature = "schema")]
pub(crate) use almanac::ReasonsAsked;
pub use almanac::{
    AlmanacAnswer, AlmanacArea, AlmanacRequest, AlmanacSections, DayDisagreement, DayDisagreements,
    DisagreementReason, DisagreementRequest, Disagreements, EkadashiDisagreement, FeedForm,
    FeedHint, FeedOptions, FeedSelector, FestivalCalendarRequest, FestivalDays,
    FestivalDisagreement, FestivalDisagreements, LimbChange, LimbDisagreement, MonthDisagreement,
    ReckonedLimb, ReckonedMonth, SuppliedEvent,
};
#[cfg(feature = "schema")]
pub(crate) use almanac::{
    AnniversariesAsked, CellsAsked, ChangesAsked, LimbDetailsAsked, NextAsked, OccurrencesAsked,
    RangeSpansAsked, SentencesAsked, SunCrossingsAsked,
};
pub use almanac::{
    AnniversariesRequest, CellsRequest, ChangesRequest, DayCells, DayClock, MOST_ANNIVERSARIES,
    MOST_OCCURRENCE_YEARS, MOST_YEARS, NextOccurrence, NextRequest, NextTarget, OccurrenceDay,
    OccurrenceYear, Occurrences, OccurrencesRequest, RangeSpansRequest, SunCrossingsRequest,
};
pub use almanac::{
    ChangeTried, PublishedCause, PublishedReason, PublishedReasons, PublishedReasonsRequest,
    ReckonedPlace,
};
pub use almanac::{
    DIGEST_DEFAULT_DAYS, DIGEST_FLAG_FAST, DIGEST_FLAG_PUBLISHED, DIGEST_FORMAT_MAJOR,
    DIGEST_FORMAT_MINOR, DIGEST_MAX_DAYS, DIGEST_NO_NAME, DIGEST_NO_TIME, DIGEST_SCHEMA,
    DigestRequest, DigestSpan, digest_schema,
};
pub use almanac::{DaySentence, DaySentences, SentencesRequest};
// The sky state at a place and some instants (#558).
#[cfg(feature = "schema")]
pub(crate) use almanac::SkyStateAsked;
pub use almanac::SkyStateRequest;
// A day's full series from sunrise to sunrise (#556).
pub use almanac::ChangePackInfo;
#[cfg(feature = "schema")]
pub(crate) use almanac::DaySeriesAsked;
pub use almanac::DaySeriesRequest;
pub use almanac::SunrisePackInfo;
pub use almanac::{FestivalAbout, PackForm, PackListing, PackRequest, PackRow};
pub use almanac::{
    HIMAVATKHANDE, Pitris, SANKALPA_TRADITIONS, SankalpaFor, SankalpaWords, sankalpa_params,
};
pub use calendar::CalendarArea;
#[cfg(all(feature = "chart", feature = "schema"))]
pub(crate) use chart::disagreement_schema;
#[cfg(feature = "chart")]
pub use chart::{
    ChartArea, ChartDisagreementRequest, ChartDisagreements, DashaDisagreement, GrahaDisagreement,
    Interpreted, LagnaDisagreement, MoonStar, NakshatraDisagreement, RunningLord, SignPlacement,
    YogaDisagreement,
};
pub use engine::EngineArea;
pub use frame::FrameArea;
pub use geo::{GeoArea, PlaceRequest};
#[cfg(feature = "chart")]
pub use interpret::{Answers, InterpretArea, Plans};
pub use intl::IntlArea;
pub use keys::KeysArea;
#[cfg(feature = "chart")]
pub use matching::MatchingArea;
#[cfg(feature = "chart")]
pub use naming::NamingArea;
#[cfg(feature = "numerology")]
pub use numerology::NumerologyArea;
#[cfg(feature = "research")]
pub use research::ResearchArea;
pub use time::{TimeArea, ZoneDatabase, ZoneDatabaseSource};
pub use verify::VerifyArea;
