//! A build without `documents` (SR-190, `03-design/documents-switch.md`): a
//! request written as JSON is refused as `UNSUPPORTED` naming the feature,
//! a typed call answers with its hashes not made, and a hash that decides
//! something is made all the same.
//!
//! Compiled only without `documents`; fast-check runs it.

#![cfg(all(
    not(feature = "documents"),
    feature = "builtin-ephemeris",
    feature = "change-packs"
))]
#![allow(
    clippy::unwrap_used,
    missing_docs,
    reason = "a test fails by panicking"
)]

use std::sync::Arc;

use teistro::catalogue::Calendar;
use teistro::quantity::{Altitude, Latitude, Longitude, Place};
use teistro::{CalendarDate, Context, Ephemeris, Interval, PackRequest, Status, UtcOffset};

fn date(day: u8) -> CalendarDate {
    CalendarDate::defined(Calendar::Gregorian, 2024, 1, day)
}

fn kathmandu() -> Place {
    Place::new(
        Latitude::literal(27.7172),
        Longitude::literal(85.324),
        Altitude::literal(1_300.0),
    )
}

#[test]
fn a_document_is_refused_by_the_feature_that_reads_it() {
    let refused = PackRequest::from_json(r#"{"pack": "NEPAL"}"#).unwrap_err();
    assert_eq!(refused.status, Status::Unsupported);
    assert_eq!(refused.field(), Some("pack"));
    assert!(
        refused.message.contains("`documents`"),
        "{}",
        refused.message
    );
}

#[test]
fn a_typed_call_answers_with_its_hashes_not_made() {
    let sdk = Context::builder()
        .ephemeris([Ephemeris::Builtin])
        .build()
        .unwrap();
    let days = sdk
        .almanac()
        .of(
            &date(1),
            &date(3),
            &kathmandu(),
            UtcOffset::literal(5, 45, 0),
        )
        .unwrap();
    assert_eq!(days.value.len(), 3);
    assert!(!days.provenance.input_hash.is_made());
    assert!(!days.provenance.content_hash.is_made());
    // What a sidecar and a tradition are held to.
    assert_eq!(days.provenance.settings_hash, sdk.settings_hash());
    assert!(sdk.settings_hash().is_made());
}

#[test]
fn a_pack_is_still_held_to_its_sky() {
    let builder = || Context::builder().ephemeris([Ephemeris::Builtin]);
    let sdk = builder().build().unwrap();
    let pack = sdk
        .almanac()
        .write_change_pack(Interval::literal(2_460_310.5, 2_460_341.5))
        .unwrap();
    assert!(pack.sky().is_made());
    let pack = Arc::new(pack);
    let refused = builder()
        .profile("kp-default")
        .change_pack(Arc::clone(&pack))
        .build()
        .unwrap_err();
    assert_eq!(refused.field(), Some("change_pack.sky"));
    let reader = builder().change_pack(pack).build().unwrap();
    let read = |sdk: &Context| {
        sdk.almanac()
            .day(&date(10), &kathmandu(), UtcOffset::literal(5, 45, 0))
            .unwrap()
            .value
    };
    assert_eq!(read(&reader), read(&sdk));
}
