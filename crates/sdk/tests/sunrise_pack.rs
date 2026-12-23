//! A context reading its places' sunrises from a pack
//! (`03-design/sunrise-packs.md` §4 and §6): the same answers as computed,
//! provenance included; a pack of another sky or horizon refused or dropped;
//! and the signature checked first. The key is made here from a fixed seed.

#![cfg(all(
    feature = "change-packs",
    feature = "sunrise-packs",
    feature = "signed-packs",
    feature = "builtin-ephemeris"
))]
#![allow(
    clippy::unwrap_used,
    missing_docs,
    reason = "a test fails by panicking"
)]

use std::sync::Arc;

use ed25519_dalek::{Signer as _, SigningKey};
use teistro::catalogue::Calendar;
use teistro::quantity::{Altitude, Latitude, Longitude, Place};
use teistro::settings::{SettingsPatch, Sunrise};
use teistro::{
    CalendarDate, Context, ContextBuilder, Envelope, Ephemeris, Interval, Panchanga, SunrisePack,
    UtcOffset,
};

const RAMAN: &str = r#"{"frame": {"ayanamsha": {"kind": "CATALOGUED", "id": "RAMAN"}}}"#;

fn kathmandu() -> Place {
    Place::new(
        Latitude::literal(27.7172),
        Longitude::literal(85.324),
        Altitude::literal(1_300.0),
    )
}

/// Where the Sun neither rises in December nor sets in June.
fn tromso() -> Place {
    Place::new(
        Latitude::literal(69.6492),
        Longitude::literal(18.9553),
        Altitude::literal(10.0),
    )
}

fn builder() -> ContextBuilder {
    Context::builder().ephemeris([Ephemeris::Builtin])
}

fn date(year: i32, month: u8, day: u8) -> CalendarDate {
    CalendarDate::defined(Calendar::Gregorian, year, month, day)
}

/// January and February 2024 at both places.
fn pack() -> SunrisePack {
    builder()
        .build()
        .unwrap()
        .almanac()
        .write_sunrise_pack(
            &[tromso(), kathmandu()],
            &date(2024, 1, 1),
            &date(2024, 2, 29),
        )
        .unwrap()
}

/// Days from before the run to past its end.
fn days(sdk: &Context, place: &Place, hours: i32) -> Envelope<Vec<Panchanga>> {
    sdk.almanac()
        .of(
            &date(2023, 12, 28),
            &date(2024, 3, 5),
            place,
            UtcOffset::literal(hours, 0, 0),
        )
        .unwrap()
}

#[test]
fn a_context_with_a_pack_answers_as_one_without() {
    let computed = builder().build().unwrap();
    let pack = Arc::new(pack());
    let reader = builder().sunrise_pack(Arc::clone(&pack)).build().unwrap();
    // The envelope, whose provenance says who defined the sunrise.
    assert_eq!(
        days(&reader, &kathmandu(), 6),
        days(&computed, &kathmandu(), 6)
    );
    let one = |sdk: &Context| {
        sdk.almanac()
            .day(
                &date(2024, 1, 20),
                &kathmandu(),
                UtcOffset::literal(5, 45, 0),
            )
            .unwrap()
    };
    assert_eq!(one(&reader), one(&computed));
    // A place a little to the east is another's, and is computed.
    let near = Place::new(
        Latitude::literal(27.7172),
        Longitude::literal(85.3241),
        Altitude::literal(1_300.0),
    );
    assert_eq!(days(&reader, &near, 6), days(&computed, &near, 6));

    let held = reader.almanac().sunrise_pack().unwrap();
    assert_eq!((held.places, held.hash), (2, pack.hash()));
    // Two days more at each end than the dates asked for.
    assert_eq!(held.run, Interval::literal(2_460_308.5, 2_460_372.5));
    assert_eq!(reader.fork().almanac().sunrise_pack(), Some(held));
    assert_eq!(
        reader.share().context().almanac().sunrise_pack(),
        Some(held)
    );
}

/// The two packs together, and each day's sunless answer at a place in its
/// polar night, which is an error where the SDK answers one.
#[test]
fn both_packs_and_a_polar_night_answer_as_computed() {
    let computed = builder().build().unwrap();
    let changes = computed
        .almanac()
        .write_change_pack(Interval::literal(2_460_310.5, 2_460_370.5))
        .unwrap();
    let reader = builder()
        .change_pack(Arc::new(changes))
        .sunrise_pack(Arc::new(pack()))
        .build()
        .unwrap();
    assert_eq!(
        days(&reader, &kathmandu(), 6),
        days(&computed, &kathmandu(), 6)
    );
    for (month, day) in [(1, 5), (1, 14), (1, 15), (1, 16), (1, 17), (2, 10)] {
        let one = |sdk: &Context| {
            sdk.almanac()
                .day(
                    &date(2024, month, day),
                    &tromso(),
                    UtcOffset::literal(1, 0, 0),
                )
                .map_err(|error| error.to_string())
        };
        assert_eq!(one(&reader), one(&computed), "{month}-{day}");
    }
}

/// What one more place adds to a year's pack, which is what an app pays for
/// each place it ships (`03-design/sunrise-packs.md` §2 and §5). Read as the
/// difference of two packs, so the header is not counted against a place.
#[test]
fn a_place_and_year_stays_within_its_budget() {
    const BUDGET: usize = 1_024;
    let sdk = builder().build().unwrap();
    let written = |places: &[Place]| {
        sdk.almanac()
            .write_sunrise_pack(places, &date(2026, 1, 1), &date(2026, 12, 31))
            .unwrap()
            .to_bytes()
            .len()
    };
    let janakpur = Place::new(
        Latitude::literal(26.7288),
        Longitude::literal(85.9263),
        Altitude::literal(74.0),
    );
    let added = written(&[kathmandu(), janakpur]) - written(&[kathmandu()]);
    assert!(
        added <= BUDGET,
        "a place and year takes {added} bytes, over its budget of {BUDGET}"
    );
}

#[test]
fn a_signed_pack_is_loaded_and_a_refused_one_changes_nothing() {
    let sdk = builder().build().unwrap();
    let key = SigningKey::from_bytes(&[7; 32]);
    let public = key.verifying_key().to_bytes();
    let bytes = pack().to_bytes();
    let signature = key.sign(&bytes).to_bytes();

    let mut altered = bytes.clone();
    *altered.last_mut().unwrap() ^= 1;
    let refused = sdk
        .almanac()
        .load_sunrise_pack(&altered, &signature, &public)
        .unwrap_err();
    assert_eq!(refused.field(), Some("signature"));
    assert_eq!(sdk.almanac().sunrise_pack(), None);

    let held = sdk
        .almanac()
        .load_sunrise_pack(&bytes, &signature, &public)
        .unwrap();
    assert_eq!(sdk.almanac().sunrise_pack(), Some(held));
}

/// Another convention moves the sunrise; another ayanamsha does not, so its
/// profile shares the pack.
#[test]
fn a_pack_is_of_its_sunrise_and_not_of_its_ayanamsha() {
    let pack = Arc::new(pack());
    let refused = builder()
        .settings_json(
            r#"{"day": {"sunrise": {"kind": "NAMED", "which": "CENTRE_NO_REFRACTION"}}}"#,
        )
        .sunrise_pack(Arc::clone(&pack))
        .build()
        .unwrap_err();
    assert_eq!(refused.field(), Some("sunrise_pack.sky"));

    let reader = builder()
        .settings_json(RAMAN)
        .sunrise_pack(pack)
        .build()
        .unwrap();
    let computed = builder().settings_json(RAMAN).build().unwrap();
    assert_eq!(
        days(&reader, &kathmandu(), 6),
        days(&computed, &kathmandu(), 6)
    );
}

#[test]
fn a_derived_context_keeps_the_pack_only_of_its_own_sunrise() {
    let sdk = builder().sunrise_pack(Arc::new(pack())).build().unwrap();
    let held = sdk.almanac().sunrise_pack();
    assert!(held.is_some());
    let raman = sdk.with_patch_json(RAMAN, None).unwrap();
    assert_eq!(raman.almanac().sunrise_pack(), held);

    let mut patch = SettingsPatch::default();
    patch.day.sunrise = Some(Sunrise::CentreNoRefraction.into());
    let other = sdk.with_patch(&patch, None).unwrap();
    assert_eq!(other.almanac().sunrise_pack(), None);
}
