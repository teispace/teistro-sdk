//! The boundary exercised as a C caller would: contexts with defaults,
//! refusals with their messages, positions through the test provider
//! decoded from the blob, calendars, time, keys and the locale engine,
//! and the handshake and panic guards that keep a wrong caller from
//! corrupting anything.

#![allow(
    unsafe_code,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::float_cmp,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::too_many_lines,
    clippy::print_stdout,
    reason = "tests cross the boundary, fail by panicking, read sizes as C does, \
              walk one scenario each, and say when one is skipped for want of \
              an adapter a checkout does not have"
)]

use core::ffi::{CStr, c_char};
use core::ptr;
use std::ffi::CString;

use teistro_core::Status;
use teistro_core::catalogue::{Calendar, DashaSystem, Era, Graha, Varga};
use teistro_ffi::blob::{TsBlob, ts_blob_free};
use teistro_ffi::calendar::{
    TsCalendarDate, TsResolution, ts_calendar_convert, ts_calendar_fixed_of_jd,
    ts_calendar_from_fixed, ts_calendar_in_era, ts_calendar_is_leap, ts_calendar_jd_of_fixed,
    ts_calendar_month_length, ts_calendar_to_fixed, ts_calendar_weekday,
};
use teistro_ffi::chart::{
    TsChartRequest, TsKakshyaLord, TsSaham, TsSahamStrong, TsSahamWeak, TsSarvaStanding,
    TsVarsheshaChosen, TsYearYoga, ts_chart_found, ts_chart_layout_row,
};
use teistro_ffi::context::{
    TsContext, TsContextOptions, TsEphemeris, TsError, ts_context_check_profile, ts_context_free,
    ts_context_last_error, ts_context_new, ts_context_profile, ts_context_settings_hash,
    ts_context_settings_json, ts_error_free,
};
use teistro_ffi::ephemeris::{ts_ephemeris_call, ts_ephemeris_manifest};
use teistro_ffi::intl::{ts_intl_has, ts_intl_locale, ts_intl_render, ts_intl_set_locale};
use teistro_ffi::key::{ts_key_name, ts_key_parse};
use teistro_ffi::panchanga::{
    TS_PANCHANGA_ECLIPSES, TS_PANCHANGA_GOWRI, TS_PANCHANGA_HOMA_AHUTI, TS_PANCHANGA_LAGNAS,
    TS_PANCHANGA_MARKERS, TS_PANCHANGA_NEPAL_SAMBAT, TS_PANCHANGA_SKY, TS_PANCHANGA_UNCERTAINTY,
    TS_PANCHANGA_VELAS, TS_PANCHANGA_WITHOUT_DAYS, TS_PANCHANGA_YEARS, TsPanchangaRequest,
    ts_panchanga_days,
};
use teistro_ffi::positions::ts_positions;
use teistro_ffi::provider::{
    TsProvider, ts_context_new_with_provider, ts_provider_free, ts_provider_load,
};
use teistro_ffi::schemas;
use teistro_ffi::string::{TsHash, TsStr, TsString, ts_string_free};
use teistro_ffi::time::{
    TsCivilDateTime, TsCivilTime, TsDeltaT, TsDeltaTSource, TsScale, TsTimeConversion, TsZoneEra,
    TsZoneResolution, TsZoneSource, TsZoneSpec, ts_time_civil, ts_time_convert, ts_time_delta_t,
    ts_time_resolve,
};
use teistro_ffi::{TS_CONTEXT_TEST_PROVIDER, TS_ERROR_OWNED, ts_abi_version};
use teistro_idl::blob::{Reader, ScalarValue};
use teistro_port_ephemeris::{Body, Coordinates, Frame, PositionRequestC, TimeScale};

mod common;

use common::{
    Ctx, Record, blank_error, chart_blob, chart_request, lent, owned, read_record, sized,
};

fn date(calendar: Calendar, year: i32, month: u8, day: u8) -> TsCalendarDate {
    sized(
        TsCalendarDate {
            struct_size: 0,
            calendar: calendar.id(),
            era: 0xFFFF,
            year,
            era_year: 0,
            month,
            day,
            resolution: 0,
            computed_month: 0,
            computed_day: 0,
            leap: 0xFF,
            reserved: [0; 2],
        },
        |d, s| d.struct_size = s,
    )
}

fn blank_date() -> TsCalendarDate {
    date(Calendar::Gregorian, 0, 0, 0)
}

/// A varga scheme the settings choose crosses the boundary: Kashinatha's hora
/// (Narasimha Rao 2003) places each graha by its table in the
/// `varga_grahas` section, and a consumer's broken row is refused with its
/// field in the message (`03-design/varga-schemes.md`).
#[test]
fn a_varga_scheme_the_settings_choose_places_the_chart() {
    const KASHINATHA: [[i64; 2]; 12] = [
        [7, 0],
        [1, 6],
        [5, 2],
        [3, 4],
        [4, 3],
        [2, 5],
        [6, 1],
        [0, 7],
        [11, 8],
        [9, 10],
        [10, 9],
        [8, 11],
    ];
    let ctx = Ctx::new(
        TS_CONTEXT_TEST_PROVIDER,
        None,
        Some(r#"{"vargas": {"schemes": {"D2": {"kind": "NAMED", "which": "KASHINATHA"}}}}"#),
        None,
    )
    .unwrap();
    let instants = [2_451_545.0];
    let vargas = [Varga::D2.id()];
    let request = sized(
        TsChartRequest {
            instants: instants.as_ptr(),
            instant_count: instants.len(),
            latitude_deg: 27.7172,
            longitude_deg: 85.324,
            altitude_m: 1400.0,
            utc_offset_seconds: 20_700,
            vargas: vargas.as_ptr(),
            varga_count: vargas.len(),
            ..TsChartRequest::default()
        },
        |r, s| r.struct_size = s,
    );
    let mut blob = TsBlob::empty();
    // SAFETY: a live context, a valid request and a valid slot.
    assert_eq!(
        unsafe { ts_chart_found(ctx.handle, &raw const request, &raw mut blob) },
        Status::Ok,
        "{:?}",
        ctx.last_error()
    );
    // SAFETY: the library wrote `len` bytes.
    let bytes = unsafe { core::slice::from_raw_parts(blob.data, blob.len) }.to_vec();
    // SAFETY: a descriptor the library wrote.
    unsafe { ts_blob_free(&raw mut blob) };
    let schema = schemas::charts();
    let reader = Reader::parse(&bytes, &schema).unwrap();
    let column = |name: &str| -> Vec<i64> {
        reader
            .column("varga_grahas", name)
            .unwrap()
            .iter()
            .map(|cell| cell.as_i64())
            .collect()
    };
    let (rashi, part, sign) = (column("rashi"), column("part"), column("sign"));
    assert_ne!(rashi.len(), 0);
    for ((rashi, part), sign) in rashi.iter().zip(&part).zip(&sign) {
        assert_eq!(*sign, KASHINATHA[*rashi as usize][*part as usize]);
    }
    let broken = r#"{"vargas": {"schemes": {"D9": {"kind": "CUSTOM", "classifier": "ALL",
        "groups": [{"spans": {"spans": "EQUAL"}, "map": {"map": "LISTED", "signs": [0]}}]}}}}"#;
    let (status, message, ..) =
        Ctx::new(TS_CONTEXT_TEST_PROVIDER, None, Some(broken), None).unwrap_err();
    assert_eq!(status, Status::InvalidArg);
    assert!(
        message.contains("vargas.schemes.D9.groups[0].map.signs"),
        "{message}"
    );
}

#[test]
fn a_context_with_every_default_reports_its_settings() {
    assert_eq!(ts_abi_version(), 6);
    let ctx = Ctx::defaults();
    let mut profile = TsStr {
        data: ptr::null(),
        len: 0,
    };
    // SAFETY: a live handle and a valid slot.
    assert_eq!(
        unsafe { ts_context_profile(ctx.handle, &raw mut profile) },
        Status::Ok
    );
    assert_eq!(lent(profile), "parashari-classical");
    let mut json = TsString::empty();
    // SAFETY: a live handle and a valid slot.
    assert_eq!(
        unsafe { ts_context_settings_json(ctx.handle, &raw mut json) },
        Status::Ok
    );
    let json = owned(json);
    assert!(json.starts_with("{\"aspect\":"), "{}", &json[..30]);
    let mut hash = TsHash { bytes: [0; 32] };
    // SAFETY: a live handle and a valid slot.
    assert_eq!(
        unsafe { ts_context_settings_hash(ctx.handle, &raw mut hash) },
        Status::Ok
    );
    assert_eq!(
        hash,
        teistro_core::envelope::Hash::of(json.as_bytes()).into()
    );
    let (status, message, field, hint, detail) = ctx.last_error();
    assert_eq!(
        (status, message.as_str(), field, hint, detail),
        (Status::Ok, "", None, None, None)
    );
}

/// A context built over consumer profiles: one of them is its profile,
/// a document is checked against them through the boundary, and a list
/// that does not read is refused at `options.profiles_json`.
#[test]
fn a_context_over_consumer_profiles_checks_a_document_against_them() {
    let ours = CString::new(
        r#"[{"schema": 1, "id": "house", "version": 1, "extends": "nepali-drik", "mark": "VERIFIED", "patch": {"frame": {"node": "TRUE"}}}]"#,
    )
    .unwrap();
    let profile = CString::new("house").unwrap();
    let options = |profiles: &CString| TsContextOptions {
        struct_size: size_of::<TsContextOptions>() as u32,
        flags: 0,
        profile: profile.as_ptr(),
        settings_json: ptr::null(),
        locale: ptr::null(),
        layouts_json: ptr::null(),
        dashas_json: ptr::null(),
        profiles_json: profiles.as_ptr(),
        ephemeris: 0,
    };
    let mut handle = ptr::null_mut();
    let mut error = blank_error();
    let asked = options(&ours);
    // SAFETY: valid options and slots.
    let status = unsafe {
        ts_context_new(
            &raw const asked,
            ptr::null(),
            ptr::null_mut(),
            &raw mut handle,
            &raw mut error,
        )
    };
    assert_eq!(status, Status::Ok);
    let ctx = Ctx { handle };

    let document = CString::new(
        r#"{"schema": 1, "id": "house.son", "version": 2, "extends": "house", "mark": "VERIFIED"}"#,
    )
    .unwrap();
    let mut out = TsString::empty();
    // SAFETY: a live handle, a NUL-terminated document and a valid slot.
    let checked = unsafe { ts_context_check_profile(ctx.handle, document.as_ptr(), &raw mut out) };
    assert_eq!(checked, Status::Ok);
    let checked: serde_json::Value = serde_json::from_str(&owned(out)).unwrap();
    assert_eq!(
        (&checked["id"], &checked["version"]),
        (&"house.son".into(), &2.into())
    );

    let unknown = CString::new(
        r#"{"schema": 1, "id": "other", "version": 1, "extends": "nowhere", "mark": "VERIFIED"}"#,
    )
    .unwrap();
    let mut out = TsString::empty();
    // SAFETY: as above.
    let refused = unsafe { ts_context_check_profile(ctx.handle, unknown.as_ptr(), &raw mut out) };
    assert_ne!(refused, Status::Ok);
    let (_, _, field, _, _) = ctx.last_error();
    assert!(field.is_some_and(|f| f.starts_with("profile")));

    let broken = CString::new(r#"[{"schema": 1, "id": "house"}]"#).unwrap();
    let asked = options(&broken);
    let mut handle = ptr::null_mut();
    let mut error = blank_error();
    // SAFETY: as above.
    let status = unsafe {
        ts_context_new(
            &raw const asked,
            ptr::null(),
            ptr::null_mut(),
            &raw mut handle,
            &raw mut error,
        )
    };
    assert_ne!(status, Status::Ok);
    let (_, _, field, _, _) = read_record(&error);
    assert!(
        field
            .as_deref()
            .is_some_and(|f| f.starts_with("options.profiles_json")),
        "{field:?}"
    );
    // SAFETY: the record the call wrote.
    unsafe { ts_error_free(&raw mut error) };
}

#[test]
fn a_refused_construction_owns_its_record_and_frees_it_once() {
    let profile = CString::new("nepali-defualt").unwrap();
    let options = TsContextOptions {
        struct_size: size_of::<TsContextOptions>() as u32,
        flags: 0,
        profile: profile.as_ptr(),
        settings_json: ptr::null(),
        locale: ptr::null(),
        layouts_json: ptr::null(),
        dashas_json: ptr::null(),
        profiles_json: ptr::null(),
        ephemeris: 0,
    };
    let new = |out: *mut *mut TsContext, error: *mut TsError| {
        // SAFETY: valid options; the slots are the test's to pass.
        unsafe { ts_context_new(&raw const options, ptr::null(), ptr::null_mut(), out, error) }
    };
    let mut handle = ptr::null_mut();

    // No record asked for: the status alone.
    assert_eq!(new(&raw mut handle, ptr::null_mut()), Status::Unsupported);

    // A record of a size this build does not know is left alone, and the
    // call still says what it refused rather than `SCHEMA_VERSION`.
    let mut stale = blank_error();
    stale.struct_size = 8;
    assert_eq!(new(&raw mut handle, &raw mut stale), Status::Unsupported);
    assert_eq!(
        (stale.status, stale.flags, stale.message),
        (99, 0, ptr::null())
    );

    // The whole refusal, owned.
    let mut error = blank_error();
    assert_eq!(new(&raw mut handle, &raw mut error), Status::Unsupported);
    assert!(handle.is_null(), "no handle is written on failure");
    assert_eq!(error.flags, TS_ERROR_OWNED);
    let (_, _, field, hint, _) = read_record(&error);
    assert_eq!(field.as_deref(), Some("profile"));
    assert!(hint.is_some_and(|h| h.contains("nepali-drik")));

    // Freed, zeroed but for the size, and a second free is a no-op.
    // SAFETY: the record the call wrote.
    unsafe { ts_error_free(&raw mut error) };
    assert_eq!(
        (error.struct_size, error.status, error.flags, error.message),
        (size_of::<TsError>() as u32, 0, 0, ptr::null())
    );
    // SAFETY: as above; the flag is clear now.
    unsafe { ts_error_free(&raw mut error) };
    // SAFETY: null is ignored.
    unsafe { ts_error_free(ptr::null_mut()) };

    // A null slot for the handle is refused, and the record names it.
    let mut error = blank_error();
    assert_eq!(new(ptr::null_mut(), &raw mut error), Status::InvalidArg);
    assert_eq!(read_record(&error).2.as_deref(), Some("out_context"));
    // SAFETY: the record the call wrote.
    unsafe { ts_error_free(&raw mut error) };

    // A lent record is not the caller's to free: freeing it does nothing,
    // and its strings are still the context's.
    let ctx = Ctx::defaults();
    let mut id = 0u32;
    let unknown = CString::new("graha.SUNN").unwrap();
    // SAFETY: a live handle and valid slots.
    let refused = unsafe { ts_key_parse(ctx.handle, unknown.as_ptr(), &raw mut id) };
    assert_eq!(refused, Status::Unsupported);
    let mut lent = blank_error();
    // SAFETY: a live handle and a valid struct with its size set.
    unsafe { ts_context_last_error(ctx.handle, &raw mut lent) };
    let before = read_record(&lent);
    // SAFETY: a lent record; the call must leave it alone.
    unsafe { ts_error_free(&raw mut lent) };
    assert_eq!(read_record(&lent), before);
}

#[test]
fn a_context_refuses_what_it_cannot_build_and_says_why() {
    let (status, message, field, hint, _) =
        Ctx::new(0, Some("vedic-classic"), None, None).unwrap_err();
    assert_eq!(
        (status, message.as_str(), field.as_deref()),
        (
            Status::Unsupported,
            "no shipped profile `vedic-classic`",
            Some("profile")
        )
    );
    assert!(hint.is_some_and(|h| h.contains("parashari-classical")));
    let (status, message, field, ..) =
        Ctx::new(0, None, Some(r#"{"frame": {"zodiacs": "TROPICAL"}}"#), None).unwrap_err();
    assert_eq!(
        (status, field.as_deref()),
        (Status::InvalidArg, Some("settings.frame.zodiacs"))
    );
    assert!(message.contains("unknown field `zodiacs`"), "{message}");
    let (status, _, field, hint, _) = Ctx::new(0, None, None, Some("xx-Latn")).unwrap_err();
    assert_eq!(
        (status, field.as_deref()),
        (Status::Unsupported, Some("locale"))
    );
    assert!(hint.is_some_and(|h| h.contains("ne-Deva-NP")));
    let patched = Ctx::new(
        0,
        Some("nepali-drik"),
        Some(r#"{"frame": {"zodiac": "TROPICAL"}}"#),
        Some("ne-Deva-NP"),
    )
    .unwrap();
    let mut json = TsString::empty();
    // SAFETY: a live handle and a valid slot.
    assert_eq!(
        unsafe { ts_context_settings_json(patched.handle, &raw mut json) },
        Status::Ok
    );
    assert!(owned(json).contains("\"zodiac\":\"TROPICAL\""));
    let mut locale = TsStr {
        data: ptr::null(),
        len: 0,
    };
    // SAFETY: a live handle and a valid slot.
    assert_eq!(
        unsafe { ts_intl_locale(patched.handle, &raw mut locale) },
        Status::Ok
    );
    assert_eq!(lent(locale), "ne-Deva-NP");

    // A wrong struct_size is a schema mismatch, and a null slot is refused.
    let options = TsContextOptions {
        struct_size: 12,
        flags: 0,
        profile: ptr::null(),
        settings_json: ptr::null(),
        locale: ptr::null(),
        layouts_json: ptr::null(),
        dashas_json: ptr::null(),
        profiles_json: ptr::null(),
        ephemeris: TsEphemeris::None as u8,
    };
    let mut handle = ptr::null_mut();
    // SAFETY: valid pointers.
    assert_eq!(
        unsafe {
            ts_context_new(
                &raw const options,
                ptr::null(),
                ptr::null_mut(),
                &raw mut handle,
                ptr::null_mut(),
            )
        },
        Status::SchemaVersion
    );
    // SAFETY: a null slot.
    assert_eq!(
        unsafe {
            ts_context_new(
                ptr::null(),
                ptr::null(),
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            )
        },
        Status::InvalidArg
    );
    // SAFETY: null is ignored.
    unsafe { ts_context_free(ptr::null_mut()) };
}

/// **An engine, loaded rather than linked** (ADR-0029).
///
/// This is the 98% path at the boundary a consumer crosses: no vtable
/// written by hand, no engine compiled into this library — which its
/// licence forbids — but an adapter opened from a file and a real sky
/// computed through it.
///
/// It runs only where the adapter has been built and its data is present,
/// because neither can be assumed of a checkout; where they are, it is
/// the test that the whole seam holds. `TEISTRO_ADAPTER_LIBRARY` names
/// the library, as every binding's plugin test reads it, and
/// `TEISTRO_ADAPTER_ENGINE` the engine it should report. The engine's own
/// operations differ by engine, so one is called only when
/// `TEISTRO_ADAPTER_PROBE` names it: the operation's name, a space, and
/// its arguments as JSON (`tm_delta_t {"jd_ut1": 2451545.0}`, say).
#[test]
fn an_engine_is_loaded_from_a_shared_library_and_computes() {
    let Some(path) = std::env::var_os("TEISTRO_ADAPTER_LIBRARY") else {
        // A checkout has neither the adapter built nor the engine's data,
        // and a test that failed for that would fail for everyone.
        println!(
            "skipped: the adapter is built separately; set TEISTRO_ADAPTER_LIBRARY to its library"
        );
        return;
    };
    let path = CString::new(path.to_string_lossy().as_ref()).unwrap();
    let probe = std::env::var("TEISTRO_ADAPTER_PROBE").ok();
    let probe = probe
        .as_deref()
        .map(|probe| probe.split_once(' ').unwrap_or((probe, "{}")));
    let (manifest, said) = a_loaded_engine_answers(&path, 279.0..=282.0, probe);
    if let Ok(engine) = std::env::var("TEISTRO_ADAPTER_ENGINE") {
        assert!(
            manifest.contains(&format!("\"engine\":\"{engine}\"")),
            "the manifest names another engine than {engine}: {manifest}"
        );
    }
    if let Some(said) = said {
        assert!(!said.is_empty(), "the engine's own operation said nothing");
    }
}

/// A load refused at the boundary leaves no handle and an owned record
/// naming what was wrong: no path, and the adapter's own refusal of its
/// configuration passed through.
#[test]
fn a_refused_load_leaves_no_handle_and_names_the_field() {
    let path = teistro_test_adapter::library().unwrap();
    let path = CString::new(path.to_string_lossy().as_ref()).unwrap();
    let load = |path: *const c_char, config: &CStr| {
        let mut provider: *mut TsProvider = ptr::null_mut();
        let mut error = blank_error();
        // SAFETY: a null or live path, a live configuration and writable slots.
        let status =
            unsafe { ts_provider_load(path, config.as_ptr(), &raw mut provider, &raw mut error) };
        assert!(provider.is_null(), "a refused load handed back a provider");
        let record = read_record(&error);
        // SAFETY: the record the call wrote, freed once.
        unsafe { ts_error_free(&raw mut error) };
        (status, record.2)
    };
    assert_eq!(
        load(ptr::null(), c"{}"),
        (Status::InvalidArg, Some(String::from("path")))
    );
    assert_eq!(
        load(path.as_ptr(), c"{\"data\": \"/nowhere\"}"),
        (Status::InvalidArg, Some(String::from("path")))
    );
}

/// The same seam over the in-repo test adapter, so it runs on every push
/// and not only where an engine was built: a real shared library opened
/// by path, a context over it, and its own operation called by name.
#[test]
fn the_test_adapter_is_loaded_and_answers_by_name() {
    let path = teistro_test_adapter::library().unwrap();
    let path = CString::new(path.to_string_lossy().as_ref()).unwrap();
    // The analytic model's Sun, not the sky's: the adapter must give
    // exactly what the provider gives in process.
    let jds = [2_451_545.0];
    let request = teistro_port_ephemeris::PositionRequest::new(
        &jds,
        TimeScale::Tt,
        &[Body::Sun],
        Frame::CANONICAL,
    );
    let sun = teistro_port_ephemeris::EphemerisProvider::positions(
        &teistro_port_ephemeris::TestProvider::new(),
        &request,
    )
    .unwrap()
    .at(0, 0)
    .unwrap()
    .lon;
    let (manifest, said) =
        a_loaded_engine_answers(&path, sun..=sun, Some(("tp_sum", r#"{"values": [1, 2]}"#)));
    assert!(manifest.contains("tp_echo"), "{manifest}");
    let said = said.unwrap_or_default();
    assert!(said.contains("\"total\":3.0"), "{said}");
}

/// Loads the adapter at `path`, founds a context on it and frees the
/// handle first, computes the Sun at J2000 through it, and calls the
/// engine's own operation by name when `call` names one: the whole seam at
/// the boundary. The manifest and the answer come back for the caller's
/// own assertions.
fn a_loaded_engine_answers(
    path: &CStr,
    sun_at_j2000: core::ops::RangeInclusive<f64>,
    call: Option<(&str, &str)>,
) -> (String, Option<String>) {
    let mut provider: *mut TsProvider = ptr::null_mut();
    let mut error = blank_error();
    // SAFETY: a live path and writable slots.
    let status = unsafe {
        ts_provider_load(
            path.as_ptr(),
            ptr::null(),
            &raw mut provider,
            &raw mut error,
        )
    };
    assert_eq!(
        status,
        Status::Ok,
        "loading the adapter: {:?}",
        read_record(&error)
    );

    let mut context: *mut TsContext = ptr::null_mut();
    // SAFETY: a live handle and writable slots.
    let status = unsafe {
        ts_context_new_with_provider(ptr::null(), provider, &raw mut context, ptr::null_mut())
    };
    assert_eq!(status, Status::Ok, "a context over the loaded engine");

    // Freed **first**, on purpose: the context holds its own reference,
    // so the library must still be there for the call below. An ordering
    // that mattered would be a footgun in every binding.
    // SAFETY: a handle from `ts_provider_load`, freed once.
    unsafe { ts_provider_free(provider) };

    let jds = [2_451_545.0];
    let bodies = [Body::Sun.id()];
    let frame = Frame::CANONICAL;
    let request = sized(
        PositionRequestC {
            struct_size: 0,
            scale: TimeScale::Tt.id(),
            frame_bits: frame.to_bits(),
            speeds: 1,
            has_observer: 0,
            sweep: 0,
            reserved: [0; 1],
            observer: teistro_port_ephemeris::vtable::ObserverC::default(),
            jds: jds.as_ptr(),
            jd_count: jds.len(),
            bodies: bodies.as_ptr(),
            body_count: bodies.len(),
            conventions: teistro_port_ephemeris::vtable::ConventionsC::default(),
        },
        |r, s| r.struct_size = s,
    );
    let mut blob = TsBlob::empty();
    // SAFETY: a live context, a valid request and a valid slot.
    assert_eq!(
        unsafe { ts_positions(context, &raw const request, &raw mut blob) },
        Status::Ok,
        "the loaded engine answered"
    );
    // SAFETY: the library wrote `len` bytes.
    let bytes = unsafe { core::slice::from_raw_parts(blob.data, blob.len) }.to_vec();
    // SAFETY: a descriptor the library wrote.
    unsafe { ts_blob_free(&raw mut blob) };
    let schema = schemas::positions();
    let reader = Reader::parse(&bytes, &schema).unwrap();
    let sun = reader.column("cells", "lon").unwrap()[0].as_f64();
    assert!(
        sun_at_j2000.contains(&sun),
        "the engine put the Sun at {sun} degrees at J2000"
    );
    // **The whole chain**: a consumer's binding, this library, an adapter
    // loaded from a file, and the engine's own function reached by name
    // (ADR-0030). Nothing of the engine is compiled into this library,
    // and none of the names below appear in it.
    let mut json = TsString::empty();
    // SAFETY: a live context and a writable slot.
    assert_eq!(
        unsafe { ts_ephemeris_manifest(context, &raw mut json) },
        Status::Ok,
        "a loaded engine describes itself"
    );
    // SAFETY: the library wrote `len` bytes.
    let manifest = unsafe { core::slice::from_raw_parts(json.data, json.len) }.to_vec();
    // SAFETY: a descriptor the library wrote.
    unsafe { ts_string_free(&raw mut json) };
    let manifest = String::from_utf8(manifest).expect("the manifest is text");
    let Some((function, arguments)) = call else {
        // SAFETY: a live context, freed once.
        unsafe { ts_context_free(context) };
        return (manifest, None);
    };
    assert!(
        manifest.contains(function),
        "the manifest lists what can be called"
    );

    let name = CString::new(function).unwrap();
    let arguments = CString::new(arguments).unwrap();
    let mut answer = TsString::empty();
    // SAFETY: a live context, live strings and a writable slot.
    assert_eq!(
        unsafe { ts_ephemeris_call(context, name.as_ptr(), arguments.as_ptr(), &raw mut answer,) },
        Status::Ok,
        "and answers when called by name"
    );
    // SAFETY: the library wrote `len` bytes.
    let said = unsafe { core::slice::from_raw_parts(answer.data, answer.len) }.to_vec();
    // SAFETY: a descriptor the library wrote.
    unsafe { ts_string_free(&raw mut answer) };
    let said = String::from_utf8(said).expect("the answer is text");

    // SAFETY: a live context, freed once.
    unsafe { ts_context_free(context) };
    (manifest, Some(said))
}

/// **Phase 3's promise at the boundary a consumer actually crosses.**
///
/// Every other test here computes with the test provider, whose positions
/// are not astronomy. This one names the SDK's own ephemeris and gets a
/// real sky: no vtable, no files, no network, no second library. It is
/// the whole of what "a chart computes with nothing but the SDK
/// installed" means for a caller outside Rust (ADR-0008, ADR-0028).
///
/// It asserts places and not accuracy — accuracy is measured against an
/// engine in `03-design/completion-measured.md` — so what it checks is
/// what a boundary test can: the Sun is where the Sun is at J2000, it
/// moves about a degree a day, and the provenance names the built-in
/// rather than whatever was bound last.
#[cfg(feature = "builtin-ephemeris")]
#[test]
fn the_built_in_ephemeris_computes_a_real_sky_across_the_boundary() {
    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    let jds = [2_451_545.0, 2_451_546.0];
    let bodies = [Body::Sun.id()];
    let frame = Frame::CANONICAL;
    let request = sized(
        PositionRequestC {
            struct_size: 0,
            scale: TimeScale::Tt.id(),
            frame_bits: frame.to_bits(),
            speeds: 1,
            has_observer: 0,
            sweep: 0,
            reserved: [0; 1],
            observer: teistro_port_ephemeris::vtable::ObserverC::default(),
            jds: jds.as_ptr(),
            jd_count: jds.len(),
            bodies: bodies.as_ptr(),
            body_count: bodies.len(),
            conventions: teistro_port_ephemeris::vtable::ConventionsC::default(),
        },
        |r, s| r.struct_size = s,
    );
    let mut blob = TsBlob::empty();
    // SAFETY: a live handle, a valid request and a valid slot.
    assert_eq!(
        unsafe { ts_positions(ctx.handle, &raw const request, &raw mut blob) },
        Status::Ok,
        "the built-in answers where no provider was bound"
    );
    // SAFETY: the library wrote `len` bytes.
    let bytes = unsafe { core::slice::from_raw_parts(blob.data, blob.len) }.to_vec();
    // SAFETY: a descriptor the library wrote.
    unsafe { ts_blob_free(&raw mut blob) };
    let schema = schemas::positions();
    let reader = Reader::parse(&bytes, &schema).unwrap();
    let lon = reader.column("cells", "lon").unwrap();
    let speed = reader.column("cells", "lon_speed").unwrap();
    assert_eq!(reader.count("cells"), Some(2));
    assert!(
        reader
            .column("cells", "status")
            .unwrap()
            .iter()
            .all(|s| s.as_i64() == 0),
        "every cell computed"
    );
    // The Sun's apparent tropical longitude at J2000.0 is 280.4 degrees,
    // a figure any almanac carries; a degree of room is far tighter than
    // anything that could pass by accident and far looser than the
    // arcseconds the accuracy document measures.
    let sun = lon[0].as_f64();
    assert!(
        (279.0..282.0).contains(&sun),
        "the Sun is at {sun} degrees at J2000, which is not where the Sun is"
    );
    // And it moves the way the Sun moves.
    let daily = speed[0].as_f64();
    assert!(
        (0.9..1.1).contains(&daily),
        "the Sun moves {daily} degrees a day, which is not a year"
    );
    let moved = lon[1].as_f64() - sun;
    assert!(
        (0.9..1.1).contains(&moved),
        "a day later it has moved {moved} degrees"
    );
}

#[test]
fn positions_come_back_as_a_blob_with_steps_and_provenance() {
    let ctx = Ctx::new(TS_CONTEXT_TEST_PROVIDER, None, None, None).unwrap();
    let jds = [2_451_545.0, 2_451_546.0];
    let bodies = [Body::Sun.id(), Body::Moon.id()];
    let frame = Frame::CANONICAL.with_coordinates(Coordinates::Equatorial);
    let request = sized(
        PositionRequestC {
            struct_size: 0,
            scale: TimeScale::Ut1.id(),
            frame_bits: frame.to_bits(),
            speeds: 1,
            has_observer: 0,
            sweep: 0,
            reserved: [0; 1],
            observer: teistro_port_ephemeris::vtable::ObserverC::default(),
            jds: jds.as_ptr(),
            jd_count: jds.len(),
            bodies: bodies.as_ptr(),
            body_count: bodies.len(),
            conventions: teistro_port_ephemeris::vtable::ConventionsC::default(),
        },
        |r, s| r.struct_size = s,
    );
    let mut blob = TsBlob::empty();
    // SAFETY: a live handle, a valid request and a valid slot.
    assert_eq!(
        unsafe { ts_positions(ctx.handle, &raw const request, &raw mut blob) },
        Status::Ok
    );
    // SAFETY: the library wrote `len` bytes.
    let bytes = unsafe { core::slice::from_raw_parts(blob.data, blob.len) }.to_vec();
    // SAFETY: a descriptor the library wrote.
    unsafe { ts_blob_free(&raw mut blob) };
    let schema = schemas::positions();
    let reader = Reader::parse(&bytes, &schema).unwrap();
    let summary = reader.fixed("summary").unwrap();
    assert_eq!(summary[0].as_i64() as u32, frame.to_bits());
    assert_eq!(
        (
            summary[1].as_i64(),
            summary[2].as_i64(),
            summary[3].as_i64()
        ),
        (2, 2, 0)
    );
    assert_eq!(reader.count("cells"), Some(4));
    let lon = reader.column("cells", "lon").unwrap();
    assert!(lon.iter().all(|v| (0.0..360.0).contains(&v.as_f64())));
    assert!(
        reader
            .column("cells", "status")
            .unwrap()
            .iter()
            .all(|s| s.as_i64() == 0)
    );
    assert_eq!(
        reader
            .column("bodies", "body")
            .unwrap()
            .iter()
            .map(|b| b.as_i64())
            .collect::<Vec<_>>(),
        [0, 1]
    );
    assert_eq!(
        reader.column("instants", "jd").unwrap()[1].as_f64(),
        2_451_546.0
    );
    let steps = reader.text("steps").unwrap();
    assert!(
        steps.contains("\"name\":\"obliquity\"") && steps.contains("\"SDK\""),
        "{steps}"
    );
    let provenance: serde_json::Value =
        serde_json::from_str(reader.text("provenance_json").unwrap()).unwrap();
    assert_eq!(provenance["calculation_version"], 3);
    assert_eq!(provenance["profile"], "parashari-classical");
    assert_eq!(provenance["settings_hash"].as_str().unwrap().len(), 64);
    assert_eq!(provenance["provider"]["frame"], frame.key());
    assert_eq!(provenance["time"]["delta_t_model"], "TABLE_THEN_MODEL");

    // The same request again gives the same bytes: the blob is deterministic.
    let mut again = TsBlob::empty();
    // SAFETY: as above.
    assert_eq!(
        unsafe { ts_positions(ctx.handle, &raw const request, &raw mut again) },
        Status::Ok
    );
    // SAFETY: the library wrote `len` bytes.
    assert_eq!(
        unsafe { core::slice::from_raw_parts(again.data, again.len) },
        &bytes[..]
    );
    // SAFETY: a descriptor the library wrote.
    unsafe { ts_blob_free(&raw mut again) };

    // Without an ephemeris the call is a missing capability naming the field.
    let bare = Ctx::defaults();
    // SAFETY: as above.
    assert_eq!(
        unsafe { ts_positions(bare.handle, &raw const request, &raw mut blob) },
        Status::Capability
    );
    let (status, message, field, hint, _) = bare.last_error();
    assert_eq!(
        (status, field.as_deref()),
        (Status::Capability, Some("ephemeris"))
    );
    // The field and the hint name the option a consumer sets, in whatever
    // language they are in -- not `ts_context_new` and not the flag,
    // which is what this message used to say to a Node caller who has
    // neither.
    assert!(message.contains("has no ephemeris"), "{message}");
    let hint = hint.expect("the refusal hints at what to pass");
    assert!(
        hint.contains("`BUILTIN`") && hint.contains("descriptor"),
        "{hint}"
    );
    // A request with a wrong size, and a null request.
    let mut wrong = request;
    wrong.struct_size = 4;
    // SAFETY: as above.
    assert_eq!(
        unsafe { ts_positions(ctx.handle, &raw const wrong, &raw mut blob) },
        Status::InvalidArg
    );
    // SAFETY: as above.
    assert_eq!(
        unsafe { ts_positions(ctx.handle, ptr::null(), &raw mut blob) },
        Status::InvalidArg
    );
}

/// SR-96: 15 January 2026 was Magh 1, 2082 BS, the first day of Kirati
/// Sambat 5086 (*Kantipur*); the day before closed 5085; the context's
/// `calendars.kirat_yele` chooses the epoch, and an era the calendar
/// cannot give is refused by its field.
#[test]
fn a_bikram_sambat_date_is_viewed_in_the_kirat_yele_sambat() {
    let in_era = |ctx: &Ctx, date: &TsCalendarDate, era: Era| {
        let mut out = blank_date();
        // SAFETY: a live handle and valid pointers.
        let status =
            unsafe { ts_calendar_in_era(ctx.handle, &raw const *date, era.id(), &raw mut out) };
        (status, out)
    };
    let to_bs = |ctx: &Ctx, year: i32, month: u8, day: u8| {
        let gregorian = date(Calendar::Gregorian, year, month, day);
        let mut bs = blank_date();
        // SAFETY: a live handle and valid pointers.
        let status = unsafe {
            ts_calendar_convert(
                ctx.handle,
                &raw const gregorian,
                Calendar::BikramSambat.id(),
                &raw mut bs,
            )
        };
        assert_eq!(status, Status::Ok);
        bs
    };
    let ctx = Ctx::defaults();
    let magh = to_bs(&ctx, 2026, 1, 15);
    assert_eq!((magh.year, magh.month, magh.day), (2082, 10, 1));
    let (status, yele) = in_era(&ctx, &magh, Era::KiratYele);
    assert_eq!(status, Status::Ok);
    assert_eq!((yele.era, yele.era_year), (Era::KiratYele.id(), 5086));
    assert_eq!(
        (yele.calendar, yele.year, yele.month, yele.day),
        (Calendar::BikramSambat.id(), 2082, 10, 1)
    );
    let (_, eve) = in_era(&ctx, &to_bs(&ctx, 2026, 1, 14), Era::KiratYele);
    assert_eq!(eve.era_year, 5085);
    // The calendar's own era is its own reading.
    let (status, vikrama) = in_era(&ctx, &magh, Era::Vikrama);
    assert_eq!(
        (status, vikrama.era, vikrama.era_year),
        (Status::Ok, Era::Vikrama.id(), 2082)
    );

    let regmi = Ctx::new(
        0,
        None,
        Some(r#"{"calendars": {"kirat_yele": "YALAMBAR"}}"#),
        None,
    )
    .expect("Regmi's epoch");
    let (_, yalambar) = in_era(&regmi, &magh, Era::KiratYele);
    assert_eq!(yalambar.era_year, 3805);

    let (status, _) = in_era(&ctx, &magh, Era::Hijri);
    assert_eq!(status, Status::Unsupported);
    let (_, _, field, hint, _) = ctx.last_error();
    assert_eq!(field.as_deref(), Some("era"));
    assert!(hint.is_some_and(|hint| hint.contains("era.KIRAT_YELE")));
    // A Gregorian date gives no Yele year.
    let (status, _) = in_era(
        &ctx,
        &date(Calendar::Gregorian, 2026, 1, 15),
        Era::KiratYele,
    );
    assert_eq!(status, Status::Unsupported);
    // An era id the catalogue does not have.
    let mut out = blank_date();
    // SAFETY: as above.
    let status = unsafe { ts_calendar_in_era(ctx.handle, &raw const magh, 0xFFFE, &raw mut out) };
    assert_eq!(status, Status::Unsupported);
    assert_eq!(ctx.last_error().2.as_deref(), Some("era"));
}

#[test]
fn calendars_convert_through_the_fixed_day_with_eras_and_resolutions() {
    let ctx = Ctx::defaults();
    let gregorian = date(Calendar::Gregorian, 2015, 4, 14);
    let mut fixed = 0i64;
    // SAFETY: a live handle and valid pointers.
    assert_eq!(
        unsafe { ts_calendar_to_fixed(ctx.handle, &raw const gregorian, &raw mut fixed) },
        Status::Ok
    );
    let mut bs = blank_date();
    // SAFETY: as above.
    assert_eq!(
        unsafe {
            ts_calendar_convert(
                ctx.handle,
                &raw const gregorian,
                Calendar::BikramSambat.id(),
                &raw mut bs,
            )
        },
        Status::Ok
    );
    assert_eq!((bs.year, bs.month, bs.day), (2072, 1, 1));
    assert_eq!(bs.era, Era::Vikrama.id());
    assert_eq!(bs.era_year, 2072);
    assert_eq!(bs.resolution, TsResolution::Tabular as u8);
    let mut back = blank_date();
    // SAFETY: as above.
    assert_eq!(
        unsafe {
            ts_calendar_from_fixed(ctx.handle, Calendar::Gregorian.id(), fixed, &raw mut back)
        },
        Status::Ok
    );
    assert_eq!(
        (back.year, back.month, back.day, back.resolution),
        (2015, 4, 14, TsResolution::Defined as u8)
    );
    assert_eq!(back.era, Era::CommonEra.id());
    let mut weekday = 0u8;
    // SAFETY: as above.
    assert_eq!(
        unsafe { ts_calendar_weekday(ctx.handle, &raw const gregorian, &raw mut weekday) },
        Status::Ok
    );
    assert_eq!(weekday, 2, "a Tuesday");
    let (mut length, mut leap) = (0u8, 0u8);
    // SAFETY: as above.
    unsafe {
        assert_eq!(
            ts_calendar_month_length(
                ctx.handle,
                Calendar::Gregorian.id(),
                2024,
                2,
                &raw mut length
            ),
            Status::Ok
        );
        assert_eq!(
            ts_calendar_is_leap(ctx.handle, Calendar::Gregorian.id(), 2024, &raw mut leap),
            Status::Ok
        );
    }
    assert_eq!((length, leap), (29, 1));
    assert_eq!(ts_calendar_jd_of_fixed(fixed), 2_457_126.5);
    let mut fraction = 0.0;
    // SAFETY: a valid slot.
    assert_eq!(
        unsafe { ts_calendar_fixed_of_jd(2_457_126.75, &raw mut fraction) },
        fixed
    );
    assert_eq!(fraction, 0.25);
    // SAFETY: null is allowed.
    assert_eq!(
        unsafe { ts_calendar_fixed_of_jd(2_457_126.75, ptr::null_mut()) },
        fixed
    );

    let nonexistent = date(Calendar::Gregorian, 2023, 2, 29);
    // SAFETY: as above.
    assert_eq!(
        unsafe { ts_calendar_to_fixed(ctx.handle, &raw const nonexistent, &raw mut fixed) },
        Status::InvalidArg
    );
    let (_, message, _, _, detail) = ctx.last_error();
    assert_eq!(detail.as_deref(), Some("NONEXISTENT_DATE"), "{message}");
    // SAFETY: as above.
    assert_eq!(
        unsafe { ts_calendar_from_fixed(ctx.handle, 999, fixed, &raw mut back) },
        Status::Unsupported
    );
    let (_, _, field, hint, detail) = ctx.last_error();
    assert_eq!(
        (field.as_deref(), detail.as_deref()),
        (Some("calendar"), Some("UNKNOWN_KEY"))
    );
    assert!(hint.unwrap().contains("GREGORIAN=0"));
    // SAFETY: as above.
    assert_eq!(
        unsafe {
            ts_calendar_from_fixed(
                ctx.handle,
                Calendar::IndianLunisolar.id(),
                fixed,
                &raw mut back,
            )
        },
        Status::Unsupported
    );
    let mut small = gregorian;
    small.struct_size = 8;
    // SAFETY: as above.
    assert_eq!(
        unsafe { ts_calendar_to_fixed(ctx.handle, &raw const small, &raw mut fixed) },
        Status::SchemaVersion
    );
}

fn kathmandu() -> (TsZoneSpec, CString) {
    let name = CString::new("Asia/Kathmandu").unwrap();
    let spec = sized(
        TsZoneSpec {
            zone: name.as_ptr(),
            ..TsZoneSpec::default()
        },
        |z, s| z.struct_size = s,
    );
    (spec, name)
}

fn civil(year: i32, month: u8, day: u8, hour: u8, minute: u8) -> TsCivilDateTime {
    sized(
        TsCivilDateTime {
            struct_size: 0,
            reserved: 0,
            date: date(Calendar::Gregorian, year, month, day),
            time: sized(
                TsCivilTime {
                    struct_size: 0,
                    hour,
                    minute,
                    second: 0,
                    has_time: 1,
                    nanos: 0,
                },
                |t, s| t.struct_size = s,
            ),
        },
        |c, s| c.struct_size = s,
    )
}

fn blank_resolution() -> TsZoneResolution {
    sized(
        TsZoneResolution {
            struct_size: 0,
            offset_seconds: 0,
            dst_shift_seconds: 0,
            warnings: 0,
            instant_jd_utc: 0.0,
            tzdb_version: ptr::null(),
            abbreviation: ptr::null(),
            source: 0,
            era: 0,
            dst: 0,
            chosen: 0,
            time_known: 0,
            reserved: [0; 3],
        },
        |r, s| r.struct_size = s,
    )
}

#[test]
fn a_nepali_birth_time_resolves_with_replay_metadata_and_converts_between_scales() {
    let ctx = Ctx::defaults();
    let (zone, _name) = kathmandu();
    let birth = civil(1986, 1, 1, 0, 20);
    let mut resolution = blank_resolution();
    // SAFETY: a live handle and valid pointers.
    assert_eq!(
        unsafe {
            ts_time_resolve(
                ctx.handle,
                &raw const birth,
                &raw const zone,
                &raw mut resolution,
            )
        },
        Status::Ok
    );
    assert!((resolution.instant_jd_utc - 2_446_431.274_305_6).abs() < 1e-6);
    assert_eq!(resolution.offset_seconds, 20_700);
    assert_eq!(
        (
            resolution.source,
            resolution.era,
            resolution.dst,
            resolution.time_known
        ),
        (TsZoneSource::Iana as u8, TsZoneEra::Current as u8, 0, 1)
    );
    assert_eq!(resolution.warnings, 0);
    // SAFETY: lent strings.
    let version = unsafe { CStr::from_ptr(resolution.tzdb_version) }
        .to_str()
        .unwrap();
    assert!(version.starts_with("20"), "{version}");
    assert!(!resolution.abbreviation.is_null());

    let mut civil_back = civil(0, 1, 1, 0, 0);
    let mut again = blank_resolution();
    // SAFETY: as above.
    assert_eq!(
        unsafe {
            ts_time_civil(
                ctx.handle,
                resolution.instant_jd_utc,
                &raw const zone,
                Calendar::Gregorian.id(),
                &raw mut civil_back,
                &raw mut again,
            )
        },
        Status::Ok
    );
    assert_eq!(
        (
            civil_back.date.year,
            civil_back.date.month,
            civil_back.date.day
        ),
        (1986, 1, 1)
    );
    assert_eq!(
        (
            civil_back.time.hour,
            civil_back.time.minute,
            civil_back.time.has_time
        ),
        (0, 20, 1)
    );
    assert_eq!(again.offset_seconds, 20_700);

    // `Asia/Katmandu` is a link the database keeps; a misspelling beyond it
    // is refused with the nearest names as the hint.
    let unknown = CString::new("Asia/Kathmandou").unwrap();
    let bad = sized(
        TsZoneSpec {
            zone: unknown.as_ptr(),
            ..TsZoneSpec::default()
        },
        |z, s| z.struct_size = s,
    );
    // SAFETY: as above.
    let status = unsafe {
        ts_time_resolve(
            ctx.handle,
            &raw const birth,
            &raw const bad,
            &raw mut resolution,
        )
    };
    assert_ne!(status, Status::Ok);
    let (_, message, _, hint, _) = ctx.last_error();
    assert!(
        hint.unwrap_or_default().contains("Asia/Kathmandu") || message.contains("Asia/Kathmandu"),
        "{message}"
    );
    let nameless = sized(TsZoneSpec::default(), |z, s| z.struct_size = s);
    // SAFETY: as above.
    assert_eq!(
        unsafe {
            ts_time_resolve(
                ctx.handle,
                &raw const birth,
                &raw const nameless,
                &raw mut resolution,
            )
        },
        Status::InvalidArg
    );
    assert_eq!(ctx.last_error().2.as_deref(), Some("zone.zone"));

    let mut conversion = sized(
        TsTimeConversion {
            struct_size: 0,
            from: 0,
            to: 0,
            delta_t_source: 0,
            proleptic_utc: 0,
            has_uncertainty: 0,
            reserved: 0,
            jd: 0.0,
            delta_t_seconds: 0.0,
            uncertainty_seconds: 0.0,
            dut1_seconds: 0.0,
            delta_t_model: ptr::null(),
        },
        |c, s| c.struct_size = s,
    );
    // SAFETY: as above.
    assert_eq!(
        unsafe {
            ts_time_convert(
                ctx.handle,
                2_451_544.5,
                TsScale::Utc as u32,
                TsScale::Tt as u32,
                &raw mut conversion,
            )
        },
        Status::Ok
    );
    assert!((conversion.delta_t_seconds - 64.184).abs() < 1e-9);
    assert!((conversion.jd - (2_451_544.5 + 64.184 / 86_400.0)).abs() < 1e-12);
    assert_eq!(conversion.delta_t_source, TsDeltaTSource::LeapSeconds as u8);
    // SAFETY: lent string.
    assert_eq!(
        unsafe { CStr::from_ptr(conversion.delta_t_model) }
            .to_str()
            .unwrap(),
        "TABLE_THEN_MODEL"
    );
    // SAFETY: as above.
    assert_eq!(
        unsafe {
            ts_time_convert(
                ctx.handle,
                conversion.jd,
                TsScale::Tt as u32,
                TsScale::Utc as u32,
                &raw mut conversion,
            )
        },
        Status::Ok
    );
    assert!((conversion.jd - 2_451_544.5).abs() < 1e-9);
    // SAFETY: as above.
    assert_eq!(
        unsafe { ts_time_convert(ctx.handle, 2_451_544.5, 7, 1, &raw mut conversion) },
        Status::InvalidArg
    );
    assert_eq!(ctx.last_error().2.as_deref(), Some("from"));

    let mut delta = sized(
        TsDeltaT {
            struct_size: 0,
            source: 0,
            has_uncertainty: 0,
            reserved: [0; 2],
            seconds: 0.0,
            uncertainty_seconds: 0.0,
            model: ptr::null(),
        },
        |d, s| d.struct_size = s,
    );
    // SAFETY: as above.
    assert_eq!(
        unsafe { ts_time_delta_t(ctx.handle, 2_451_544.5, &raw mut delta) },
        Status::Ok
    );
    assert!((delta.seconds - 63.83).abs() < 0.02);
    assert_eq!(delta.source, TsDeltaTSource::Table as u8);
    // SAFETY: as above.
    assert_eq!(
        unsafe { ts_time_delta_t(ctx.handle, f64::NAN, &raw mut delta) },
        Status::InvalidArg
    );
}

/// What one crossing of `ts_intl_render` carried back.
struct Render {
    text: String,
    from: String,
    warnings: Vec<String>,
    fallback: bool,
    /// The `parts` section as it crossed: `[]` when the message has no
    /// markup, which is the boundary's own rule.
    parts: String,
}

fn render(ctx: &Ctx, key: &str, params: Option<&str>) -> Render {
    let key = CString::new(key).unwrap();
    let params = params.map(|p| CString::new(p).unwrap());
    let mut blob = TsBlob::empty();
    // SAFETY: a live handle and valid pointers.
    let status = unsafe {
        ts_intl_render(
            ctx.handle,
            key.as_ptr(),
            params.as_ref().map_or(ptr::null(), |p| p.as_ptr()),
            &raw mut blob,
        )
    };
    assert_eq!(status, Status::Ok, "{:?}", ctx.last_error());
    // SAFETY: the library wrote `len` bytes.
    let bytes = unsafe { core::slice::from_raw_parts(blob.data, blob.len) }.to_vec();
    // SAFETY: a descriptor the library wrote.
    unsafe { ts_blob_free(&raw mut blob) };
    let schema = schemas::intl_render();
    let reader = Reader::parse(&bytes, &schema).unwrap();
    let flags = reader.fixed("flags").unwrap();
    let warnings: Vec<String> = serde_json::from_str(reader.text("warnings").unwrap()).unwrap();
    assert_eq!(flags[2].as_i64() as usize, warnings.len());
    Render {
        text: reader.text("text").unwrap().to_string(),
        from: reader.text("resolved_from").unwrap().to_string(),
        warnings,
        fallback: flags[0].as_i64() == 1,
        parts: reader.text("parts").unwrap().to_string(),
    }
}

/// A message's **markup** crosses, or a rich renderer cannot exist.
///
/// `sdk.reason.lordship` is the corpus's most-said reason and one of the
/// two shipped messages that carry `{#b}`. Every binding builds its
/// renderer on these bytes, so the shape is asserted whole rather than
/// probed: a reader in another language has nothing else to go on.
#[test]
fn a_rich_message_carries_its_parts_across_and_a_plain_one_carries_none() {
    let ctx = Ctx::new(0, None, None, Some("en-Latn")).unwrap();
    let rich = render(
        &ctx,
        "sdk.reason.lordship",
        Some(r#"{"graha": {"$entity": "graha.JUPITER"}, "bhava": 5}"#),
    );
    assert!(rich.warnings.is_empty(), "{:?}", rich.warnings);
    assert_eq!(rich.text, "Jupiter rules house 5");
    assert_eq!(
        rich.parts,
        r#"[{"type":"markup","kind":"open","name":"b","options":{}},{"type":"text","value":"Jupiter"},{"type":"markup","kind":"close","name":"b","options":{}},{"type":"text","value":" rules house 5"}]"#
    );
    // The text parts joined are the text, so a renderer that knows no
    // tag can drop every markup part and lose nothing.
    let parts: Vec<serde_json::Value> = serde_json::from_str(&rich.parts).unwrap();
    let joined: String = parts
        .iter()
        .filter(|part| part["type"] == "text")
        .map(|part| part["value"].as_str().unwrap())
        .collect();
    assert_eq!(joined, rich.text);

    // A message with no markup sends none: the parts would be the text
    // written a second time, and every binding makes the one text part
    // for itself.
    let plain = render(
        &ctx,
        "sdk.reason.grahaInBhava",
        Some(r#"{"graha": {"$entity": "graha.JUPITER"}, "bhava": 7}"#),
    );
    assert_eq!(plain.parts, "[]");
    assert!(!plain.text.is_empty(), "`plain.text` is empty");
}

#[test]
fn the_locale_engine_renders_typed_parameters_in_nepali() {
    let ctx = Ctx::new(0, None, None, Some("ne-Deva-NP")).unwrap();
    let said = render(
        &ctx,
        "sdk.reason.grahaInBhava",
        Some(r#"{"graha": {"$entity": "graha.JUPITER"}, "bhava": 7}"#),
    );
    assert!(said.warnings.is_empty(), "{:?}", said.warnings);
    assert_eq!(said.from, "ne-Deva-NP");
    assert!(said.text.contains('७'), "{}", said.text);
    assert!(!said.fallback);
    assert!(
        !render(&ctx, "sdk.reason.grahaInBhava", None)
            .warnings
            .is_empty(),
        "`render(&ctx, \"sdk.reason.grahaInBhava\", None).warnings` is empty"
    );
    let said = render(&ctx, "sdk.nope.missing", None);
    assert!(
        said.from.is_empty() && !said.warnings.is_empty(),
        "{}",
        said.text
    );

    let mut has = 9u8;
    let key = CString::new("sdk.reason.grahaInBhava").unwrap();
    // SAFETY: as above.
    assert_eq!(
        unsafe { ts_intl_has(ctx.handle, key.as_ptr(), &raw mut has) },
        Status::Ok
    );
    assert_eq!(has, 1);
    let en = CString::new("en-Latn").unwrap();
    // SAFETY: as above.
    assert_eq!(
        unsafe { ts_intl_set_locale(ctx.handle, en.as_ptr()) },
        Status::Ok
    );
    let said = render(
        &ctx,
        "sdk.reason.grahaInBhava",
        Some(r#"{"graha": {"$entity": "graha.JUPITER"}, "bhava": 7}"#),
    );
    assert_eq!(said.from, "en-Latn");
    assert!(said.text.contains("Jupiter"), "{}", said.text);
    let bad = CString::new("fr-Latn").unwrap();
    // SAFETY: as above.
    assert_eq!(
        unsafe { ts_intl_set_locale(ctx.handle, bad.as_ptr()) },
        Status::Unsupported
    );
    assert!(ctx.last_error().3.unwrap().contains("sa-Deva"));
    let key = CString::new("sdk.reason.grahaInBhava").unwrap();
    let params = CString::new("[1]").unwrap();
    let mut blob = TsBlob::empty();
    // SAFETY: as above.
    assert_eq!(
        unsafe { ts_intl_render(ctx.handle, key.as_ptr(), params.as_ptr(), &raw mut blob) },
        Status::InvalidArg
    );
    assert_eq!(ctx.last_error().2.as_deref(), Some("params_json"));
}

#[test]
fn keys_parse_to_packed_ids_and_back_with_suggestions() {
    let ctx = Ctx::defaults();
    let key = CString::new("graha.SUN").unwrap();
    let mut id = 0u32;
    // SAFETY: a live handle and valid pointers.
    assert_eq!(
        unsafe { ts_key_parse(ctx.handle, key.as_ptr(), &raw mut id) },
        Status::Ok
    );
    assert_eq!(id, Graha::Sun.key_id().bits());
    let mut name = TsStr {
        data: ptr::null(),
        len: 0,
    };
    // SAFETY: as above.
    assert_eq!(
        unsafe { ts_key_name(ctx.handle, id, &raw mut name) },
        Status::Ok
    );
    assert_eq!(lent(name), "graha.SUN");
    assert_eq!(name.len, "graha.SUN".len());
    let wrong = CString::new("graha.SUNN").unwrap();
    // SAFETY: as above.
    assert_eq!(
        unsafe { ts_key_parse(ctx.handle, wrong.as_ptr(), &raw mut id) },
        Status::Unsupported
    );
    let (_, _, _, hint, detail) = ctx.last_error();
    assert_eq!(detail.as_deref(), Some("UNKNOWN_KEY"));
    assert!(hint.unwrap().contains("SUN"));
    // SAFETY: as above.
    assert_eq!(
        unsafe { ts_key_name(ctx.handle, 0xFFFF_FFFF, &raw mut name) },
        Status::Unsupported
    );
    // SAFETY: a null key.
    assert_eq!(
        unsafe { ts_key_parse(ctx.handle, ptr::null(), &raw mut id) },
        Status::InvalidArg
    );
    assert_eq!(ctx.last_error().2.as_deref(), Some("key"));
    // SAFETY: a null handle.
    assert_eq!(
        unsafe { ts_key_parse(ptr::null(), key.as_ptr(), &raw mut id) },
        Status::InvalidArg
    );
}

/// A shipped layout's row, as the boundary answers it.
fn layout_row(ctx: &Ctx, key: &str) -> Result<String, Record> {
    let key = CString::new(key).unwrap();
    let mut json = TsString::empty();
    // SAFETY: a live handle, a NUL-terminated key and a valid slot.
    match unsafe { ts_chart_layout_row(ctx.handle, key.as_ptr(), &raw mut json) } {
        Status::Ok => Ok(owned(json)),
        _ => Err(ctx.last_error()),
    }
}

/// A consumer's own layout, registered from a binding: read a shipped row,
/// rename it, register it, find its key and draw in it
/// (`03-design/chart-geometry.md` §7f).
#[test]
fn a_consumer_s_layout_is_registered_from_json_found_by_key_and_drawn() {
    let base = Ctx::new(TS_CONTEXT_TEST_PROVIDER, None, None, None).unwrap();
    let row = layout_row(&base, "chart_layout.SOUTH_INDIAN").unwrap();
    assert_eq!(
        layout_row(&base, "SOUTH_INDIAN").unwrap(),
        row,
        "bare or full"
    );
    let unknown = layout_row(&base, "ACME_KERALA").unwrap_err();
    assert_eq!(unknown.2.as_deref(), Some("key"));
    assert!(
        unknown
            .3
            .as_deref()
            .unwrap_or_default()
            .contains("NORTH_INDIAN")
    );

    let kerala = row.replacen("\"SOUTH_INDIAN\"", "\"ACME_KERALA\"", 1);
    let ctx = Ctx::with_layouts(&format!("[{kerala}]")).expect("a renamed row registers");
    assert_eq!(layout_row(&ctx, "ACME_KERALA").unwrap(), kerala);

    // The key resolves to a registered id, and the id back to the key.
    let full = CString::new("chart_layout.ACME_KERALA").unwrap();
    let mut id = 0u32;
    // SAFETY: a live handle and valid slots.
    assert_eq!(
        unsafe { ts_key_parse(ctx.handle, full.as_ptr(), &raw mut id) },
        Status::Ok
    );
    assert!(id & 0xFFFF >= 0x8000, "a registered id: {id:#x}");
    let mut name = TsStr {
        data: ptr::null(),
        len: 0,
    };
    // SAFETY: a live handle and a valid slot.
    assert_eq!(
        unsafe { ts_key_name(ctx.handle, id, &raw mut name) },
        Status::Ok
    );
    assert_eq!(lent(name), "chart_layout.ACME_KERALA");

    // Drawn by that id, the chart comes back placed in the consumer's row.
    let instants = [2_451_545.0];
    let drawings = [((id & 0xFFFF) << 16) | u32::from(Varga::D1.id())];
    // And a dasha beside the drawing, so the ragged sections cross too.
    let dashas = [DashaSystem::Vimshottari.id()];
    let request = sized(
        TsChartRequest {
            instants: instants.as_ptr(),
            instant_count: instants.len(),
            latitude_deg: 27.7172,
            longitude_deg: 85.324,
            altitude_m: 1400.0,
            utc_offset_seconds: 20_700,
            drawings: drawings.as_ptr(),
            drawing_count: drawings.len(),
            dashas: dashas.as_ptr(),
            dasha_count: dashas.len(),
            ..TsChartRequest::default()
        },
        |r, s| r.struct_size = s,
    );
    let mut blob = TsBlob::empty();
    // SAFETY: a live context, a valid request and a valid slot.
    assert_eq!(
        unsafe { ts_chart_found(ctx.handle, &raw const request, &raw mut blob) },
        Status::Ok,
        "{:?}",
        ctx.last_error()
    );
    // SAFETY: the library wrote `len` bytes.
    let bytes = unsafe { core::slice::from_raw_parts(blob.data, blob.len) }.to_vec();
    // SAFETY: a descriptor the library wrote.
    unsafe { ts_blob_free(&raw mut blob) };
    let schema = schemas::charts();
    let reader = Reader::parse(&bytes, &schema).unwrap();
    let drawn = reader.text("drawings").unwrap();
    assert!(drawn.contains("\"layout\":\"ACME_KERALA\""), "{drawn}");

    // One dasha row, whose periods are the next `period_count` rows: nine
    // mahadashas, 81 antardashas and 729 below them at the default depth.
    assert_eq!(
        reader.fixed("summary").unwrap()[4].as_i64(),
        1,
        "dasha_count"
    );
    assert_eq!(reader.count("dashas"), Some(1));
    let period_count = reader.column("dashas", "period_count").unwrap()[0].as_i64();
    assert_eq!(period_count, 9 + 81 + 729);
    assert_eq!(reader.count("dasha_periods"), Some(819));
    let levels = reader.column("dasha_periods", "level").unwrap();
    assert_eq!(
        (levels[0].as_i64(), levels[1].as_i64(), levels[2].as_i64()),
        (1, 2, 3)
    );
    let from = reader.column("dasha_periods", "from_jd").unwrap();
    assert_eq!(
        from[0].as_f64(),
        2_451_545.0,
        "the first mahadasha runs from birth"
    );

    // A row is refused by its place and field: a shipped key, a misspelt
    // field, and a row the checks refuse.
    let refused = |rows: String| match Ctx::with_layouts(&rows) {
        Ok(_) => panic!("{rows} registered"),
        Err(record) => record,
    };
    let shipped = refused(format!("[{kerala}, {row}]"));
    assert_eq!(shipped.2.as_deref(), Some("options.layouts_json[1].key"));
    // A misspelt extra field is named by its path; a misspelt required one
    // is refused as the field it is missing.
    let extra = kerala.replacen(
        "\"direction\"",
        "\"heading\":\"CLOCKWISE\",\"direction\"",
        1,
    );
    let typo = refused(format!("[{extra}]"));
    assert_eq!(
        typo.2.as_deref(),
        Some("options.layouts_json[0].shape.heading"),
        "{typo:?}"
    );
    let missing = refused(format!(
        "[{}]",
        kerala.replacen("\"direction\"", "\"heading\"", 1)
    ));
    assert!(missing.1.contains("direction"), "{missing:?}");
    // A row the checks refuse: two cells holding Pisces.
    let twice = kerala.replacen("\"value\":\"ARIES\"", "\"value\":\"PISCES\"", 1);
    let invalid = refused(format!("[{twice}]"));
    assert!(
        invalid
            .2
            .as_deref()
            .is_some_and(|field| field.starts_with("options.layouts_json[0].shape.cells[")),
        "{invalid:?}"
    );
    let not_rows = refused(String::from("{}"));
    assert_eq!(not_rows.2.as_deref(), Some("options.layouts_json"));
}

/// A consumer's dasha system crosses whole: registered through
/// `options.dashas_json`, named by `ts_key_parse`, asked for by that id, and
/// answered in the `dashas` section under the same id with its own periods; a
/// definition the row's checks refuse is named by its place and field.
#[test]
fn a_consumer_dasha_system_registers_and_crosses_by_its_id() {
    let saptaka = r#"{"kernel":"UDU","key":"ACME_SAPTAKA","lords":[
        {"graha":"SUN","years":10},{"graha":"MOON","years":10},{"graha":"MARS","years":10},
        {"graha":"MERCURY","years":10},{"graha":"JUPITER","years":10},{"graha":"VENUS","years":10},
        {"graha":"SATURN","years":10}],"reference":"KRITTIKA"}"#;
    let ctx = Ctx::with_dashas(&format!("[{saptaka}]")).expect("a consumer's system registers");
    let full = CString::new("dasha_system.ACME_SAPTAKA").unwrap();
    let mut id = 0u32;
    // SAFETY: a live handle and valid slots.
    assert_eq!(
        unsafe { ts_key_parse(ctx.handle, full.as_ptr(), &raw mut id) },
        Status::Ok,
        "{:?}",
        ctx.last_error()
    );
    assert_eq!(id & 0xFFFF, 0x8000, "the first registered id");

    let instants = [2_451_545.0];
    let dashas = [
        u16::try_from(id & 0xFFFF).unwrap(),
        DashaSystem::Vimshottari.id(),
    ];
    let request = sized(
        TsChartRequest {
            instants: instants.as_ptr(),
            instant_count: instants.len(),
            latitude_deg: 27.7172,
            longitude_deg: 85.324,
            altitude_m: 1400.0,
            utc_offset_seconds: 20_700,
            dashas: dashas.as_ptr(),
            dasha_count: dashas.len(),
            ..TsChartRequest::default()
        },
        |r, s| r.struct_size = s,
    );
    let mut blob = TsBlob::empty();
    // SAFETY: a live context, a valid request and a valid slot.
    assert_eq!(
        unsafe { ts_chart_found(ctx.handle, &raw const request, &raw mut blob) },
        Status::Ok,
        "{:?}",
        ctx.last_error()
    );
    // SAFETY: the library wrote `len` bytes.
    let bytes = unsafe { core::slice::from_raw_parts(blob.data, blob.len) }.to_vec();
    // SAFETY: a descriptor the library wrote.
    unsafe { ts_blob_free(&raw mut blob) };
    let schema = schemas::charts();
    let reader = Reader::parse(&bytes, &schema).unwrap();
    let systems = reader.column("dashas", "system").unwrap();
    assert_eq!(
        (systems[0].as_i64(), systems[1].as_i64()),
        (0x8000, i64::from(DashaSystem::Vimshottari.id()))
    );
    // Seven lords of ten years: seven mahadashas, 49 below them and 343 below
    // those at the default depth of three.
    let counts = reader.column("dashas", "period_count").unwrap();
    assert_eq!(counts[0].as_i64(), 7 + 49 + 343);

    // An id nothing registered is refused by its place in the request.
    let stray = [0x8001_u16];
    let asked = TsChartRequest {
        dashas: stray.as_ptr(),
        dasha_count: stray.len(),
        ..request
    };
    let mut none = TsBlob::empty();
    // SAFETY: as above.
    let status = unsafe { ts_chart_found(ctx.handle, &raw const asked, &raw mut none) };
    assert_eq!(status, Status::InvalidArg);
    let record = ctx.last_error();
    assert_eq!(record.2.as_deref(), Some("dashas[0]"), "{record:?}");
    assert!(
        record
            .3
            .as_deref()
            .unwrap_or_default()
            .contains("ACME_SAPTAKA"),
        "{record:?}"
    );

    // A definition the row's checks refuse, and one taking a catalogued key.
    let refused = |rows: String| match Ctx::with_dashas(&rows) {
        Ok(_) => panic!("{rows} registered"),
        Err(record) => record,
    };
    let narrow = refused(format!(
        "[{}]",
        saptaka.replacen("\"KRITTIKA\"", "\"KRITTIKA\",\"span\":0", 1)
    ));
    assert_eq!(
        narrow.2.as_deref(),
        Some("options.dashas_json[0].span"),
        "{narrow:?}"
    );
    let taken = refused(format!(
        "[{}]",
        saptaka.replacen("ACME_SAPTAKA", "VIMSHOTTARI", 1)
    ));
    assert_eq!(
        taken.2.as_deref(),
        Some("options.dashas_json[0].key"),
        "{taken:?}"
    );
    let typo = refused(format!(
        "[{}]",
        saptaka.replacen("\"reference\"", "\"refrence\"", 1)
    ));
    assert!(
        typo.1.contains("reference") || typo.1.contains("refrence"),
        "{typo:?}"
    );

    // The kernel is stated, so a row that names none is refused by that
    // field rather than by one the caller never wrote.
    let unstated = refused(format!(
        "[{}]",
        saptaka.replacen("\"kernel\":\"UDU\",", "", 1)
    ));
    assert!(unstated.1.contains("kernel"), "{unstated:?}");
}

/// The transits cross: a request's `gochar_json` answers every chart's
/// readings in the `gochar` section, a row a chart an instant, and their
/// grahas in `gochar_grahas`, each the façade's own reading of that chart
/// (`03-design/gochar.md`).
#[test]
fn a_chart_request_answers_the_transits() {
    use teistro::gochar::{Fruition, Verdict};
    let ctx = Ctx::with_ephemeris(
        0,
        TsEphemeris::Builtin,
        Some("conformance-baseline"),
        None,
        None,
    )
    .unwrap();
    let births = [2_447_995.489_583_333_5, 2_451_545.0];
    let text = r#"{"instants":[2460676.5,2460706.5,2460736.5],"from":"LAGNA","ashtakavarga":true}"#;
    let gochar = CString::new(text).unwrap();
    let request = sized(
        TsChartRequest {
            instants: births.as_ptr(),
            instant_count: births.len(),
            latitude_deg: 27.7172,
            longitude_deg: 85.324,
            altitude_m: 1400.0,
            utc_offset_seconds: 20_700,
            gochar_json: gochar.as_ptr(),
            ..TsChartRequest::default()
        },
        |r, s| r.struct_size = s,
    );
    let mut blob = TsBlob::empty();
    // SAFETY: a live context, a valid request and a valid slot.
    assert_eq!(
        unsafe { ts_chart_found(ctx.handle, &raw const request, &raw mut blob) },
        Status::Ok,
        "{:?}",
        ctx.last_error()
    );
    // SAFETY: the library wrote `len` bytes.
    let bytes = unsafe { core::slice::from_raw_parts(blob.data, blob.len) }.to_vec();
    // SAFETY: a descriptor the library wrote.
    unsafe { ts_blob_free(&raw mut blob) };
    let schema = schemas::charts();
    let reader = Reader::parse(&bytes, &schema).unwrap();
    let column = |section: &str, name: &str| reader.column(section, name).unwrap();

    // The façade's own readings of the same births, to hold each cell to.
    let sdk = teistro::Context::builder()
        .profile("conformance-baseline")
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap();
    let place = teistro::quantity::Place::try_from_degrees(27.7172, 85.324, 1400.0).unwrap();
    let natal = sdk
        .chart()
        .readings(
            &births.map(teistro::quantity::JulianDay::<teistro::quantity::Utc>::literal),
            &teistro::ChartRequest::at(
                place,
                teistro::UtcOffset::try_from_seconds(20_700).unwrap(),
            ),
        )
        .unwrap()
        .value;
    let asked = teistro::GocharRequest::from_json(text).unwrap();
    let expected: Vec<_> = natal
        .iter()
        .flat_map(|document| sdk.chart().gochar(document, &asked).unwrap().value)
        .collect();

    // Fixed, not ragged: two charts of three instants, nine grahas each.
    let instant = column("gochar", "instant");
    assert_eq!(instant.len(), 6);
    assert_eq!(column("gochar_grahas", "graha").len(), 54);
    let (reference, from) = (
        column("gochar", "reference"),
        column("gochar", "counted_from"),
    );
    let grahas = [
        "graha",
        "sign",
        "degrees",
        "house",
        "good_house",
        "vedha_house",
        "obstructed_by",
        "verdict",
        "fruition",
        "fruitful_now",
    ]
    .map(|name| column("gochar_grahas", name));
    for (row, reading) in expected.iter().enumerate() {
        assert_eq!(instant[row].as_f64(), asked.instants()[row % 3].get());
        assert_eq!(
            reference[row].as_i64(),
            i64::from(reading.reference.sign.id())
        );
        assert_eq!(from[row].as_i64(), 1, "LAGNA");
        for (g, read) in reading.grahas.iter().enumerate() {
            let at = row * 9 + g;
            let cell = |c: usize| grahas[c][at].as_i64();
            assert_eq!(cell(0), i64::from(read.graha.id()));
            assert_eq!(cell(1), i64::from(read.transit.sign.id()));
            assert_eq!(grahas[2][at].as_f64(), read.transit.degrees);
            assert_eq!(cell(3), i64::from(read.house));
            assert_eq!(cell(4), i64::from(read.good_house));
            assert_eq!(cell(5), i64::from(read.vedha_house.unwrap_or(0)));
            let mask = read
                .obstructed_by
                .iter()
                .fold(0, |bits, graha| bits | 1 << graha.id());
            assert_eq!(cell(6), mask);
            let verdict = [Verdict::Good, Verdict::Obstructed, Verdict::NotGood];
            assert_eq!(verdict[usize::try_from(cell(7)).unwrap()], read.verdict);
            let fruition = [
                Fruition::First,
                Fruition::Middle,
                Fruition::Last,
                Fruition::Throughout,
            ];
            assert_eq!(fruition[usize::try_from(cell(8)).unwrap()], read.fruition);
            assert_eq!(cell(9), i64::from(read.fruitful_now));
        }
    }

    // The seven under each row, judged by the natal Ashtakavarga.
    let av = [
        "graha",
        "bindus",
        "good",
        "kakshya",
        "kakshya_lord",
        "kakshya_bindu",
        "sarva",
        "sarva_standing",
    ]
    .map(|name| column("gochar_ashtakavarga", name));
    assert_eq!(av[0].len(), 6 * 7);
    let good_from = column("gochar", "ashtakavarga_good_from");
    for (row, reading) in expected.iter().enumerate() {
        assert_eq!(good_from[row].as_i64(), 0, "FIVE");
        for (g, read) in reading.ashtakavarga.unwrap().iter().enumerate() {
            let at = row * 7 + g;
            let cell = |c: usize| av[c][at].as_i64();
            assert_eq!(cell(0), i64::from(read.graha.id()));
            assert_eq!(cell(1), i64::from(read.bindus));
            assert_eq!(cell(2), i64::from(read.good));
            assert_eq!(cell(3), i64::from(read.kakshya.index));
            assert_eq!(
                cell(4),
                i64::from(TsKakshyaLord::from(read.kakshya.lord) as u8)
            );
            assert_eq!(cell(5), i64::from(read.kakshya_bindu));
            assert_eq!(cell(6), i64::from(read.sarva));
            assert_eq!(
                cell(7),
                i64::from(TsSarvaStanding::from(read.sarva_standing) as u8)
            );
        }
    }

    // A request that names no instant is refused from the field the caller
    // wrote, and so is a reference nobody counts from.
    let refused = |json: &str| {
        let text = CString::new(json).unwrap();
        let asked = TsChartRequest {
            gochar_json: text.as_ptr(),
            hits_json: ptr::null(),
            ..request
        };
        let mut out = TsBlob::empty();
        // SAFETY: as above.
        let status = unsafe { ts_chart_found(ctx.handle, &raw const asked, &raw mut out) };
        assert_eq!(status, Status::InvalidArg, "{json}");
        ctx.last_error()
    };
    let empty = refused(r#"{"instants":[]}"#);
    assert_eq!(empty.2.as_deref(), Some("gochar.instants"), "{empty:?}");
    let unknown = refused(r#"{"instants":[2460676.5],"from":"SUN"}"#);
    assert!(
        unknown
            .2
            .as_deref()
            .is_some_and(|f| f.starts_with("gochar")),
        "{unknown:?}"
    );
}

/// A chart request for two births' hit lists, at Kathmandu.
fn hit_list_request(births: &[f64; 2], hits: &CString) -> TsChartRequest {
    sized(
        TsChartRequest {
            instants: births.as_ptr(),
            instant_count: births.len(),
            latitude_deg: 27.7172,
            longitude_deg: 85.324,
            altitude_m: 1400.0,
            utc_offset_seconds: 20_700,
            hits_json: hits.as_ptr(),
            ..TsChartRequest::default()
        },
        |r, s| r.struct_size = s,
    )
}

/// The `hits` section the boundary answers `text` with for `births`,
/// checked row for row against the façade's own lists: how many hits of
/// each kind, by `TsHitKind`, it carried.
fn crossed_hits(ctx: &Ctx, births: [f64; 2], text: &str) -> [usize; 9] {
    use teistro::gochar::hits::HitEvent;
    use teistro_ffi::chart::{TsAspectPhase, TsHitKind, TsMoonPhase, TsMotion};
    let hits = CString::new(text).unwrap();
    let request = hit_list_request(&births, &hits);
    let mut blob = TsBlob::empty();
    // SAFETY: a live context, a valid request and a valid slot.
    assert_eq!(
        unsafe { ts_chart_found(ctx.handle, &raw const request, &raw mut blob) },
        Status::Ok,
        "{:?}",
        ctx.last_error()
    );
    // SAFETY: the library wrote `len` bytes.
    let bytes = unsafe { core::slice::from_raw_parts(blob.data, blob.len) }.to_vec();
    // SAFETY: a descriptor the library wrote.
    unsafe { ts_blob_free(&raw mut blob) };
    let schema = schemas::charts();
    let reader = Reader::parse(&bytes, &schema).unwrap();
    let column = |name: &str| reader.column("hits", name).unwrap();

    let sdk = teistro::Context::builder()
        .profile("conformance-baseline")
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap();
    let place = teistro::quantity::Place::try_from_degrees(27.7172, 85.324, 1400.0).unwrap();
    let natal = sdk
        .chart()
        .readings(
            &births.map(teistro::quantity::JulianDay::<teistro::quantity::Utc>::literal),
            &teistro::ChartRequest::at(
                place,
                teistro::UtcOffset::try_from_seconds(20_700).unwrap(),
            ),
        )
        .unwrap()
        .value;
    let asked = teistro::HitRequest::from_json(text).unwrap();
    let lists: Vec<Vec<teistro::Hit>> = natal
        .iter()
        .map(|document| sdk.chart().hits(document, &asked).unwrap().value)
        .collect();

    // Ragged: each chart's count is its own list's.
    let counts = reader.column("cast", "hit_count").unwrap();
    for (count, list) in counts.iter().zip(&lists) {
        assert_eq!(count.as_i64(), i64::try_from(list.len()).unwrap());
    }
    assert_ne!(lists[0].len(), lists[1].len(), "two charts, two lists");
    let columns = [
        "instant",
        "graha",
        "kind",
        "into",
        "motion",
        "to_lagna",
        "to_graha",
        "angle",
        "phase",
        "to_midheaven",
        "varga",
        "lunar_phase",
        "solar_eclipse",
        "lunar_eclipse",
    ]
    .map(column);
    let expected: Vec<&teistro::Hit> = lists.iter().flatten().collect();
    let point = |to: teistro::NatalPoint| match to {
        teistro::NatalPoint::Lagna => (1, 0, 0),
        teistro::NatalPoint::Midheaven => (0, 0, 1),
        teistro::NatalPoint::Graha { graha } => (0, i64::from(graha.id()), 0),
    };
    assert_eq!(columns[0].len(), expected.len());
    let mut kinds = [0_usize; 9];
    for (at, hit) in expected.iter().enumerate() {
        let cell = |c: usize| columns[c][at].as_i64();
        assert_eq!(columns[0][at].as_f64(), hit.instant.get());
        assert_eq!(cell(1), i64::from(hit.graha.id()));
        let kind = TsHitKind::from(&hit.event);
        assert_eq!(cell(2), i64::from(kind as u8));
        kinds[kind as usize] += 1;
        match hit.event {
            HitEvent::SignIngress { into, motion } => {
                assert_eq!(cell(3), i64::from(into.id()));
                assert_eq!(cell(4), i64::from(TsMotion::from(motion) as u8));
            }
            HitEvent::NakshatraIngress { into, motion } => {
                assert_eq!(cell(3), i64::from(into.id()));
                assert_eq!(cell(4), i64::from(TsMotion::from(motion) as u8));
            }
            HitEvent::Station { turns } => {
                assert_eq!(cell(4), i64::from(TsMotion::from(turns) as u8));
            }
            HitEvent::Aspect {
                to,
                angle,
                phase,
                motion,
            } => {
                assert_eq!(cell(4), i64::from(TsMotion::from(motion) as u8));
                match to {
                    teistro::NatalPoint::Lagna => assert_eq!((cell(5), cell(9)), (1, 0)),
                    teistro::NatalPoint::Midheaven => {
                        assert_eq!((cell(5), cell(6), cell(9)), (0, 0, 1));
                    }
                    teistro::NatalPoint::Graha { graha } => {
                        assert_eq!((cell(5), cell(6), cell(9)), (0, i64::from(graha.id()), 0));
                    }
                }
                assert_eq!(cell(7), i64::from(angle));
                assert_eq!(cell(8), i64::from(TsAspectPhase::from(phase) as u8));
            }
            HitEvent::VargaIngress {
                varga,
                into,
                motion,
            } => {
                assert_eq!(cell(10), i64::from(varga.id()));
                assert_eq!(cell(3), i64::from(into.id()));
                assert_eq!(cell(4), i64::from(TsMotion::from(motion) as u8));
            }
            HitEvent::LunarPhase { phase } => {
                assert_eq!(cell(11), i64::from(TsMoonPhase::from(phase) as u8));
            }
            HitEvent::PhaseReturn => assert_eq!(cell(11), 0),
            HitEvent::SolarEclipse { to, eclipse } => {
                assert_eq!(point(to), (cell(5), cell(6), cell(9)));
                assert_eq!(cell(12), i64::from(eclipse.id()));
            }
            HitEvent::LunarEclipse { to, eclipse } => {
                assert_eq!(point(to), (cell(5), cell(6), cell(9)));
                assert_eq!(cell(13), i64::from(eclipse.id()));
            }
        }
    }
    kinds
}

/// The transit hit list crosses: a request's `hits_json` answers every
/// chart's list in the `hits` section, ragged by `cast.hit_count`, each
/// row the façade's own hit for that chart, and a refusal names the field
/// the caller wrote (`03-design/transit-hit-list.md`).
#[test]
fn a_chart_request_answers_the_hit_list() {
    let ctx = Ctx::with_ephemeris(
        0,
        TsEphemeris::Builtin,
        Some("conformance-baseline"),
        None,
        None,
    )
    .unwrap();
    let births = [2_447_995.489_583_333_5, 2_451_545.0];
    let text = r#"{"from":2460676.5,"to":2460866.5,"grahas":["SUN","MERCURY","SATURN","KETU"],"aspects":[0,90,180],"orbDeg":2}"#;
    let kinds = crossed_hits(&ctx, births, text);
    let (asked, others) = kinds.split_at(4);
    assert!(asked.iter().all(|count| *count > 0), "{kinds:?}");
    assert!(others.iter().all(|count| *count == 0), "{kinds:?}");

    let hits = CString::new(text).unwrap();
    let request = hit_list_request(&births, &hits);
    // A refusal names the field the caller wrote, under `hits`.
    let refused = |json: &str| {
        let text = CString::new(json).unwrap();
        let asked = TsChartRequest {
            hits_json: text.as_ptr(),
            ..request
        };
        let mut out = TsBlob::empty();
        // SAFETY: as above.
        let status = unsafe { ts_chart_found(ctx.handle, &raw const asked, &raw mut out) };
        assert_eq!(status, Status::InvalidArg, "{json}");
        ctx.last_error().2
    };
    assert_eq!(
        refused(r#"{"from":2460676.5,"to":2460600.5}"#).as_deref(),
        Some("hits.to")
    );
    assert_eq!(
        refused(r#"{"from":2460676.5,"to":2460866.5,"orbDeg":20}"#).as_deref(),
        Some("hits.orbDeg")
    );
    assert_eq!(
        refused(r#"{"from":2460676.5,"to":2460866.5,"grahas":["PLUTO","PLUTO"]}"#).as_deref(),
        Some("hits.grahas")
    );
}

/// The five kinds past the default four cross in their own columns: a
/// varga ingress's chart, a lunar phase, a phase return, and an eclipse's
/// kind with the natal point in the `to_*` columns, each row the façade's
/// own. The second birth is an hour after the solar eclipse of 29 March
/// 2025, so the year's search finds an eclipse on its luminaries.
#[test]
fn a_chart_request_answers_every_hit_kind() {
    let ctx = Ctx::with_ephemeris(
        0,
        TsEphemeris::Builtin,
        Some("conformance-baseline"),
        None,
        None,
    )
    .unwrap();
    let text = r#"{"from":2460676.5,"to":2461041.5,"grahas":["SUN","MARS"],"kinds":["VARGA_INGRESS","LUNAR_PHASE","PHASE_RETURN","SOLAR_ECLIPSE","LUNAR_ECLIPSE"],"vargas":["D9"]}"#;
    let kinds = crossed_hits(&ctx, [2_451_545.0, 2_460_764.0], text);
    let (defaults, asked) = kinds.split_at(4);
    assert!(defaults.iter().all(|count| *count == 0), "{kinds:?}");
    assert!(asked.iter().all(|count| *count > 0), "{kinds:?}");
}

/// Sade Sati crosses: a request's `sade_sati_json` answers every chart's
/// report in the `sade_sati` section, a row a chart, and its visits in
/// `sade_sati_visits`, ragged by `cast.sade_sati_visit_count`, each row the
/// façade's own visit in the order the section declares; and a refusal
/// names the field the caller wrote (`03-design/sade-sati.md`).
#[test]
fn a_chart_request_answers_sade_sati() {
    use teistro_ffi::chart::{TsGocharFrom, TsReckoning};
    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    let births = [2_447_995.489_583_333_5, 2_451_545.0];
    let text = r#"{"from":2460676.5,"to":2464329.0,"reckoning":"DEGREE","spells":[4,7,8]}"#;
    let json = CString::new(text).unwrap();
    let request = sized(
        TsChartRequest {
            instants: births.as_ptr(),
            instant_count: births.len(),
            latitude_deg: 27.7172,
            longitude_deg: 85.324,
            altitude_m: 1400.0,
            utc_offset_seconds: 20_700,
            sade_sati_json: json.as_ptr(),
            ..TsChartRequest::default()
        },
        |r, s| r.struct_size = s,
    );
    let mut blob = TsBlob::empty();
    // SAFETY: a live context, a valid request and a valid slot.
    assert_eq!(
        unsafe { ts_chart_found(ctx.handle, &raw const request, &raw mut blob) },
        Status::Ok,
        "{:?}",
        ctx.last_error()
    );
    // SAFETY: the library wrote `len` bytes.
    let bytes = unsafe { core::slice::from_raw_parts(blob.data, blob.len) }.to_vec();
    // SAFETY: a descriptor the library wrote.
    unsafe { ts_blob_free(&raw mut blob) };
    let schema = schemas::charts();
    let reader = Reader::parse(&bytes, &schema).unwrap();

    let sdk = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap();
    let place = teistro::quantity::Place::try_from_degrees(27.7172, 85.324, 1400.0).unwrap();
    let natal = sdk
        .chart()
        .readings(
            &births.map(teistro::quantity::JulianDay::<teistro::quantity::Utc>::literal),
            &teistro::ChartRequest::at(
                place,
                teistro::UtcOffset::try_from_seconds(20_700).unwrap(),
            ),
        )
        .unwrap()
        .value;
    let asked = teistro::SadeSatiRequest::from_json(text).unwrap();
    let reports: Vec<teistro::sade_sati::Report> = natal
        .iter()
        .map(|document| sdk.chart().sade_sati(document, &asked).unwrap().value)
        .collect();

    // A row a chart: what its houses were counted from and in.
    let charted = |name: &str| reader.column("sade_sati", name).unwrap();
    let (reference, from, reckoning) = (
        charted("reference"),
        charted("counted_from"),
        charted("reckoning"),
    );
    assert_eq!(reference.len(), reports.len());
    for (at, report) in reports.iter().enumerate() {
        assert_eq!(
            reference[at].as_i64(),
            i64::from(report.reference.sign.id())
        );
        assert_eq!(from[at].as_i64(), i64::from(TsGocharFrom::Moon as u8));
        assert_eq!(reckoning[at].as_i64(), i64::from(TsReckoning::Degree as u8));
    }

    // A row a visit, ragged, in the section's order: Sade Satis, then the
    // smaller spells, each period's houses in turn and their visits in time.
    let mut expected = Vec::new();
    for report in &reports {
        let periods = report
            .sade_sati
            .iter()
            .map(|one| one.phases.as_slice())
            .chain(report.spells.iter().map(std::slice::from_ref));
        let mut rows = Vec::new();
        for (period, spells) in periods.enumerate() {
            for spell in spells {
                for visit in &spell.visits {
                    rows.push((period, spell.house, visit.from.unwrap(), visit.to.unwrap()));
                }
            }
        }
        expected.push(rows);
    }
    let counts = reader.column("cast", "sade_sati_visit_count").unwrap();
    for (count, rows) in counts.iter().zip(&expected) {
        assert_eq!(count.as_i64(), i64::try_from(rows.len()).unwrap());
    }
    assert!(
        reports
            .iter()
            .all(|r| !r.sade_sati.is_empty() || !r.spells.is_empty()),
        "ten years hold a period for each chart"
    );
    let visit = |name: &str| reader.column("sade_sati_visits", name).unwrap();
    let columns = ["period", "house", "from", "to"].map(visit);
    let expected: Vec<_> = expected.into_iter().flatten().collect();
    assert_eq!(columns[0].len(), expected.len());
    for (at, (period, house, from, to)) in expected.iter().enumerate() {
        assert_eq!(columns[0][at].as_i64(), i64::try_from(*period).unwrap());
        assert_eq!(columns[1][at].as_i64(), i64::from(*house));
        assert_eq!(columns[2][at].as_f64().to_bits(), from.get().to_bits());
        assert_eq!(columns[3][at].as_f64().to_bits(), to.get().to_bits());
    }

    // A refusal names the field the caller wrote, under `sadeSati`.
    let refused = |json: &str| {
        let text = CString::new(json).unwrap();
        let asked = TsChartRequest {
            sade_sati_json: text.as_ptr(),
            kp_json: ptr::null(),
            dignities_json: ptr::null(),
            fortitudes_json: ptr::null(),
            lots_json: ptr::null(),
            considerations_json: ptr::null(),
            perfection_json: ptr::null(),
            progressions_json: ptr::null(),
            western_aspects_json: ptr::null(),
            synastry_json: ptr::null(),
            parallels_json: ptr::null(),
            antiscia_json: ptr::null(),
            midpoints_json: ptr::null(),
            western_houses_json: ptr::null(),
            harmonic_json: ptr::null(),
            matching_json: ptr::null(),
            ..request
        };
        let mut out = TsBlob::empty();
        // SAFETY: as above.
        let status = unsafe { ts_chart_found(ctx.handle, &raw const asked, &raw mut out) };
        assert_eq!(status, Status::InvalidArg, "{json}");
        ctx.last_error().2
    };
    assert_eq!(
        refused(r#"{"from":2460676.5,"to":2460600.5}"#).as_deref(),
        Some("sadeSati.to")
    );
    assert_eq!(
        refused(r#"{"from":2460676.5,"spells":[12]}"#).as_deref(),
        Some("sadeSati.spells")
    );
    assert_eq!(
        refused(r#"{"from":2460676.5,"reckoning":"ARC"}"#).as_deref(),
        Some("sadeSati.reckoning")
    );

    // The plan that says the periods crosses beside them, a chart's entry
    // each, from the same search: the reports are the same rows, and with
    // no pack loaded each plan is present and empty, which is an answer.
    let interpret = CString::new(r#"{"sadeSati":true}"#).unwrap();
    let said = TsChartRequest {
        interpret_json: interpret.as_ptr(),
        ..request
    };
    let mut out = TsBlob::empty();
    // SAFETY: as above.
    assert_eq!(
        unsafe { ts_chart_found(ctx.handle, &raw const said, &raw mut out) },
        Status::Ok,
        "{:?}",
        ctx.last_error()
    );
    // SAFETY: the library wrote `len` bytes.
    let with_plans = unsafe { core::slice::from_raw_parts(out.data, out.len) }.to_vec();
    // SAFETY: a descriptor the library wrote.
    unsafe { ts_blob_free(&raw mut out) };
    let reader = Reader::parse(&with_plans, &schema).unwrap();
    let plans: serde_json::Value = serde_json::from_slice(reader.bytes("plans").unwrap()).unwrap();
    assert_eq!(
        plans,
        serde_json::json!([{ "sadeSati": [] }, { "sadeSati": [] }])
    );
    assert_eq!(
        reader.column("sade_sati_visits", "house").unwrap().len(),
        columns[1].len(),
        "one search answers the report and the plan"
    );

    // And without a window to search it is refused by the member asked.
    let unsearched = TsChartRequest {
        sade_sati_json: ptr::null(),
        kp_json: ptr::null(),
        dignities_json: ptr::null(),
        fortitudes_json: ptr::null(),
        lots_json: ptr::null(),
        considerations_json: ptr::null(),
        perfection_json: ptr::null(),
        progressions_json: ptr::null(),
        western_aspects_json: ptr::null(),
        synastry_json: ptr::null(),
        parallels_json: ptr::null(),
        antiscia_json: ptr::null(),
        midpoints_json: ptr::null(),
        western_houses_json: ptr::null(),
        harmonic_json: ptr::null(),
        matching_json: ptr::null(),
        ..said
    };
    // SAFETY: as above.
    let status = unsafe { ts_chart_found(ctx.handle, &raw const unsearched, &raw mut out) };
    assert_eq!(status, Status::InvalidArg);
    assert_eq!(ctx.last_error().2.as_deref(), Some("interpret.sadeSati"));
}

/// Whether a planet holds one dignity, as `a_chart_request_answers_the_dignities`
/// reads each flag column against the façade's.
type HoldsDignity = fn(&teistro::EssentialDignity) -> bool;

/// The essential dignities cross: a request's `dignities_json` answers every
/// chart's sect and the rules applied in `dignities`, a row a chart, and the
/// seven planets in `dignity_planets`, seven rows a chart in the Chaldean
/// order, each cell the façade's own to the bit; none asked is two empty
/// sections, and a refusal names the field the caller wrote
/// (`03-design/essential-dignities.md`).
#[test]
fn a_chart_request_answers_the_dignities() {
    use teistro_ffi::chart::{TsSect, TsSectRule, TsTerms, TsTriplicities};

    let ctx = Ctx::with_ephemeris(
        0,
        TsEphemeris::Builtin,
        Some("conformance-baseline"),
        None,
        None,
    )
    .unwrap();
    let instants = [2_460_676.5, 2_460_676.75];
    let text = r#"{"sectRule":"DAYLIGHT","rules":{"terms":"EGYPTIAN","triplicities":"PTOLEMY"},"scores":{"peregrine":0}}"#;
    let request = |dignities_json: *const core::ffi::c_char| {
        sized(
            TsChartRequest {
                instants: instants.as_ptr(),
                instant_count: instants.len(),
                latitude_deg: 27.7172,
                longitude_deg: 85.324,
                utc_offset_seconds: 20_700,
                dignities_json,
                ..TsChartRequest::default()
            },
            |r, s| r.struct_size = s,
        )
    };
    let found = |asked: &TsChartRequest| {
        let mut blob = TsBlob::empty();
        // SAFETY: a live context, a valid request and a valid slot.
        let status = unsafe { ts_chart_found(ctx.handle, asked, &raw mut blob) };
        (status, blob)
    };
    let json = CString::new(text).unwrap();
    let (status, mut blob) = found(&request(json.as_ptr()));
    assert_eq!(status, Status::Ok, "{:?}", ctx.last_error());
    // SAFETY: the library wrote `len` bytes.
    let bytes = unsafe { core::slice::from_raw_parts(blob.data, blob.len) }.to_vec();
    // SAFETY: a descriptor the library wrote.
    unsafe { ts_blob_free(&raw mut blob) };
    let schema = schemas::charts();
    let reader = Reader::parse(&bytes, &schema).unwrap();

    // The façade's own reading of the same charts.
    let sdk = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .profile("conformance-baseline")
        .build()
        .unwrap();
    let place = teistro::quantity::Place::try_from_degrees(27.7172, 85.324, 0.0).unwrap();
    let clock = teistro::UtcOffset::try_from_seconds(20_700).unwrap();
    let natal = sdk
        .chart()
        .readings(
            &instants.map(teistro::quantity::JulianDay::<teistro::quantity::Utc>::literal),
            &teistro::ChartRequest::at(place, clock),
        )
        .unwrap()
        .value;
    let asked = teistro::DignityRequest::from_json(text).unwrap();
    let expected: Vec<teistro::Dignities> = natal
        .iter()
        .map(|document| sdk.chart().dignities(document, &asked).unwrap())
        .collect();

    let charted = |name: &str| -> Vec<i64> {
        reader
            .column("dignities", name)
            .unwrap()
            .into_iter()
            .map(ScalarValue::as_i64)
            .collect()
    };
    let code = |value: u8| i64::from(value);
    assert_eq!(
        charted("sect"),
        expected
            .iter()
            .map(|one| code(TsSect::from(one.sect) as u8))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        charted("sect_rule"),
        vec![code(TsSectRule::Daylight as u8); 2]
    );
    assert_eq!(charted("terms"), vec![code(TsTerms::Egyptian as u8); 2]);
    assert_eq!(
        charted("triplicities"),
        vec![code(TsTriplicities::Ptolemy as u8); 2]
    );
    let s = asked.scores();
    for (column, worth) in [
        ("score_house", s.house),
        ("score_exaltation", s.exaltation),
        ("score_triplicity", s.triplicity),
        ("score_term", s.term),
        ("score_face", s.face),
        ("score_detriment", s.detriment),
        ("score_fall", s.fall),
        ("score_peregrine", s.peregrine),
    ] {
        assert_eq!(charted(column), vec![i64::from(worth); 2], "{column}");
    }
    assert_eq!(charted("score_peregrine"), [0, 0], "asked for");
    assert_eq!(charted("score_house"), [5, 5], "Lilly's, left out");

    let planets: Vec<&teistro::PlanetDignity> =
        expected.iter().flat_map(|one| one.planets.iter()).collect();
    let row = |name: &str| reader.column("dignity_planets", name).unwrap();
    let ids: Vec<i64> = row("planet").into_iter().map(ScalarValue::as_i64).collect();
    assert_eq!(
        ids,
        planets
            .iter()
            .map(|at| i64::from(at.planet.id()))
            .collect::<Vec<_>>()
    );
    for (cell, at) in row("longitude").into_iter().zip(&planets) {
        assert_eq!(
            cell.as_f64().to_bits(),
            at.longitude_deg.to_bits(),
            "{:?}",
            at.planet
        );
    }
    let flags: [(&str, HoldsDignity); 7] = [
        ("house", |d| d.house),
        ("exaltation", |d| d.exaltation),
        ("triplicity", |d| d.triplicity),
        ("term", |d| d.term),
        ("face", |d| d.face),
        ("detriment", |d| d.detriment),
        ("fall", |d| d.fall),
    ];
    for (name, flag) in flags {
        let cells: Vec<i64> = row(name).into_iter().map(ScalarValue::as_i64).collect();
        let wanted: Vec<i64> = planets
            .iter()
            .map(|at| i64::from(flag(&at.dignity)))
            .collect();
        assert_eq!(cells, wanted, "{name}");
    }
    let scores: Vec<i64> = row("score").into_iter().map(ScalarValue::as_i64).collect();
    assert_eq!(
        scores,
        planets
            .iter()
            .map(|at| i64::from(at.score))
            .collect::<Vec<_>>()
    );
    let reception: Vec<i64> = row("reception")
        .into_iter()
        .map(ScalarValue::as_i64)
        .collect();
    assert_eq!(
        reception,
        planets
            .iter()
            .map(|at| i64::from(at.reception))
            .collect::<Vec<_>>()
    );

    // The receptions, ragged by each chart's count.
    let pairs: Vec<&teistro::Reception> = expected
        .iter()
        .flat_map(|one| one.receptions.iter())
        .collect();
    assert!(!pairs.is_empty(), "two charts with no reception at all");
    assert_eq!(
        charted("reception_count"),
        expected
            .iter()
            .map(|one| i64::try_from(one.receptions.len()).unwrap())
            .collect::<Vec<_>>()
    );
    let pair = |name: &str| -> Vec<i64> {
        reader
            .column("dignity_receptions", name)
            .unwrap()
            .into_iter()
            .map(ScalarValue::as_i64)
            .collect()
    };
    for (k, side) in [("first", 0), ("second", 1)] {
        assert_eq!(
            pair(k),
            pairs
                .iter()
                .map(|one| i64::from(one.planets[side].id()))
                .collect::<Vec<_>>(),
            "{k}"
        );
    }
    for (name, flag) in flags {
        for (side, first) in [("first_in", true), ("second_in", false)] {
            assert_eq!(
                pair(&format!("{side}_{name}")),
                pairs
                    .iter()
                    .map(|one| i64::from(flag(if first { &one.first_in } else { &one.second_in })))
                    .collect::<Vec<_>>(),
                "{side}_{name}"
            );
        }
    }

    // The dispositors, each list the façade's own in its order: the chains
    // and their steps, the ends and their planets, and the final one.
    let column = |section: &str, name: &str| -> Vec<i64> {
        reader
            .column(section, name)
            .unwrap()
            .into_iter()
            .map(ScalarValue::as_i64)
            .collect()
    };
    let read: Vec<&teistro::Dispositions> = expected.iter().map(|one| &one.dispositions).collect();
    let ids = |grahas: &mut dyn Iterator<Item = teistro::catalogue::Graha>| -> Vec<i64> {
        grahas.map(|g| i64::from(g.id())).collect()
    };
    assert_eq!(
        column("dispositions", "final_present"),
        read.iter()
            .map(|one| i64::from(one.final_dispositor.is_some()))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        column("dispositions", "end_count"),
        read.iter()
            .map(|one| i64::try_from(one.ends.len()).unwrap())
            .collect::<Vec<_>>()
    );
    let chains: Vec<&teistro::DispositorChain> = read.iter().flat_map(|one| &one.chains).collect();
    assert_eq!(chains.len(), 14, "seven a chart");
    assert_eq!(
        column("dispositor_chains", "planet"),
        ids(&mut chains.iter().map(|c| c.planet))
    );
    assert_eq!(
        column("dispositor_chains", "step_count"),
        chains
            .iter()
            .map(|c| i64::try_from(c.dispositors.len()).unwrap())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        column("dispositor_chains", "end"),
        read.iter()
            .flat_map(|one| {
                one.chains.iter().map(|c| {
                    i64::try_from(one.ends.iter().position(|end| *end == c.end).unwrap()).unwrap()
                })
            })
            .collect::<Vec<_>>()
    );
    assert_eq!(
        column("dispositor_steps", "graha"),
        ids(&mut chains.iter().flat_map(|c| c.dispositors.iter().copied()))
    );
    let ends: Vec<&teistro::ChainEnd> = read.iter().flat_map(|one| &one.ends).collect();
    let members = |end: &teistro::ChainEnd| -> Vec<teistro::catalogue::Graha> {
        match end {
            teistro::ChainEnd::OwnSign(planet) => vec![*planet],
            teistro::ChainEnd::Cycle(planets) => planets.clone(),
            _ => unreachable!("the two ends the façade has"),
        }
    };
    assert_eq!(
        column("dispositor_ends", "kind"),
        ends.iter()
            .map(|end| i64::from(matches!(end, teistro::ChainEnd::Cycle(_))))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        column("dispositor_ends", "member_count"),
        ends.iter()
            .map(|end| i64::try_from(members(end).len()).unwrap())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        column("dispositor_end_members", "graha"),
        ids(&mut ends.iter().flat_map(|end| members(end)))
    );

    // None asked: every section empty.
    let (status, mut blob) = found(&request(ptr::null()));
    assert_eq!(status, Status::Ok);
    // SAFETY: the library wrote `len` bytes.
    let bytes = unsafe { core::slice::from_raw_parts(blob.data, blob.len) }.to_vec();
    // SAFETY: a descriptor the library wrote.
    unsafe { ts_blob_free(&raw mut blob) };
    let reader = Reader::parse(&bytes, &schema).unwrap();
    assert_eq!(reader.column("dignities", "sect").unwrap().len(), 0);
    assert_eq!(reader.column("dignity_planets", "planet").unwrap().len(), 0);
    assert_eq!(
        reader.column("dignity_receptions", "first").unwrap().len(),
        0
    );
    for (section, name) in [
        ("dispositions", "end_count"),
        ("dispositor_chains", "planet"),
        ("dispositor_steps", "graha"),
        ("dispositor_ends", "kind"),
        ("dispositor_end_members", "graha"),
    ] {
        assert_eq!(reader.column(section, name).unwrap().len(), 0, "{section}");
    }

    // A refusal names the field the caller wrote.
    let typo = CString::new(r#"{"scores":{"peregrin":0}}"#).unwrap();
    let (status, _) = found(&request(typo.as_ptr()));
    assert_eq!(status, Status::InvalidArg);
    assert_eq!(
        ctx.last_error().2.as_deref(),
        Some("dignities.scores.peregrin")
    );
}

/// A value of a chart's fortitudes the `fortitudes` row carries, as
/// `a_chart_request_answers_the_fortitudes` reads each column.
type ReadsSky = fn(&teistro::Fortitudes) -> f64;

/// A value of a planet's accidents the `fortitude_planets` row carries.
type ReadsPlanet = fn(&teistro::PlanetAccidents) -> i64;

/// The accidental fortitudes cross: a request's `fortitudes_json` answers
/// the essential half in the dignity sections and the accidental half in
/// `fortitudes`, `fortitude_houses`, `fortitude_planets` and
/// `fortitude_accidents`, each cell the façade's own to the bit; asking
/// for the dignities twice is refused, and so is a misspelt rule
/// (`03-design/essential-dignities.md` §Accidental fortitudes).
#[test]
#[allow(clippy::too_many_lines, reason = "one request, every section it fills")]
fn a_chart_request_answers_the_fortitudes() {
    use teistro_ffi::chart::{
        TsAccident, TsFortuneRule, TsPartile, TsPlaceReading, TsSectRule, TsSiege,
    };

    let ctx = Ctx::with_ephemeris(
        0,
        TsEphemeris::Builtin,
        Some("conformance-baseline"),
        None,
        None,
    )
    .unwrap();
    let instants = [2_460_676.5, 2_460_676.75];
    let text = r#"{"dignities":{"sectRule":"DAYLIGHT"},"rules":{"beamsDeg":15,"partile":{"WITHIN":{"orbDeg":1}},"siege":{"WITHIN":{"spanDeg":30}}},"scores":{"regulus":5,"houses":[5,3,1,4,3,-2,4,-2,2,5,4,-5]},"almuten":{"place":"SIGN","fortune":"REVERSED_BY_NIGHT"}}"#;
    let base = sized(
        TsChartRequest {
            instants: instants.as_ptr(),
            instant_count: instants.len(),
            latitude_deg: 27.7172,
            longitude_deg: 85.324,
            utc_offset_seconds: 20_700,
            ..TsChartRequest::default()
        },
        |r, s| r.struct_size = s,
    );
    let found = |asked: &TsChartRequest| {
        let mut blob = TsBlob::empty();
        // SAFETY: a live context, a valid request and a valid slot.
        let status = unsafe { ts_chart_found(ctx.handle, asked, &raw mut blob) };
        let bytes = (status == Status::Ok).then(|| {
            // SAFETY: the library wrote `len` bytes.
            unsafe { core::slice::from_raw_parts(blob.data, blob.len) }.to_vec()
        });
        // SAFETY: a descriptor the library wrote, or the empty one.
        unsafe { ts_blob_free(&raw mut blob) };
        (status, bytes)
    };
    let json = CString::new(text).unwrap();
    let (status, bytes) = found(&TsChartRequest {
        fortitudes_json: json.as_ptr(),
        ..base
    });
    assert_eq!(status, Status::Ok, "{:?}", ctx.last_error());
    let bytes = bytes.unwrap();
    let schema = schemas::charts();
    let reader = Reader::parse(&bytes, &schema).unwrap();

    // The façade's own reading of the same charts.
    let sdk = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .profile("conformance-baseline")
        .build()
        .unwrap();
    let place = teistro::quantity::Place::try_from_degrees(27.7172, 85.324, 0.0).unwrap();
    let clock = teistro::UtcOffset::try_from_seconds(20_700).unwrap();
    let natal = sdk
        .chart()
        .readings(
            &instants.map(teistro::quantity::JulianDay::<teistro::quantity::Utc>::literal),
            &teistro::ChartRequest::at(place, clock),
        )
        .unwrap()
        .value;
    let asked = teistro::FortitudeRequest::from_json(text).unwrap();
    let expected: Vec<teistro::Fortitudes> = natal
        .iter()
        .map(|document| sdk.chart().fortitudes(document, &asked).unwrap())
        .collect();
    let ints = |section: &str, name: &str| -> Vec<i64> {
        reader
            .column(section, name)
            .unwrap()
            .into_iter()
            .map(ScalarValue::as_i64)
            .collect()
    };
    let bits = |section: &str, name: &str| -> Vec<u64> {
        reader
            .column(section, name)
            .unwrap()
            .into_iter()
            .map(|cell| cell.as_f64().to_bits())
            .collect()
    };
    let code = |value: u8| i64::from(value);

    // The essential half, in the dignity sections, from the fortitudes'
    // own request.
    assert_eq!(
        ints("dignities", "sect_rule"),
        vec![code(TsSectRule::Daylight as u8); 2]
    );
    let essential: Vec<&teistro::PlanetDignity> = expected
        .iter()
        .flat_map(|one| one.dignities.planets.iter())
        .collect();
    assert_eq!(
        ints("dignity_planets", "score"),
        essential
            .iter()
            .map(|at| i64::from(at.score))
            .collect::<Vec<_>>()
    );

    // A row a chart: the sky as read and the rules as applied.
    assert_eq!(
        ints("fortitudes", "houses"),
        expected
            .iter()
            .map(|one| i64::from(one.sky.houses.id()))
            .collect::<Vec<_>>()
    );
    let sky: [(&str, ReadsSky); 12] = [
        ("ascendant", |one| one.sky.ascendant_deg),
        ("midheaven", |one| one.sky.midheaven_deg),
        ("fortune", |one| one.almutens.fortune_deg),
        ("north_node", |one| one.sky.north_node_deg),
        ("regulus", |one| one.sky.regulus_deg),
        ("spica", |one| one.sky.spica_deg),
        ("algol", |one| one.sky.algol_deg),
        ("combustion_orb", |one| one.rules.combustion_deg),
        ("beams_orb", |one| one.rules.beams_deg),
        ("cazimi_orb", |one| one.rules.cazimi_deg),
        ("cusp_orb", |one| one.rules.cusp_orb_deg),
        ("star_orb", |one| one.rules.star_orb_deg),
    ];
    for (name, of) in sky {
        assert_eq!(
            bits("fortitudes", name),
            expected
                .iter()
                .map(|one| of(one).to_bits())
                .collect::<Vec<_>>(),
            "{name}"
        );
    }
    assert_eq!(bits("fortitudes", "beams_orb"), vec![15.0_f64.to_bits(); 2]);
    assert_eq!(ints("fortitudes", "combustion_in_sign"), [1, 1]);
    assert_eq!(
        ints("fortitudes", "partile"),
        vec![code(TsPartile::Within as u8); 2]
    );
    assert_eq!(
        bits("fortitudes", "partile_orb"),
        vec![1.0_f64.to_bits(); 2]
    );
    assert_eq!(
        ints("fortitudes", "siege"),
        vec![code(TsSiege::Within as u8); 2]
    );
    assert_eq!(
        bits("fortitudes", "siege_span"),
        vec![30.0_f64.to_bits(); 2]
    );
    assert_eq!(
        ints("fortitudes", "almuten_place"),
        vec![code(TsPlaceReading::Sign as u8); 2]
    );
    assert_eq!(
        ints("fortitudes", "almuten_fortune"),
        vec![code(TsFortuneRule::ReversedByNight as u8); 2]
    );
    let lines = asked.scores();
    for (name, worth) in [
        ("score_direct", lines.direct),
        ("score_superior_oriental", lines.superior_oriental),
        ("score_inferior_oriental", lines.inferior_oriental),
        ("score_under_beams", lines.under_beams),
        ("score_square_malefic", lines.square_malefic),
        ("score_regulus", 5),
        ("score_algol", lines.algol),
    ] {
        assert_eq!(
            ints("fortitudes", name),
            vec![i64::from(worth); 2],
            "{name}"
        );
    }
    assert_eq!(ints("fortitudes", "score_regulus"), [5, 5], "asked for");
    assert_eq!(
        ints("fortitudes", "score_spica"),
        [5, 5],
        "Lilly's, left out"
    );

    // Twelve houses a chart.
    assert_eq!(
        bits("fortitude_houses", "cusp"),
        expected
            .iter()
            .flat_map(|one| one.sky.cusps_deg.map(f64::to_bits))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        ints("fortitude_houses", "score"),
        expected
            .iter()
            .flat_map(|one| one.scores.houses.map(i64::from))
            .collect::<Vec<_>>()
    );
    assert_eq!(&ints("fortitude_houses", "score")[..3], [5, 3, 1]);
    for (k, name) in [
        "saturn", "jupiter", "mars", "sun", "venus", "mercury", "moon",
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(
            ints("fortitude_houses", &format!("almuten_{name}")),
            expected
                .iter()
                .flat_map(|one| one.almutens.houses.map(|house| i64::from(house.totals[k])))
                .collect::<Vec<_>>(),
            "{name}"
        );
    }

    // Seven planets a chart, and their accidents, ragged.
    let planets: Vec<(&teistro::Fortitudes, usize, &teistro::PlanetAccidents)> = expected
        .iter()
        .flat_map(|one| {
            one.planets
                .iter()
                .enumerate()
                .map(move |(k, at)| (one, k, at))
        })
        .collect();
    let planet = |name: &str| ints("fortitude_planets", name);
    assert_eq!(
        planet("planet"),
        planets
            .iter()
            .map(|(_, _, at)| i64::from(at.planet.id()))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        bits("fortitude_planets", "speed"),
        planets
            .iter()
            .map(|(one, k, _)| one.sky.speeds_deg_per_day[*k].to_bits())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        bits("fortitude_planets", "mean_motion"),
        planets
            .iter()
            .map(|(one, k, _)| one.rules.mean_motion_deg[*k].to_bits())
            .collect::<Vec<_>>()
    );
    let per: [(&str, ReadsPlanet); 4] = [
        ("house", |at| i64::from(at.house.get())),
        ("fortitude", |at| i64::from(at.fortitude)),
        ("debility", |at| i64::from(at.debility)),
        ("accident_count", |at| {
            i64::try_from(at.accidents.len()).unwrap()
        }),
    ];
    for (name, of) in per {
        assert_eq!(
            planet(name),
            planets.iter().map(|(_, _, at)| of(at)).collect::<Vec<_>>(),
            "{name}"
        );
    }
    assert_eq!(
        planet("places"),
        planets
            .iter()
            .map(|(one, k, _)| i64::from(one.almutens.places.totals[*k]))
            .collect::<Vec<_>>()
    );
    let accidents: Vec<(
        &teistro::Fortitudes,
        &teistro::PlanetAccidents,
        teistro::Accident,
    )> = planets
        .iter()
        .flat_map(|&(one, _, at)| at.accidents.iter().map(move |&line| (one, at, line)))
        .collect();
    assert!(!accidents.is_empty(), "two charts with no accident at all");
    assert_eq!(
        ints("fortitude_accidents", "accident"),
        accidents
            .iter()
            .map(|(_, _, line)| code(TsAccident::of(*line).unwrap() as u8))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        ints("fortitude_accidents", "points"),
        accidents
            .iter()
            .map(|(one, at, line)| i64::from(one.scores.points(at.planet, *line)))
            .collect::<Vec<_>>()
    );

    // None asked: every section empty.
    let (status, bytes) = found(&base);
    assert_eq!(status, Status::Ok);
    let bytes = bytes.unwrap();
    let reader = Reader::parse(&bytes, &schema).unwrap();
    for (section, column) in [
        ("fortitudes", "houses"),
        ("fortitude_houses", "cusp"),
        ("fortitude_planets", "planet"),
        ("fortitude_accidents", "accident"),
        ("dignity_planets", "planet"),
    ] {
        assert_eq!(
            reader.column(section, column).unwrap().len(),
            0,
            "{section}"
        );
    }

    // The essential dignities asked for twice are refused, by the record
    // that should move.
    let dignities = CString::new("{}").unwrap();
    let (status, _) = found(&TsChartRequest {
        dignities_json: dignities.as_ptr(),
        fortitudes_json: json.as_ptr(),
        ..base
    });
    assert_eq!(status, Status::InvalidArg);
    assert_eq!(ctx.last_error().2.as_deref(), Some("dignities"));

    // A refusal names the field the caller wrote, a misspelt one or one
    // out of range.
    for (text, field) in [
        (r#"{"rules":{"beamDeg":15}}"#, "fortitudes.rules.beamDeg"),
        (r#"{"rules":{"beamsDeg":-1}}"#, "fortitudes.rules.beamsDeg"),
    ] {
        let refused = CString::new(text).unwrap();
        let (status, _) = found(&TsChartRequest {
            fortitudes_json: refused.as_ptr(),
            ..base
        });
        assert_eq!(status, Status::InvalidArg, "{text}");
        assert_eq!(ctx.last_error().2.as_deref(), Some(field));
    }
}

/// The lots cross: a request's `lots_json` answers every chart's sect and
/// rules in `lots` and its fourteen lots in `lot_places`, each cell the
/// façade's own to the bit; none asked is an empty section, and a
/// misspelt rule is refused by its field (`03-design/hellenistic-lots.md`).
#[test]
fn a_chart_request_answers_the_lots() {
    use teistro_ffi::chart::{TsFortuneRule, TsLot, TsSect};

    let ctx = Ctx::with_ephemeris(
        0,
        TsEphemeris::Builtin,
        Some("conformance-baseline"),
        None,
        None,
    )
    .unwrap();
    // Kathmandu, a day and a night in late December 2024.
    let instants = [2_460_676.5, 2_460_676.75];
    let base = chart_request(&instants, (27.7172, 85.324), 20_700);
    let text = r#"{"fortune":"REVERSED_WHILE_MOON_UP"}"#;
    let json = CString::new(text).unwrap();
    let bytes = chart_blob(
        &ctx,
        &TsChartRequest {
            lots_json: json.as_ptr(),
            ..base
        },
    )
    .unwrap_or_else(|status| panic!("{status:?}: {:?}", ctx.last_error()));
    let schema = schemas::charts();
    let reader = Reader::parse(&bytes, &schema).unwrap();

    let sdk = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .profile("conformance-baseline")
        .build()
        .unwrap();
    let place = teistro::quantity::Place::try_from_degrees(27.7172, 85.324, 0.0).unwrap();
    let clock = teistro::UtcOffset::try_from_seconds(20_700).unwrap();
    let natal = sdk
        .chart()
        .readings(
            &instants.map(teistro::quantity::JulianDay::<teistro::quantity::Utc>::literal),
            &teistro::ChartRequest::at(place, clock),
        )
        .unwrap()
        .value;
    let asked = teistro::LotRequest::from_json(text).unwrap();
    let expected: Vec<teistro::LotReading> = natal
        .iter()
        .map(|document| {
            sdk.chart()
                .lots_with_request(document, &teistro::Lot::ALL, asked)
                .unwrap()
        })
        .collect();
    let ints = |section: &str, name: &str| -> Vec<i64> {
        reader
            .column(section, name)
            .unwrap()
            .into_iter()
            .map(ScalarValue::as_i64)
            .collect()
    };
    let code = |value: u8| i64::from(value);

    // A row a chart: the sect, the rules and whether Fortune reversed.
    assert_eq!(
        ints("lots", "sect"),
        expected
            .iter()
            .map(|one| code(TsSect::from(one.sect) as u8))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        ints("lots", "fortune"),
        vec![code(TsFortuneRule::ReversedWhileMoonUp as u8); 2]
    );
    assert_eq!(
        ints("lots", "fortune_reversed"),
        expected
            .iter()
            .map(|one| i64::from(one.fortune_reversed))
            .collect::<Vec<_>>()
    );
    // Fourteen rows a chart, each the façade's to the bit.
    let placed: Vec<&teistro::PlacedLot> = expected.iter().flat_map(|one| &one.lots).collect();
    assert_eq!(placed.len(), 28);
    assert_eq!(
        ints("lot_places", "lot"),
        placed
            .iter()
            .map(|one| code(TsLot::of(one.lot).unwrap() as u8))
            .collect::<Vec<_>>()
    );
    let longitudes: Vec<u64> = reader
        .column("lot_places", "longitude_deg")
        .unwrap()
        .into_iter()
        .map(|cell| cell.as_f64().to_bits())
        .collect();
    assert_eq!(
        longitudes,
        placed
            .iter()
            .map(|one| one.place.longitude_deg.to_bits())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        ints("lot_places", "sign"),
        placed
            .iter()
            .map(|one| i64::from(one.place.sign.id()))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        ints("lot_places", "lord"),
        placed
            .iter()
            .map(|one| i64::from(one.place.lord.id()))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        ints("lot_places", "house"),
        placed
            .iter()
            .map(|one| i64::from(one.place.house.get()))
            .collect::<Vec<_>>()
    );

    // None asked is empty sections.
    let bytes = chart_blob(&ctx, &base).unwrap();
    let reader = Reader::parse(&bytes, &schema).unwrap();
    assert_eq!(reader.column("lots", "sect").unwrap().len(), 0);
    assert_eq!(reader.column("lot_places", "lot").unwrap().len(), 0);

    // A misspelt rule is refused by the field the caller wrote.
    let refused = CString::new(r#"{"fortuna":"DAY_AND_NIGHT"}"#).unwrap();
    let status = chart_blob(
        &ctx,
        &TsChartRequest {
            lots_json: refused.as_ptr(),
            ..base
        },
    )
    .unwrap_err();
    assert_eq!(status, Status::InvalidArg);
    assert_eq!(ctx.last_error().2.as_deref(), Some("lots.fortuna"));
}

/// The considerations cross: a request's `considerations_json` answers
/// every chart's clauses in `considerations`, the Moon's two perfections
/// in `consideration_perfections` and the orbs in `consideration_orbs`,
/// each cell the façade's own to the bit, read from the request's own
/// fortitudes; none asked is an empty section, and a rule out of range is
/// refused by its field (`03-design/hellenistic-considerations.md`).
#[test]
fn a_chart_request_answers_the_considerations() {
    use teistro_ffi::chart::TsPtolemaicAspect;

    let ctx = Ctx::with_ephemeris(
        0,
        TsEphemeris::Builtin,
        Some("conformance-baseline"),
        None,
        None,
    )
    .unwrap();
    // London, every three hours over two days of January 2000: the Moon
    // both void and applying.
    let instants: Vec<f64> = (0..16).map(|k| 2_451_545.0 + f64::from(k) / 8.0).collect();
    let base = chart_request(&instants, (51.5, -0.12), 0);
    let rules_text = r#"{"moonLateFromDeg":25}"#;
    let fortitudes_text = r#"{"rules":{"combustionDeg":9}}"#;
    let rules_json = CString::new(rules_text).unwrap();
    let fortitudes_json = CString::new(fortitudes_text).unwrap();
    let bytes = chart_blob(
        &ctx,
        &TsChartRequest {
            considerations_json: rules_json.as_ptr(),
            fortitudes_json: fortitudes_json.as_ptr(),
            ..base
        },
    )
    .unwrap_or_else(|status| panic!("{status:?}: {:?}", ctx.last_error()));
    let schema = schemas::charts();
    let reader = Reader::parse(&bytes, &schema).unwrap();

    let sdk = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .profile("conformance-baseline")
        .build()
        .unwrap();
    let place = teistro::quantity::Place::try_from_degrees(51.5, -0.12, 0.0).unwrap();
    let clock = teistro::UtcOffset::try_from_seconds(0).unwrap();
    let natal = sdk
        .chart()
        .readings(
            &instants
                .iter()
                .map(|&jd| teistro::quantity::JulianDay::<teistro::quantity::Utc>::literal(jd))
                .collect::<Vec<_>>(),
            &teistro::ChartRequest::at(place, clock),
        )
        .unwrap()
        .value;
    let rules = teistro::ConsiderationRules::from_json(rules_text).unwrap();
    let fortitudes = teistro::FortitudeRequest::from_json(fortitudes_text).unwrap();
    let expected: Vec<teistro::Considerations> = natal
        .iter()
        .map(|document| {
            sdk.chart()
                .considerations(document, &fortitudes, rules)
                .unwrap()
        })
        .collect();
    let ints = |section: &str, name: &str| -> Vec<i64> {
        reader
            .column(section, name)
            .unwrap()
            .into_iter()
            .map(ScalarValue::as_i64)
            .collect()
    };
    let bits = |section: &str, name: &str| -> Vec<u64> {
        reader
            .column(section, name)
            .unwrap()
            .into_iter()
            .map(|cell| cell.as_f64().to_bits())
            .collect()
    };
    let each = |read: &dyn Fn(&teistro::Considerations) -> i64| -> Vec<i64> {
        expected.iter().map(read).collect()
    };
    let each_f = |read: &dyn Fn(&teistro::Considerations) -> f64| -> Vec<u64> {
        expected.iter().map(|one| read(one).to_bits()).collect()
    };
    let flag = |value: bool| i64::from(value);

    // A row a chart.
    assert_eq!(
        ints("considerations", "hour_lord"),
        each(&|one| i64::from(one.radicality.hour_lord.id()))
    );
    assert_eq!(
        ints("considerations", "ascendant_lord"),
        each(&|one| i64::from(one.radicality.ascendant_lord.id()))
    );
    assert_eq!(
        ints("considerations", "radical_grounds"),
        each(&|one| {
            one.radicality
                .grounds
                .iter()
                .map(|ground| {
                    1_i64 << (teistro_ffi::chart::TsRadicalGround::of(*ground).unwrap() as u8)
                })
                .sum()
        })
    );
    assert_eq!(
        ints("considerations", "ascendant_sign"),
        each(&|one| i64::from(one.ascendant.sign.id()))
    );
    assert_eq!(
        bits("considerations", "ascendant_degree"),
        each_f(&|one| one.ascendant.degree)
    );
    assert_eq!(
        ints("considerations", "ascendant_early"),
        each(&|one| flag(one.ascendant.early))
    );
    assert_eq!(
        ints("considerations", "ascendant_late"),
        each(&|one| flag(one.ascendant.late))
    );
    assert_eq!(
        ints("considerations", "short_ascension"),
        each(&|one| flag(one.ascendant.short_ascension))
    );
    assert_eq!(
        ints("considerations", "moon_sign"),
        each(&|one| i64::from(one.moon.sign.id()))
    );
    assert_eq!(
        bits("considerations", "moon_degree"),
        each_f(&|one| one.moon.degree)
    );
    assert_eq!(
        ints("considerations", "moon_late"),
        each(&|one| flag(one.moon.late))
    );
    assert_eq!(
        ints("considerations", "moon_late_sign"),
        each(&|one| flag(one.moon.late_sign))
    );
    assert_eq!(
        ints("considerations", "via_combusta"),
        each(&|one| flag(one.moon.via_combusta))
    );
    assert_eq!(
        bits("considerations", "days_in_sign"),
        each_f(&|one| one.moon.course.days_in_sign)
    );
    assert_eq!(
        ints("considerations", "eased"),
        each(&|one| flag(one.moon.course.eased))
    );
    assert_eq!(
        bits("considerations", "seventh_cusp_deg"),
        each_f(&|one| one.seventh.cusp_deg)
    );
    assert_eq!(
        ints("considerations", "seventh_lord"),
        each(&|one| i64::from(one.seventh.lord.id()))
    );
    assert_eq!(
        ints("considerations", "seventh_infortunes"),
        each(&|one| {
            one.seventh
                .infortunes_in_house
                .iter()
                .map(|graha| 1_i64 << graha.id())
                .sum()
        })
    );
    assert_eq!(
        ints("considerations", "seventh_lord_retrograde"),
        each(&|one| flag(one.seventh.lord_retrograde))
    );
    assert_eq!(
        ints("considerations", "seventh_lord_combust"),
        each(&|one| flag(one.seventh.lord_combust))
    );
    assert_eq!(
        ints("considerations", "seventh_lord_in_fall"),
        each(&|one| flag(one.seventh.lord_in_fall))
    );
    assert_eq!(
        ints("considerations", "seventh_lord_in_infortune_term"),
        each(&|one| flag(one.seventh.lord_in_infortune_term))
    );
    assert_eq!(
        ints("considerations", "seventh_lord_net"),
        each(&|one| i64::from(one.seventh.lord_net))
    );
    assert_eq!(
        ints("considerations", "saturn_house"),
        each(&|one| i64::from(one.saturn_house.get()))
    );
    assert_eq!(
        ints("considerations", "saturn_retrograde"),
        each(&|one| flag(one.saturn_retrograde))
    );
    assert_eq!(
        ints("considerations", "ascendant_lord_combust"),
        each(&|one| flag(one.ascendant_lord_combust))
    );
    assert_eq!(
        bits("considerations", "moon_late_from_deg"),
        vec![25.0_f64.to_bits(); instants.len()]
    );

    // Two perfections a chart, by the sign's end then within the moieties.
    let perfections: Vec<Option<teistro::Perfection>> = expected
        .iter()
        .flat_map(|one| [one.moon.course.next, one.moon.course.within_orb])
        .collect();
    assert!(perfections.iter().any(Option::is_some));
    assert!(
        perfections.iter().any(Option::is_none),
        "no void Moon in the batch"
    );
    assert_eq!(
        ints("consideration_perfections", "present"),
        perfections
            .iter()
            .map(|one| i64::from(one.is_some()))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        ints("consideration_perfections", "planet"),
        perfections
            .iter()
            .map(|one| one.map_or(0, |found| i64::from(found.planet.id())))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        ints("consideration_perfections", "aspect"),
        perfections
            .iter()
            .map(|one| one.map_or(0, |found| i64::from(
                TsPtolemaicAspect::of(found.aspect).unwrap() as u8
            )))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        bits("consideration_perfections", "days"),
        perfections
            .iter()
            .map(|one| one.map_or(f64::NAN, |found| found.days).to_bits())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        bits("consideration_perfections", "gap_deg"),
        perfections
            .iter()
            .map(|one| one.map_or(f64::NAN, |found| found.gap_deg).to_bits())
            .collect::<Vec<_>>()
    );
    // Seven orbs a chart, Lilly's.
    assert_eq!(
        bits("consideration_orbs", "orb_deg"),
        expected
            .iter()
            .flat_map(|one| one.rules.orbs_deg.map(f64::to_bits))
            .collect::<Vec<_>>()
    );

    // None asked is empty sections.
    let bytes = chart_blob(&ctx, &base).unwrap();
    let reader = Reader::parse(&bytes, &schema).unwrap();
    for (section, column) in [
        ("considerations", "hour_lord"),
        ("consideration_perfections", "present"),
        ("consideration_orbs", "orb_deg"),
    ] {
        assert_eq!(
            reader.column(section, column).unwrap().len(),
            0,
            "{section}"
        );
    }

    // A rule out of range is refused by the field the caller wrote.
    let refused = CString::new(r#"{"moonLateFromDeg":31}"#).unwrap();
    let status = chart_blob(
        &ctx,
        &TsChartRequest {
            considerations_json: refused.as_ptr(),
            ..base
        },
    )
    .unwrap_err();
    assert_eq!(status, Status::InvalidArg);
    assert_eq!(
        ctx.last_error().2.as_deref(),
        Some("considerations.moonLateFromDeg")
    );
}

/// The perfection crosses: a request's `perfection_json` answers every
/// chart's significators, application, separation and ways in
/// `perfection`, its impediments, translations and collections ragged by
/// that row's counts, and the orbs in `perfection_orbs`, each cell the
/// façade's own to the bit, weighed on Lilly's fortitudes when none were
/// asked; none asked is an empty section, and a request naming no
/// quesited is refused by its field (`03-design/hellenistic-perfection.md`).
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one assertion per column of five sections"
)]
fn a_chart_request_answers_the_perfection() {
    let ctx = Ctx::with_ephemeris(
        0,
        TsEphemeris::Builtin,
        Some("conformance-baseline"),
        None,
        None,
    )
    .unwrap();
    // London, every eleven days over a year: the seventh's lord changes
    // with the rising sign, and the slow planets turn.
    let instants: Vec<f64> = (0..34)
        .map(|k| 2_451_545.0 + 11.0 * f64::from(k) + f64::from(k % 5) / 7.0)
        .collect();
    let base = chart_request(&instants, (51.5, -0.12), 0);
    let asked_text = r#"{"house":7}"#;
    let asked_json = CString::new(asked_text).unwrap();
    let bytes = chart_blob(
        &ctx,
        &TsChartRequest {
            perfection_json: asked_json.as_ptr(),
            ..base
        },
    )
    .unwrap_or_else(|status| panic!("{status:?}: {:?}", ctx.last_error()));
    let schema = schemas::charts();
    let reader = Reader::parse(&bytes, &schema).unwrap();

    let sdk = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .profile("conformance-baseline")
        .build()
        .unwrap();
    let place = teistro::quantity::Place::try_from_degrees(51.5, -0.12, 0.0).unwrap();
    let clock = teistro::UtcOffset::try_from_seconds(0).unwrap();
    let natal = sdk
        .chart()
        .readings(
            &instants
                .iter()
                .map(|&jd| teistro::quantity::JulianDay::<teistro::quantity::Utc>::literal(jd))
                .collect::<Vec<_>>(),
            &teistro::ChartRequest::at(place, clock),
        )
        .unwrap()
        .value;
    let asked = teistro::PerfectionRequest::from_json(asked_text).unwrap();
    let lilly = teistro::FortitudeRequest::default();
    let expected: Vec<teistro::Matter> = natal
        .iter()
        .map(|document| sdk.chart().perfection(document, &lilly, &asked).unwrap())
        .collect();
    let ints = |section: &str, name: &str| -> Vec<i64> {
        reader
            .column(section, name)
            .unwrap()
            .into_iter()
            .map(ScalarValue::as_i64)
            .collect()
    };
    let bits = |section: &str, name: &str| -> Vec<u64> {
        reader
            .column(section, name)
            .unwrap()
            .into_iter()
            .map(|cell| cell.as_f64().to_bits())
            .collect()
    };
    let dignity = |d: teistro::EssentialDignity| -> i64 {
        [
            d.house,
            d.exaltation,
            d.triplicity,
            d.term,
            d.face,
            d.detriment,
            d.fall,
        ]
        .into_iter()
        .enumerate()
        .map(|(n, flag)| i64::from(flag) << n)
        .sum()
    };
    let graha = |g: Graha| i64::from(g.id());
    let aspect = |a: teistro::PtolemaicAspect| {
        i64::from(teistro_ffi::chart::TsPtolemaicAspect::of(a).unwrap() as u8)
    };
    let flag = |value: bool| i64::from(value);
    let each = |read: &dyn Fn(&teistro::Matter) -> i64| -> Vec<i64> {
        expected.iter().map(read).collect()
    };
    let each_f = |read: &dyn Fn(&teistro::Matter) -> f64| -> Vec<u64> {
        expected.iter().map(|one| read(one).to_bits()).collect()
    };
    let nan = f64::NAN;

    // A row a chart.
    assert_eq!(
        ints("perfection", "querent"),
        each(&|one| graha(one.querent))
    );
    assert_eq!(
        ints("perfection", "quesited"),
        each(&|one| graha(one.quesited))
    );
    assert_eq!(
        bits("perfection", "horizon_days"),
        each_f(&|one| one.horizon_days)
    );
    assert_eq!(bits("perfection", "horizon_rule_days"), each_f(&|_| nan));
    assert_eq!(ints("perfection", "within_sign_rule"), each(&|_| 1));
    assert_eq!(
        ints("perfection", "application_present"),
        each(&|one| flag(one.application.is_some()))
    );
    assert_eq!(
        ints("perfection", "application_aspect"),
        each(&|one| one.application.map_or(0, |a| aspect(a.aspect)))
    );
    assert_eq!(
        bits("perfection", "application_days"),
        each_f(&|one| one.application.map_or(nan, |a| a.days))
    );
    assert_eq!(
        ints("perfection", "applying"),
        each(&|one| one.application.map_or(0, |a| graha(a.applying)))
    );
    assert_eq!(
        ints("perfection", "application_kind"),
        each(&|one| {
            one.application.map_or(0, |a| {
                i64::from(teistro_ffi::chart::TsApplicationKind::of(a.kind).unwrap() as u8)
            })
        })
    );
    assert_eq!(
        bits("perfection", "gap_deg"),
        each_f(&|one| one.application.map_or(nan, |a| a.gap_deg))
    );
    assert_eq!(
        ints("perfection", "within_moieties"),
        each(&|one| one.application.map_or(0, |a| flag(a.within_moieties)))
    );
    assert_eq!(
        ints("perfection", "separation_present"),
        each(&|one| flag(one.separation.is_some()))
    );
    assert_eq!(
        ints("perfection", "separation_aspect"),
        each(&|one| one.separation.map_or(0, |a| aspect(a.aspect)))
    );
    assert_eq!(
        bits("perfection", "separation_past_deg"),
        each_f(&|one| one.separation.map_or(nan, |a| a.past_deg))
    );
    assert_eq!(
        ints("perfection", "querent_house"),
        each(&|one| i64::from(one.ways.querent.house.get()))
    );
    assert_eq!(
        ints("perfection", "querent_dignity"),
        each(&|one| dignity(one.ways.querent.dignity))
    );
    assert_eq!(
        ints("perfection", "quesited_house"),
        each(&|one| i64::from(one.ways.quesited.house.get()))
    );
    assert_eq!(
        ints("perfection", "quesited_dignity"),
        each(&|one| dignity(one.ways.quesited.dignity))
    );
    assert_eq!(
        ints("perfection", "mutual_by_house"),
        each(&|one| flag(one.ways.mutual_by_house))
    );
    assert_eq!(
        ints("perfection", "infortunes_between"),
        each(&|one| {
            one.ways
                .infortunes_between
                .iter()
                .map(|g| 1 << g.id())
                .sum()
        })
    );
    assert_eq!(
        ints("perfection", "moon_relays"),
        each(&|one| flag(one.ways.moon_relays))
    );
    assert_eq!(
        ints("perfection", "quesited_in_ascendant"),
        each(&|one| flag(one.ways.quesited_in_ascendant))
    );
    assert_eq!(
        ints("perfection", "ways_held"),
        each(&|one| {
            one.ways
                .held
                .iter()
                .map(|way| 1 << (teistro_ffi::chart::TsWay::of(*way).unwrap() as u8))
                .sum()
        })
    );
    for (column, read) in [
        (
            "impediment_count",
            (|one: &teistro::Matter| one.impediments.len()) as fn(&teistro::Matter) -> usize,
        ),
        ("translation_count", |one| one.translations.len()),
        ("collection_count", |one| one.collections.len()),
    ] {
        assert_eq!(
            ints("perfection", column),
            each(&|one| i64::try_from(read(one)).unwrap()),
            "{column}"
        );
    }

    // Ragged under the row: every chart's in turn.
    let impediments: Vec<&teistro::Impediment> =
        expected.iter().flat_map(|one| &one.impediments).collect();
    let translations: Vec<&teistro::Translation> =
        expected.iter().flat_map(|one| &one.translations).collect();
    let collections: Vec<&teistro::Collection> =
        expected.iter().flat_map(|one| &one.collections).collect();
    assert!(
        !impediments.is_empty() && !translations.is_empty() && !collections.is_empty(),
        "the sweep reaches impediments, translations and collections"
    );
    assert_eq!(
        ints("perfection_impediments", "kind"),
        impediments
            .iter()
            .map(|i| i64::from(teistro_ffi::chart::TsImpedimentKind::of(i.kind).unwrap() as u8))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        ints("perfection_impediments", "significator"),
        impediments
            .iter()
            .map(|i| graha(i.significator))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        ints("perfection_impediments", "third_present"),
        impediments
            .iter()
            .map(|i| flag(i.third.is_some()))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        ints("perfection_impediments", "third"),
        impediments
            .iter()
            .map(|i| i.third.map_or(0, graha))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        ints("perfection_impediments", "aspect"),
        impediments
            .iter()
            .map(|i| aspect(i.aspect))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        bits("perfection_impediments", "days"),
        impediments
            .iter()
            .map(|i| i.days.to_bits())
            .collect::<Vec<_>>()
    );
    for (column, read) in [
        (
            "translator",
            &(|t: &teistro::Translation| graha(t.translator))
                as &dyn Fn(&teistro::Translation) -> i64,
        ),
        ("from", &|t| graha(t.from)),
        ("to", &|t| graha(t.to)),
        ("separating_aspect", &|t| aspect(t.separating.aspect)),
        ("aspect", &|t| aspect(t.aspect)),
        ("received", &|t| dignity(t.received)),
    ] {
        assert_eq!(
            ints("perfection_translations", column),
            translations.iter().map(|t| read(t)).collect::<Vec<_>>(),
            "{column}"
        );
    }
    assert_eq!(
        bits("perfection_translations", "separating_past_deg"),
        translations
            .iter()
            .map(|t| t.separating.past_deg.to_bits())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        bits("perfection_translations", "days"),
        translations
            .iter()
            .map(|t| t.days.to_bits())
            .collect::<Vec<_>>()
    );
    for (column, read) in [
        (
            "collector",
            &(|c: &teistro::Collection| graha(c.collector)) as &dyn Fn(&teistro::Collection) -> i64,
        ),
        ("from_querent_aspect", &|c| aspect(c.from_querent.aspect)),
        ("from_quesited_aspect", &|c| aspect(c.from_quesited.aspect)),
        ("collector_in_querent", &|c| dignity(c.collector_in_querent)),
        ("collector_in_quesited", &|c| {
            dignity(c.collector_in_quesited)
        }),
        ("querent_in_collector", &|c| dignity(c.querent_in_collector)),
        ("quesited_in_collector", &|c| {
            dignity(c.quesited_in_collector)
        }),
    ] {
        assert_eq!(
            ints("perfection_collections", column),
            collections.iter().map(|c| read(c)).collect::<Vec<_>>(),
            "{column}"
        );
    }
    for (column, read) in [
        (
            "from_querent_days",
            (|c: &teistro::Collection| c.from_querent.days) as fn(&teistro::Collection) -> f64,
        ),
        ("from_quesited_days", |c| c.from_quesited.days),
    ] {
        assert_eq!(
            bits("perfection_collections", column),
            collections
                .iter()
                .map(|c| read(c).to_bits())
                .collect::<Vec<_>>(),
            "{column}"
        );
    }

    // Seven orbs a chart, Lilly's.
    assert_eq!(
        bits("perfection_orbs", "orb_deg"),
        expected
            .iter()
            .flat_map(|_| asked.rules.orbs_deg)
            .map(f64::to_bits)
            .collect::<Vec<_>>()
    );

    // Every contact inside the horizon, as asked, is the flag cleared
    // and no fewer impediments.
    let every = CString::new(r#"{"house":7,"rules":{"withinSign":false}}"#).unwrap();
    let bytes = chart_blob(
        &ctx,
        &TsChartRequest {
            perfection_json: every.as_ptr(),
            ..base
        },
    )
    .unwrap();
    let wider = Reader::parse(&bytes, &schema).unwrap();
    let column = |reader: &Reader<'_, '_>, name: &str| -> Vec<i64> {
        reader
            .column("perfection", name)
            .unwrap()
            .into_iter()
            .map(ScalarValue::as_i64)
            .collect()
    };
    assert!(
        column(&wider, "within_sign_rule")
            .iter()
            .all(|&flag| flag == 0)
    );
    let counted = |reader: &Reader<'_, '_>| column(reader, "impediment_count").iter().sum::<i64>();
    assert!(counted(&wider) > counted(&reader), "{}", counted(&reader));

    // None asked is every section empty.
    let bytes = chart_blob(&ctx, &base).unwrap();
    let reader = Reader::parse(&bytes, &schema).unwrap();
    for (section, column) in [
        ("perfection", "querent"),
        ("perfection_impediments", "kind"),
        ("perfection_translations", "translator"),
        ("perfection_collections", "collector"),
        ("perfection_orbs", "orb_deg"),
    ] {
        assert_eq!(
            reader.column(section, column).unwrap().len(),
            0,
            "{section}"
        );
    }

    // A request naming no quesited is refused by the field it lacks.
    let refused = CString::new("{}").unwrap();
    let status = chart_blob(
        &ctx,
        &TsChartRequest {
            perfection_json: refused.as_ptr(),
            ..base
        },
    )
    .unwrap_err();
    assert_eq!(status, Status::InvalidArg);
    assert_eq!(ctx.last_error().2.as_deref(), Some("perfection.quesited"));
}

/// The lots record also sets the rules releasing reads its lots under: a
/// night birth whose Fortune moves sign under Lilly's rule releases from
/// where Lilly puts it, as the façade's `with_lot_rules` does
/// (`03-design/hellenistic-time-lords.md`).
#[test]
fn a_lots_record_sets_the_lots_releasing_starts_from() {
    let ctx = Ctx::with_ephemeris(
        0,
        TsEphemeris::Builtin,
        Some("conformance-baseline"),
        None,
        None,
    )
    .unwrap();
    // 1 January 2000, 18:00 UTC: night in London.
    let instants = [2_451_545.25];
    let dashas = [DashaSystem::ReleasingFortune.id()];
    let base = TsChartRequest {
        dashas: dashas.as_ptr(),
        dasha_count: dashas.len(),
        ..chart_request(&instants, (51.5, -0.12), 0)
    };
    let schema = schemas::charts();
    let first_sign = |lots_json: *const core::ffi::c_char| {
        let bytes = chart_blob(&ctx, &TsChartRequest { lots_json, ..base })
            .unwrap_or_else(|status| panic!("{status:?}: {:?}", ctx.last_error()));
        let reader = Reader::parse(&bytes, &schema).unwrap();
        reader.column("dasha_periods", "sign").unwrap()[0].as_i64()
    };

    let sdk = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .profile("conformance-baseline")
        .build()
        .unwrap();
    let place = teistro::quantity::Place::try_from_degrees(51.5, -0.12, 0.0).unwrap();
    let facade = |rules: teistro::LotRequest| {
        let request = teistro::ChartRequest::at(place, teistro::UtcOffset::UTC)
            .with_dashas([DashaSystem::ReleasingFortune])
            .with_lot_rules(rules);
        let document = sdk
            .chart()
            .reading(
                teistro::quantity::JulianDay::<teistro::quantity::Utc>::literal(instants[0]),
                &request,
            )
            .unwrap()
            .value;
        i64::from(document.dashas[0].start_sign().unwrap().id())
    };
    let lilly = teistro::LotRequest::VALENS.with_fortune(teistro::FortuneRule::DayAndNight);
    let text = CString::new(r#"{"fortune":"DAY_AND_NIGHT"}"#).unwrap();
    assert_ne!(
        facade(lilly),
        facade(teistro::LotRequest::VALENS),
        "the test must bite"
    );
    assert_eq!(first_sign(text.as_ptr()), facade(lilly));
    assert_eq!(first_sign(ptr::null()), facade(teistro::LotRequest::VALENS));
}

/// KP crosses: a request's `kp_json` answers every chart's reading as
/// canonical JSON in the `kp` section, the façade's own reading on the
/// chart request's clock unless the record names one, spelled as the
/// section's description says; none asked is an empty section, and a
/// refusal names the field the caller wrote (`03-design/kp.md`).
#[test]
fn a_chart_request_answers_kp() {
    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, Some("kp-default"), None, None).unwrap();
    let births = [2_447_995.489_583_333_5, 2_451_545.0];
    let text = r#"{"number":74}"#;
    let json = CString::new(text).unwrap();
    let request = sized(
        TsChartRequest {
            instants: births.as_ptr(),
            instant_count: births.len(),
            latitude_deg: 13.08,
            longitude_deg: 80.27,
            altitude_m: 6.0,
            utc_offset_seconds: 19_800,
            kp_json: json.as_ptr(),
            ..TsChartRequest::default()
        },
        |r, s| r.struct_size = s,
    );
    let section = |asked: &TsChartRequest| {
        let mut blob = TsBlob::empty();
        // SAFETY: a live context, a valid request and a valid slot.
        let status = unsafe { ts_chart_found(ctx.handle, asked, &raw mut blob) };
        assert_eq!(status, Status::Ok, "{:?}", ctx.last_error());
        // SAFETY: the library wrote `len` bytes.
        let bytes = unsafe { core::slice::from_raw_parts(blob.data, blob.len) }.to_vec();
        // SAFETY: a descriptor the library wrote.
        unsafe { ts_blob_free(&raw mut blob) };
        let schema = schemas::charts();
        let reader = Reader::parse(&bytes, &schema).unwrap();
        String::from_utf8(reader.bytes("kp").unwrap().to_vec()).unwrap()
    };
    let crossed: serde_json::Value = serde_json::from_str(&section(&request)).unwrap();

    // The façade's own readings, on the chart request's clock.
    let sdk = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .profile("kp-default")
        .build()
        .unwrap();
    let place = teistro::quantity::Place::try_from_degrees(13.08, 80.27, 6.0).unwrap();
    let clock = teistro::UtcOffset::try_from_seconds(19_800).unwrap();
    let natal = sdk
        .chart()
        .readings(
            &births.map(teistro::quantity::JulianDay::<teistro::quantity::Utc>::literal),
            &teistro::ChartRequest::at(place, clock),
        )
        .unwrap()
        .value;
    let asked = teistro::KpRequest::from_json(text).unwrap().on_clock(clock);
    let expected: Vec<teistro::KpReading> = natal
        .iter()
        .map(|document| sdk.chart().kp_reading(document, &asked).unwrap())
        .collect();
    assert_eq!(crossed, serde_json::to_value(&expected).unwrap());

    // Spelled as the section says, member for member.
    let keys = |value: &serde_json::Value| {
        let mut keys: Vec<String> = value.as_object().unwrap().keys().cloned().collect();
        keys.sort();
        keys
    };
    let one = &crossed[0];
    assert_eq!(keys(one), ["chart", "ruling", "significators"]);
    assert_eq!(keys(&one["chart"]), ["cusps", "planets", "system"]);
    assert_eq!(
        keys(&one["chart"]["cusps"][0]),
        ["house", "longitude", "lords"]
    );
    assert_eq!(
        keys(&one["chart"]["planets"][0]),
        ["graha", "house", "longitude", "lords", "retrograde"]
    );
    let lords = &one["chart"]["cusps"][0]["lords"];
    assert_eq!(keys(lords), ["sign", "star", "sub", "subSub"]);
    assert_eq!(keys(&lords["sub"]), ["lord", "span"]);
    assert_eq!(keys(&lords["sub"]["span"]), ["end", "start"]);
    assert_eq!(keys(&one["significators"]), ["houses", "nodes"]);
    assert_eq!(
        keys(&one["significators"]["houses"][0]),
        [
            "aspected",
            "conjoined",
            "house",
            "inLordsStar",
            "inOccupantsStars",
            "intercepted",
            "lord",
            "occupants"
        ]
    );
    assert_eq!(
        keys(&one["significators"]["nodes"][0]),
        ["aspecting", "conjoined", "node", "signLord", "starLord"]
    );
    assert_eq!(keys(&one["ruling"]), ["rulers", "rules"]);
    assert_eq!(
        keys(&one["ruling"]["rulers"][0]),
        [
            "graha",
            "reasons",
            "rejectedBy",
            "rejectedBySub",
            "retrograde"
        ]
    );
    assert_eq!(keys(&one["ruling"]["rulers"][0]["reasons"][0]), ["kind"]);
    // The horary number's lagna, exact.
    assert_eq!(
        one["chart"]["cusps"][0]["longitude"].as_i64(),
        Some(teistro::KpNumber::new(74).unwrap().start().get())
    );

    // None asked is an empty section.
    let none = TsChartRequest {
        kp_json: ptr::null(),
        dignities_json: ptr::null(),
        fortitudes_json: ptr::null(),
        lots_json: ptr::null(),
        considerations_json: ptr::null(),
        perfection_json: ptr::null(),
        progressions_json: ptr::null(),
        western_aspects_json: ptr::null(),
        synastry_json: ptr::null(),
        parallels_json: ptr::null(),
        antiscia_json: ptr::null(),
        midpoints_json: ptr::null(),
        western_houses_json: ptr::null(),
        harmonic_json: ptr::null(),
        matching_json: ptr::null(),
        ..request
    };
    assert_eq!(section(&none), "");

    // A refusal names the field the caller wrote, under `kp`.
    let refused = |json: &str| {
        let text = CString::new(json).unwrap();
        let asked = TsChartRequest {
            kp_json: text.as_ptr(),
            dignities_json: ptr::null(),
            fortitudes_json: ptr::null(),
            lots_json: ptr::null(),
            considerations_json: ptr::null(),
            perfection_json: ptr::null(),
            progressions_json: ptr::null(),
            western_aspects_json: ptr::null(),
            synastry_json: ptr::null(),
            parallels_json: ptr::null(),
            antiscia_json: ptr::null(),
            midpoints_json: ptr::null(),
            western_houses_json: ptr::null(),
            harmonic_json: ptr::null(),
            matching_json: ptr::null(),
            ..request
        };
        let mut out = TsBlob::empty();
        // SAFETY: as above.
        let status = unsafe { ts_chart_found(ctx.handle, &raw const asked, &raw mut out) };
        assert_eq!(status, Status::InvalidArg, "{json}");
        ctx.last_error().2
    };
    assert_eq!(refused(r#"{"number":250}"#).as_deref(), Some("kp.number"));
    assert_eq!(refused(r#"{"clock":90000}"#).as_deref(), Some("kp.clock"));
}

/// A batch of none asking for the window searches is an empty blob, as a
/// batch of none is everywhere else: the façade refuses no charts by
/// `natals`, a name no caller of the boundary wrote, so the boundary asks
/// it nothing. The record is still read, so a bad one is still refused.
#[test]
fn a_batch_of_none_asking_for_the_searches_is_empty() {
    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    let hits = CString::new(r#"{"from":2460676.5,"to":2460866.5}"#).unwrap();
    let sade_sati = CString::new(r#"{"from":2460676.5}"#).unwrap();
    let request = sized(
        TsChartRequest {
            latitude_deg: 27.7172,
            longitude_deg: 85.324,
            altitude_m: 1400.0,
            utc_offset_seconds: 20_700,
            hits_json: hits.as_ptr(),
            sade_sati_json: sade_sati.as_ptr(),
            ..TsChartRequest::default()
        },
        |r, s| r.struct_size = s,
    );
    let mut blob = TsBlob::empty();
    // SAFETY: a live context, a valid request and a valid slot.
    assert_eq!(
        unsafe { ts_chart_found(ctx.handle, &raw const request, &raw mut blob) },
        Status::Ok,
        "{:?}",
        ctx.last_error()
    );
    // SAFETY: the library wrote `len` bytes.
    let bytes = unsafe { core::slice::from_raw_parts(blob.data, blob.len) }.to_vec();
    // SAFETY: a descriptor the library wrote.
    unsafe { ts_blob_free(&raw mut blob) };
    let schema = schemas::charts();
    let reader = Reader::parse(&bytes, &schema).unwrap();
    for (section, column) in [
        ("hits", "instant"),
        ("sade_sati", "reference"),
        ("sade_sati_visits", "house"),
    ] {
        assert!(
            reader.column(section, column).unwrap().is_empty(),
            "{section}"
        );
    }

    let bad = CString::new(r#"{"from":2460676.5,"spells":[1]}"#).unwrap();
    let asked = TsChartRequest {
        sade_sati_json: bad.as_ptr(),
        kp_json: ptr::null(),
        dignities_json: ptr::null(),
        fortitudes_json: ptr::null(),
        lots_json: ptr::null(),
        considerations_json: ptr::null(),
        perfection_json: ptr::null(),
        progressions_json: ptr::null(),
        western_aspects_json: ptr::null(),
        synastry_json: ptr::null(),
        parallels_json: ptr::null(),
        antiscia_json: ptr::null(),
        midpoints_json: ptr::null(),
        western_houses_json: ptr::null(),
        harmonic_json: ptr::null(),
        matching_json: ptr::null(),
        ..request
    };
    let mut out = TsBlob::empty();
    // SAFETY: as above.
    let status = unsafe { ts_chart_found(ctx.handle, &raw const asked, &raw mut out) };
    assert_eq!(status, Status::InvalidArg);
    assert_eq!(ctx.last_error().2.as_deref(), Some("sadeSati.spells"));
}

/// The annual charts cross: a request's `varsha_json` answers every chart's
/// returns in the `praveshas` section, ragged by `cast.pravesha_count`, and
/// the Sun at a return stands where it stood at birth
/// (`03-design/annual-chart.md`).
#[test]
fn a_chart_request_answers_the_annual_charts_instants() {
    let ctx = Ctx::with_ephemeris(
        0,
        TsEphemeris::Builtin,
        Some("conformance-baseline"),
        None,
        None,
    )
    .unwrap();
    let instants = [2_447_995.489_583_333_5, 2_451_545.0];
    let varsha = CString::new(r#"{"reading":"SIDEREAL","through":12}"#).unwrap();
    let request = sized(
        TsChartRequest {
            instants: instants.as_ptr(),
            instant_count: instants.len(),
            latitude_deg: 27.7172,
            longitude_deg: 85.324,
            altitude_m: 1400.0,
            utc_offset_seconds: 20_700,
            varsha_json: varsha.as_ptr(),
            ..TsChartRequest::default()
        },
        |r, s| r.struct_size = s,
    );
    let mut blob = TsBlob::empty();
    // SAFETY: a live context, a valid request and a valid slot.
    assert_eq!(
        unsafe { ts_chart_found(ctx.handle, &raw const request, &raw mut blob) },
        Status::Ok,
        "{:?}",
        ctx.last_error()
    );
    // SAFETY: the library wrote `len` bytes.
    let bytes = unsafe { core::slice::from_raw_parts(blob.data, blob.len) }.to_vec();
    // SAFETY: a descriptor the library wrote.
    unsafe { ts_blob_free(&raw mut blob) };
    let schema = schemas::charts();
    let reader = Reader::parse(&bytes, &schema).unwrap();

    // Ragged by the per-chart count, which is how a reader walks it.
    let counts = reader.column("cast", "pravesha_count").unwrap();
    assert_eq!(counts.len(), 2);
    assert!(counts.iter().all(|count| count.as_i64() == 12));
    let years = reader.column("praveshas", "year").unwrap();
    let jds = reader.column("praveshas", "jd").unwrap();
    assert_eq!(years.len(), 24, "two charts of twelve years");
    assert_eq!(jds.len(), years.len());
    // Each chart's years run 1 to 12 in order, and its returns run forward.
    for (chart, birth) in instants.iter().enumerate() {
        let at = chart * 12;
        for (year, row) in years[at..at + 12].iter().enumerate() {
            assert_eq!(row.as_i64(), i64::try_from(year).unwrap() + 1);
        }
        let first = jds[at].as_f64();
        let last = jds[at + 11].as_f64();
        assert!(first > *birth, "a return is after its birth");
        assert!(last > first, "the years run forward");
        // Eleven sidereal years between the first and the twelfth, to a
        // day: a tropical reading would be a quarter of a day short.
        let span = last - first;
        assert!((span - 11.0 * 365.2564).abs() < 1.0, "{span} days");
    }

    // Nothing asked for is nothing answered, not zeroes.
    let none = TsChartRequest {
        varsha_json: ptr::null(),
        ..request
    };
    let mut bare = TsBlob::empty();
    // SAFETY: as above.
    assert_eq!(
        unsafe { ts_chart_found(ctx.handle, &raw const none, &raw mut bare) },
        Status::Ok
    );
    // SAFETY: the library wrote `len` bytes.
    let empty = unsafe { core::slice::from_raw_parts(bare.data, bare.len) }.to_vec();
    // SAFETY: a descriptor the library wrote.
    unsafe { ts_blob_free(&raw mut bare) };
    let reader = Reader::parse(&empty, &schema).unwrap();
    assert!(
        reader.column("praveshas", "year").unwrap().is_empty(),
        "{:?}",
        reader.column("praveshas", "year").unwrap()
    );
    assert!(
        reader
            .column("cast", "pravesha_count")
            .unwrap()
            .iter()
            .all(|count| count.as_i64() == 0)
    );

    // A year outside the cap is refused from the field the caller wrote.
    let refused = |json: &str| {
        let text = CString::new(json).unwrap();
        let asked = TsChartRequest {
            varsha_json: text.as_ptr(),
            ..request
        };
        let mut out = TsBlob::empty();
        // SAFETY: as above.
        let status = unsafe { ts_chart_found(ctx.handle, &raw const asked, &raw mut out) };
        assert_eq!(status, Status::InvalidArg, "{json}");
        ctx.last_error()
    };
    let wide = refused(r#"{"reading":"SIDEREAL","through":0}"#);
    assert_eq!(wide.2.as_deref(), Some("varsha.through"), "{wide:?}");
    let typo = refused(r#"{"readng":"SIDEREAL","through":4}"#);
    assert!(
        typo.1.contains("readng") || typo.1.contains("reading"),
        "{typo:?}"
    );
}

/// A chart request for two Kathmandu births — 1990-04-11 and J2000 — with
/// the annual charts `varsha` asks for, answered as the blob's bytes or
/// the context's refusal. The annual-chart tests share it, so each says
/// only what it asks.
fn annual_blob(ctx: &Ctx, varsha: &str) -> Result<Vec<u8>, Record> {
    let instants = [2_447_995.489_583_333_5, 2_451_545.0];
    let text = CString::new(varsha).unwrap();
    let request = sized(
        TsChartRequest {
            instants: instants.as_ptr(),
            instant_count: instants.len(),
            latitude_deg: 27.7172,
            longitude_deg: 85.324,
            altitude_m: 1400.0,
            utc_offset_seconds: 20_700,
            varsha_json: text.as_ptr(),
            ..TsChartRequest::default()
        },
        |r, s| r.struct_size = s,
    );
    let mut blob = TsBlob::empty();
    // SAFETY: a live context, a valid request and a valid slot.
    let status = unsafe { ts_chart_found(ctx.handle, &raw const request, &raw mut blob) };
    if status != Status::Ok {
        return Err(ctx.last_error());
    }
    // SAFETY: the library wrote `len` bytes.
    let bytes = unsafe { core::slice::from_raw_parts(blob.data, blob.len) }.to_vec();
    // SAFETY: a descriptor the library wrote.
    unsafe { ts_blob_free(&raw mut blob) };
    Ok(bytes)
}

/// A year's own chart is founded only when `varsha_json.place` asks, at the
/// place it names, and its office-bearers come back row for row beside the
/// returns — all of them or none (`03-design/muntha.md`).
#[test]
fn a_chart_request_founds_each_years_chart_where_it_is_told() {
    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    let schema = schemas::charts();
    let ask = |json: &str| annual_blob(&ctx, json);
    let column = |bytes: &[u8], name: &str| {
        Reader::parse(bytes, &schema)
            .unwrap()
            .column("annual_charts", name)
            .unwrap()
            .iter()
            .map(|cell| cell.as_f64())
            .collect::<Vec<f64>>()
    };

    // Not asked for, none founded: the instants and nothing else.
    let unasked = ask(r#"{"through":6}"#).unwrap();
    assert!(
        column(&unasked, "lagna_deg").is_empty(),
        "{:?}",
        column(&unasked, "lagna_deg")
    );

    // At the birthplace: one row per return, every one a real chart.
    let birth = ask(r#"{"through":6,"place":"birth"}"#).unwrap();
    let lagnas = column(&birth, "lagna_deg");
    assert_eq!(lagnas.len(), 12, "two charts of six years, row for row");
    assert!(lagnas.iter().all(|deg| (0.0..360.0).contains(deg)));
    assert!(
        column(&birth, "daylight")
            .iter()
            .all(|flag| *flag == 0.0 || *flag == 1.0)
    );
    // The birth lagna's lord is the one office-bearer every year shares.
    let janma = column(&birth, "janma_lagna_lord");
    assert!(janma[..6].iter().all(|lord| *lord == janma[0]));
    assert!(janma[6..].iter().all(|lord| *lord == janma[6]));

    // At a residence the years' lagnas move and the birth's lord does not.
    let delhi = ask(
        r#"{"through":6,"place":{"latitudeDeg":28.6139,"longitudeDeg":77.209,"altitudeM":216,"utcOffsetSeconds":19800}}"#,
    )
    .unwrap();
    let moved = column(&delhi, "lagna_deg");
    assert_eq!(moved.len(), lagnas.len());
    assert!(
        moved
            .iter()
            .zip(&lagnas)
            .all(|(there, here)| (there - here).abs() > 0.1)
    );
    assert_eq!(column(&delhi, "janma_lagna_lord"), janma);

    // Each refusal names the field and says what would have been read.
    let refused = |json: &str| ask(json).expect_err(json);
    let word = refused(r#"{"through":6,"place":"home"}"#);
    assert!(
        word.1.contains("\"birth\"") && word.1.contains("home"),
        "{word:?}"
    );
    let far = refused(
        r#"{"through":6,"place":{"latitudeDeg":95,"longitudeDeg":0,"utcOffsetSeconds":0}}"#,
    );
    assert!(far.1.contains("latitudeDeg"), "{far:?}");
    let extra = refused(
        r#"{"through":6,"place":{"latitudeDeg":1,"longitudeDeg":2,"utcOffsetSeconds":0,"zone":"x"}}"#,
    );
    assert!(extra.1.contains("zone"), "{extra:?}");
    // Each is named where it was written: the place, or the key in it.
    for (error, field) in [
        (&word, "varsha.place"),
        (&far, "varsha.place"),
        (&extra, "varsha.place.zone"),
    ] {
        assert_eq!(error.2.as_deref(), Some(field), "{error:?}");
    }
}

/// A year's chart carries the **lord of that year** and the reckoning it
/// came out of: every claimant, ragged by `claim_count`, with the strength
/// and the aspect each was judged on (`03-design/varshesha.md`).
#[test]
fn a_years_chart_carries_the_lord_of_that_year() {
    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    let instants = [2_447_995.489_583_333_5, 2_451_545.0];
    let varsha = CString::new(r#"{"through":4,"place":"birth"}"#).unwrap();
    let request = sized(
        TsChartRequest {
            instants: instants.as_ptr(),
            instant_count: instants.len(),
            latitude_deg: 27.7172,
            longitude_deg: 85.324,
            altitude_m: 1400.0,
            utc_offset_seconds: 20_700,
            varsha_json: varsha.as_ptr(),
            ..TsChartRequest::default()
        },
        |r, s| r.struct_size = s,
    );
    let mut blob = TsBlob::empty();
    // SAFETY: a live context, a valid request and a valid slot.
    assert_eq!(
        unsafe { ts_chart_found(ctx.handle, &raw const request, &raw mut blob) },
        Status::Ok,
        "{:?}",
        ctx.last_error()
    );
    // SAFETY: the library wrote `len` bytes.
    let bytes = unsafe { core::slice::from_raw_parts(blob.data, blob.len) }.to_vec();
    // SAFETY: a descriptor the library wrote.
    unsafe { ts_blob_free(&raw mut blob) };
    let schema = schemas::charts();
    let reader = Reader::parse(&bytes, &schema).unwrap();
    let ints = |section: &str, name: &str| {
        reader
            .column(section, name)
            .unwrap()
            .iter()
            .map(|cell| cell.as_i64())
            .collect::<Vec<i64>>()
    };

    let lords = ints("annual_charts", "year_lord");
    let counts = ints("annual_charts", "claim_count");
    assert_eq!(lords.len(), 8, "two charts of four years");
    assert_eq!(counts.len(), lords.len());
    // Every year names a lord and ranks between one and five claimants.
    assert!(counts.iter().all(|count| (1..=5).contains(count)));
    // The chain's step is one this ABI knows.
    let chosen = ints("annual_charts", "year_lord_chosen");
    let last = TsVarsheshaChosen::MoonsSignLord as i64;
    assert!(chosen.iter().all(|step| (0..=last).contains(step)));
    let succeeds_the_moon = |step: i64| {
        step == TsVarsheshaChosen::MoonsIthasala as i64
            || step == TsVarsheshaChosen::MoonsSignLord as i64
    };
    // A strength is exact, in sub-sub units, and inside its own bound of
    // twenty units.
    let vishwa = ints("annual_charts", "year_lord_vishwa");
    assert!(vishwa.iter().all(|bala| (0..=20 * 3600).contains(bala)));

    // The claims section is ragged by the count, exactly.
    let claim_graha = ints("year_claims", "graha");
    let total: i64 = counts.iter().sum();
    assert_eq!(i64::try_from(claim_graha.len()).unwrap(), total);
    let claim_vishwa = ints("year_claims", "vishwa");
    let aspects = ints("year_claims", "aspects_lagna");
    let portfolios = ints("year_claims", "portfolios");
    assert!(portfolios.iter().all(|held| (1..=5).contains(held)));
    assert!(aspects.iter().all(|flag| *flag == 0 || *flag == 1));

    // Each year's claimants are ranked strongest first, and the lord is
    // one of them — the strongest that aspects, or a named fallback — unless
    // it succeeds the Moon, whose Ithasala may be with any planet.
    let mut from = 0usize;
    for (year, count) in counts.iter().enumerate() {
        let take = usize::try_from(*count).unwrap();
        let block = &claim_vishwa[from..from + take];
        assert!(
            block.windows(2).all(|pair| pair[0] >= pair[1]),
            "year {year} is not ranked"
        );
        assert!(
            succeeds_the_moon(chosen[year])
                || claim_graha[from..from + take].contains(&lords[year]),
            "the lord of year {year} is not among its claimants"
        );
        from += take;
    }

    // Not asked for is empty, not zeroes.
    let none = TsChartRequest {
        varsha_json: ptr::null(),
        ..request
    };
    let mut bare = TsBlob::empty();
    // SAFETY: as above.
    assert_eq!(
        unsafe { ts_chart_found(ctx.handle, &raw const none, &raw mut bare) },
        Status::Ok
    );
    // SAFETY: the library wrote `len` bytes.
    let empty = unsafe { core::slice::from_raw_parts(bare.data, bare.len) }.to_vec();
    // SAFETY: a descriptor the library wrote.
    unsafe { ts_blob_free(&raw mut bare) };
    let reader = Reader::parse(&empty, &schema).unwrap();
    assert!(
        reader.column("year_claims", "graha").unwrap().is_empty(),
        "{:?}",
        reader.column("year_claims", "graha").unwrap()
    );
}

/// A year's chart answers the sixteen Tajika yogas for the **matters** the
/// request names, in its order, each with the question it asked and every
/// yoga that held, ragged three deep (`03-design/tajika-yogas.md`,
/// "Crossing the boundary").
#[test]
fn a_years_chart_answers_the_matters_it_was_asked_about() {
    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    let schema = schemas::charts();
    let ask = |json: &str| annual_blob(&ctx, json);
    let ints = |bytes: &[u8], section: &str, name: &str| {
        Reader::parse(bytes, &schema)
            .unwrap()
            .column(section, name)
            .unwrap()
            .iter()
            .map(|cell| usize::try_from(cell.as_i64()).unwrap())
            .collect::<Vec<usize>>()
    };

    // Three matters, in the caller's order, for each of two births' four
    // years.
    let asked = ask(r#"{"through":4,"place":"birth","matters":[10,1,7]}"#).unwrap();
    let counts = ints(&asked, "annual_charts", "matter_count");
    assert_eq!(counts, vec![3; 8]);
    let houses = ints(&asked, "year_matters", "house");
    assert_eq!(houses, [10, 1, 7].repeat(8));
    let same = ints(&asked, "year_matters", "same_lord");
    let held_counts = ints(&asked, "year_matters", "held_count");
    let unanswered = ints(&asked, "year_matters", "unanswered");
    let yogas = ints(&asked, "matter_yogas", "yoga");
    let by_pair = ints(&asked, "matter_yogas", "by_pair");
    let leg_counts = ints(&asked, "matter_yogas", "leg_count");

    // Ragged three deep, each count exactly the rows under it.
    assert_eq!(held_counts.iter().sum::<usize>(), yogas.len());
    assert!(leg_counts.iter().all(|legs| *legs == 0 || *legs == 2));
    assert_eq!(
        leg_counts.iter().sum::<usize>(),
        ints(&asked, "matter_legs", "faster").len()
    );
    assert!(yogas.iter().all(|yoga| *yoga < 16));
    // The façade reads the states and the build computes all sixteen, so
    // no matter carries an unanswered bit.
    assert!(unanswered.iter().all(|bits| *bits == 0));

    // The first house has no pair: its lord is the lagnesha. Only the two
    // chart facts can hold there, and nothing is made by a pair it lacks.
    let mut from = 0;
    for (row, count) in held_counts.iter().enumerate() {
        let block = from..from + count;
        if houses[row] == 1 {
            assert_eq!(same[row], 1, "row {row}");
        }
        if same[row] == 1 {
            assert!(yogas[block.clone()].iter().all(|yoga| *yoga <= 1));
            assert!(by_pair[block.clone()].iter().all(|flag| *flag == 0));
        }
        from += count;
    }
    // Ikabala and Induvara are facts about the chart, so each year's three
    // matters agree on them.
    let facts = |row: usize| {
        let start: usize = held_counts[..row].iter().sum();
        yogas[start..start + held_counts[row]]
            .iter()
            .filter(|yoga| **yoga <= 1)
            .copied()
            .collect::<Vec<usize>>()
    };
    for year in 0..8 {
        assert_eq!(facts(3 * year), facts(3 * year + 1));
        assert_eq!(facts(3 * year), facts(3 * year + 2));
    }
    // What the matters were judged on crosses beside them: the seven's
    // bits and no others.
    for name in ["retrograde", "combust"] {
        assert!(
            ints(&asked, "annual_charts", name)
                .iter()
                .all(|bits| *bits < 1 << 7)
        );
    }

    // `"all"` is the twelve, first to twelfth, every year.
    let all = ask(r#"{"through":2,"place":"birth","matters":"all"}"#).unwrap();
    assert_eq!(ints(&all, "annual_charts", "matter_count"), vec![12; 4]);
    assert_eq!(
        ints(&all, "year_matters", "house"),
        (1..=12).collect::<Vec<usize>>().repeat(4)
    );
    // Tambira's knob is read: letting either lord move can only add.
    let tambira = |bytes: &[u8]| {
        ints(bytes, "matter_yogas", "yoga")
            .iter()
            .filter(|yoga| **yoga == TsYearYoga::Tambira as usize)
            .count()
    };
    let either =
        ask(r#"{"through":2,"place":"birth","matters":"all","yogas":{"tambira":"EITHER_LORD"}}"#)
            .unwrap();
    assert!(tambira(&either) >= tambira(&all));
    // And the Moon's: read only as waxing, it can only take a Kuttha away.
    let kuttha = |bytes: &[u8]| {
        ints(bytes, "matter_yogas", "yoga")
            .iter()
            .filter(|yoga| **yoga == TsYearYoga::Kuttha as usize)
            .count()
    };
    let waxing =
        ask(r#"{"through":2,"place":"birth","matters":"all","yogas":{"moonBenefic":"WAXING"}}"#)
            .unwrap();
    assert!(kuttha(&waxing) <= kuttha(&all));

    // Not asked, nothing answered: no rows, and every count nought.
    let unasked = ask(r#"{"through":2,"place":"birth"}"#).unwrap();
    assert!(
        ints(&unasked, "year_matters", "house").is_empty(),
        "{:?}",
        ints(&unasked, "year_matters", "house")
    );
    assert!(
        ints(&unasked, "annual_charts", "matter_count")
            .iter()
            .all(|n| *n == 0)
    );
    // An empty list asks for nothing and is answered with nothing.
    let empty = ask(r#"{"through":2,"place":"birth","matters":[]}"#).unwrap();
    assert!(
        ints(&empty, "year_matters", "house").is_empty(),
        "{:?}",
        ints(&empty, "year_matters", "house")
    );

    // Both rule records read the boundary's one casing.
    ask(r#"{"through":2,"place":"birth","varshesha":{"noneAspects":"ANNUAL_LAGNA_LORD"}}"#)
        .unwrap();
    ask(r#"{"through":2,"place":"birth","matters":[7],"yogas":{"weakBelow":14400,"strongFrom":43200}}"#)
        .unwrap();

    // Each refusal names the field the caller wrote.
    let refused = |json: &str, field: &str, says: &str| {
        let error = ask(json).expect_err(json);
        assert_eq!(error.2.as_deref(), Some(field), "{error:?}");
        assert!(error.1.contains(says), "{error:?}");
    };
    refused(r#"{"through":2,"matters":[7]}"#, "varsha.matters", "place");
    refused(
        r#"{"through":2,"place":"birth","matters":[7,7]}"#,
        "varsha.matters",
        "twice",
    );
    refused(
        r#"{"through":2,"place":"birth","matters":[13]}"#,
        "varsha.matters",
        "13",
    );
    refused(
        r#"{"through":2,"place":"birth","matters":"some"}"#,
        "varsha.matters",
        "\"all\"",
    );
    refused(
        r#"{"through":2,"place":"birth","matters":[7],"yogas":{"weakBelow":43200,"strongFrom":14400}}"#,
        "varsha.yogas.strongFrom",
        "both",
    );
    refused(
        r#"{"through":2,"place":"birth","matters":[7],"yogas":{"moonBenefic":"full"}}"#,
        "varsha.yogas.moonBenefic",
        "full",
    );
    refused(
        r#"{"through":2,"place":"birth","varshesha":{"none_aspects":"ANNUAL_LAGNA_LORD"}}"#,
        "varsha.varshesha.none_aspects",
        "none_aspects",
    );
}

/// The lord of each sign, Aries first, by `graha` id.
const SIGN_LORDS: [usize; 12] = [2, 5, 3, 1, 0, 3, 5, 2, 4, 6, 6, 4];

/// A year's chart answers the **sahams** the request names, in its order,
/// each where it fell and what it fell in, ragged by `saham_count`
/// (`03-design/tajika-sahams.md`).
#[test]
fn a_years_chart_answers_the_sahams_it_was_asked_for() {
    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    let schema = schemas::charts();
    let ask = |json: &str| annual_blob(&ctx, json);
    let cells = |bytes: &[u8], section: &str, name: &str| {
        Reader::parse(bytes, &schema)
            .unwrap()
            .column(section, name)
            .unwrap()
            .iter()
            .map(|cell| cell.as_f64())
            .collect::<Vec<f64>>()
    };
    let ints = |bytes: &[u8], section: &str, name: &str| {
        cells(bytes, section, name)
            .iter()
            .map(|cell| *cell as usize)
            .collect::<Vec<usize>>()
    };

    // A request names a saham by the key every binding reads it back as
    // (`tests/keys.rs` holds the two to one spelling), so a caller can
    // hand back what it was given. Three sahams, in the caller's order, for each of two births' three
    // years.
    let order = [TsSaham::Raja, TsSaham::KaryaSiddhi, TsSaham::Mrityu].map(|one| one as usize);
    let asked =
        ask(r#"{"through":3,"place":"birth","sahams":["RAJA","KARYA_SIDDHI","MRITYU"]}"#).unwrap();
    assert_eq!(ints(&asked, "annual_charts", "saham_count"), vec![3; 6]);
    assert_eq!(ints(&asked, "year_sahams", "saham"), order.repeat(6));
    let longitudes = cells(&asked, "year_sahams", "longitude_deg");
    let signs = ints(&asked, "year_sahams", "sign");
    let lords = ints(&asked, "year_sahams", "lord");
    let houses = ints(&asked, "year_sahams", "house");
    let lagnas = cells(&asked, "annual_charts", "lagna_deg");
    for (row, deg) in longitudes.iter().enumerate() {
        assert!((0.0..360.0).contains(deg), "row {row}: {deg}");
        // The sign is the longitude's, its lord that sign's, and the house
        // counted by whole signs from the year's own lagna.
        assert_eq!(signs[row], (deg / 30.0) as usize, "row {row}");
        assert_eq!(lords[row], SIGN_LORDS[signs[row]], "row {row}");
        let lagna = (lagnas[row / 3] / 30.0) as usize;
        assert_eq!(houses[row], (signs[row] + 12 - lagna) % 12 + 1, "row {row}");
    }

    // `"all"` is the forty-one in the source's order, every year, and the
    // three pairs that share a formula land together.
    let all = ask(r#"{"through":2,"place":"birth","sahams":"all"}"#).unwrap();
    assert_eq!(ints(&all, "annual_charts", "saham_count"), vec![41; 4]);
    assert_eq!(
        ints(&all, "year_sahams", "saham"),
        (0..41).collect::<Vec<usize>>().repeat(4)
    );
    let every = cells(&all, "year_sahams", "longitude_deg");
    for year in 0..4 {
        for (one, other) in [
            (TsSaham::Guru, TsSaham::Vidya),
            (TsSaham::Pitri, TsSaham::Raja),
            (TsSaham::Kali, TsSaham::Kshama),
        ] {
            let at = |saham: TsSaham| every[41 * year + saham as usize];
            assert_eq!(
                at(one).to_bits(),
                at(other).to_bits(),
                "{one:?} and {other:?}"
            );
        }
    }

    // The rules are read: never adding a sign adds none.
    let never =
        ask(r#"{"through":2,"place":"birth","sahams":"all","sahamRules":{"addSign":"NEVER"}}"#)
            .unwrap();
    assert!(
        ints(&never, "year_sahams", "added_sign")
            .iter()
            .all(|flag| *flag == 0)
    );
    ask(r#"{"through":2,"place":"birth","sahams":["MRITYU"],"sahamRules":{"houses":"EQUAL","roga":"SATURN"}}"#)
        .unwrap();

    // Not asked, nothing answered; an empty list asks for nothing.
    for json in [
        r#"{"through":2,"place":"birth"}"#,
        r#"{"through":2,"place":"birth","sahams":[]}"#,
    ] {
        let bytes = ask(json).unwrap();
        assert!(ints(&bytes, "year_sahams", "saham").is_empty(), "{json}");
        assert!(
            ints(&bytes, "annual_charts", "saham_count")
                .iter()
                .all(|n| *n == 0)
        );
    }

    // Each refusal names the field the caller wrote.
    let refused = |json: &str, field: &str, says: &str| {
        let error = ask(json).expect_err(json);
        assert_eq!(error.2.as_deref(), Some(field), "{error:?}");
        assert!(error.1.contains(says), "{error:?}");
    };
    refused(
        r#"{"through":2,"place":"birth","sahams":["PUNYA","PUNYA"]}"#,
        "varsha.sahams",
        "twice",
    );
    refused(
        r#"{"through":2,"place":"birth","sahams":["pnya"]}"#,
        "varsha.sahams[0]",
        "pnya",
    );
    refused(
        r#"{"through":2,"place":"birth","sahams":"some"}"#,
        "varsha.sahams",
        "\"all\"",
    );
    refused(
        r#"{"through":2,"place":"birth","sahams":["PUNYA"],"sahamRules":{"add_sign":"NEVER"}}"#,
        "varsha.sahamRules.add_sign",
        "add_sign",
    );
    refused(
        r#"{"through":2,"place":"birth","sahams":["PUNYA"],"sahamRules":{"houses":"placidus"}}"#,
        "varsha.sahamRules.houses",
        "placidus",
    );

    // Each saham carries its strength, clause by clause, over the enums
    // the generator reads, and seven rows under it, one per planet.
    let asked =
        ask(r#"{"through":3,"place":"birth","sahams":["RAJA","KARYA_SIDDHI","MRITYU"]}"#).unwrap();
    let lords = ints(&asked, "year_sahams", "lord");
    let strong = ints(&asked, "year_sahams", "strong");
    let weak = ints(&asked, "year_sahams", "weak");
    let seven = ints(&asked, "year_saham_seven", "graha");
    assert_eq!(seven.len(), 7 * strong.len());
    assert_eq!(seven[..7], [0, 1, 2, 3, 4, 5, 6]);
    let company = ints(&asked, "year_saham_seven", "company");
    let apart = 1 << TsSahamWeak::LordApart as usize;
    let near = (1 << TsSahamStrong::LordConjoins as usize)
        | (1 << TsSahamStrong::LordAspectsSaham as usize);
    for (row, (strong, weak)) in strong.iter().zip(&weak).enumerate() {
        assert!(*strong < 1 << 12 && *weak < 1 << 5, "row {row}");
        // The two (c) clauses negate each other, so exactly one holds.
        assert_ne!(strong & near != 0, weak & apart != 0, "row {row}");
        // The lord's own row of the seven is its company exactly when it
        // conjoins the saham.
        let conjoins = strong & (1 << TsSahamStrong::LordConjoins as usize) != 0;
        assert_eq!(company[7 * row + lords[row]] == 1, conjoins, "row {row}");
    }
    assert!(
        ints(&asked, "year_sahams", "node_axis")
            .iter()
            .all(|axis| *axis <= 1),
        "a founded chart places the nodes"
    );

    // The Harsha bala comes with every founded year: seven rows each, a
    // total of five units a part held.
    let totals = ints(&asked, "year_harsha", "total");
    assert_eq!(totals.len(), 7 * 6);
    let parts: usize = ["sthana", "uchcha_swakshetra", "stri_purusha", "dina_ratri"]
        .iter()
        .map(|part| ints(&asked, "year_harsha", part).iter().sum::<usize>())
        .sum();
    assert_eq!(totals.iter().sum::<usize>(), 5 * parts);

    // The births' own sahams come beside the years', and need no place:
    // without one they are all that is answered.
    assert_eq!(ints(&asked, "cast", "natal_saham_count"), vec![3, 3]);
    assert_eq!(ints(&asked, "natal_sahams", "saham"), order.repeat(2));
    let births = ask(r#"{"through":2,"sahams":["PUNYA"]}"#).unwrap();
    assert_eq!(ints(&births, "cast", "natal_saham_count"), vec![1, 1]);
    assert_eq!(ints(&births, "natal_saham_seven", "graha").len(), 14);
    assert!(
        ints(&births, "year_sahams", "saham").is_empty(),
        "{:?}",
        ints(&births, "year_sahams", "saham")
    );
    // A birth has no year lord.
    let with_year_lord = 1 << TsSahamStrong::WithYearLord as usize;
    assert!(
        ints(&births, "natal_sahams", "strong")
            .iter()
            .all(|bits| bits & with_year_lord == 0)
    );
    // Their readings are named and read.
    ask(r#"{"through":1,"place":"birth","sahams":"all","sahamStrength":{"natures":"PARASHARI","friendship":"NATURAL","weakBelow":14400},"harshaRules":{"venus":"TWELFTH"}}"#)
        .unwrap();
    refused(
        r#"{"through":1,"sahams":["PUNYA"],"sahamStrength":{"natures":"vedic"}}"#,
        "varsha.sahamStrength.natures",
        "vedic",
    );
    refused(
        r#"{"through":1,"place":"birth","harshaRules":{"venus":"sixth"}}"#,
        "varsha.harshaRules.venus",
        "sixth",
    );
}

/// A year's chart answers the **annual dashas** the request names, in its
/// order: each opens on its return and closes on the next, its ring and
/// its periods ragged under it, and its mahadashas and antardashas run end
/// to end (`03-design/annual-dashas.md`).
#[test]
fn a_years_chart_answers_the_annual_dashas_it_was_asked_for() {
    const PATYAYINI: usize = 36;
    const MUDDA: usize = 37;
    const VARSHA_YOGINI: usize = 39;
    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    let schema = schemas::charts();
    let ask = |json: &str| annual_blob(&ctx, json);
    let cells = |bytes: &[u8], section: &str, name: &str| {
        Reader::parse(bytes, &schema)
            .unwrap()
            .column(section, name)
            .unwrap()
            .iter()
            .map(|cell| cell.as_f64())
            .collect::<Vec<f64>>()
    };
    let ints = |bytes: &[u8], section: &str, name: &str| {
        cells(bytes, section, name)
            .iter()
            .map(|cell| *cell as usize)
            .collect::<Vec<usize>>()
    };
    for (system, id) in [
        (teistro::catalogue::DashaSystem::Mudda, MUDDA),
        (teistro::catalogue::DashaSystem::Patyayini, PATYAYINI),
        (teistro::catalogue::DashaSystem::VarshaYogini, VARSHA_YOGINI),
    ] {
        assert_eq!(usize::from(system as u16), id, "{system:?}");
    }

    // Two systems in the caller's order, for each of two births' three
    // years.
    // A system is named by its key, full as every binding reads it back
    // or bare as Rust spells it.
    let asked = ask(r#"{"through":3,"place":"birth","dashas":["dasha_system.MUDDA","PATYAYINI"]}"#)
        .unwrap();
    assert_eq!(ints(&asked, "annual_charts", "dasha_count"), vec![2; 6]);
    assert_eq!(
        ints(&asked, "year_dashas", "system"),
        [MUDDA, PATYAYINI].repeat(6)
    );
    let seeded = ints(&asked, "year_dashas", "seeded");
    let seeds = ints(&asked, "year_dashas", "seed");
    let firsts = ints(&asked, "year_dashas", "first");
    let remaining = cells(&asked, "year_dashas", "remaining");
    let opens = cells(&asked, "year_dashas", "from_jd");
    let closes = cells(&asked, "year_dashas", "to_jd");
    let share_counts = ints(&asked, "year_dashas", "share_count");
    let period_counts = ints(&asked, "year_dashas", "period_count");
    let returns = cells(&asked, "praveshas", "jd");
    let lords = ints(&asked, "year_dasha_shares", "lord");
    let has_sign = ints(&asked, "year_dasha_shares", "has_sign");
    let weights = cells(&asked, "year_dasha_shares", "weight");
    let levels = ints(&asked, "year_dasha_periods", "level");
    let period_signed = ints(&asked, "year_dasha_periods", "has_sign");
    let from = cells(&asked, "year_dasha_periods", "from_jd");
    let to = cells(&asked, "year_dasha_periods", "to_jd");
    assert_eq!(lords.len(), share_counts.iter().sum::<usize>());
    assert_eq!(levels.len(), period_counts.iter().sum::<usize>());
    // The Sun's clock closes a year on the next return, each found to the
    // search's tolerance: twice 1e-7 days apart at most.
    let bound = 2.0 * 1e-7;
    let (mut share, mut period) = (0, 0);
    for row in 0..12 {
        let year = row / 2;
        let mudda = row % 2 == 0;
        assert_eq!(opens[row].to_bits(), returns[year].to_bits(), "row {row}");
        if year % 3 != 2 {
            assert!((closes[row] - returns[year + 1]).abs() < bound, "row {row}");
        }
        // The Mudda is seeded by the birth Moon, the same every year, and
        // its ring advances one lord a year; the Patyayini is read from
        // the year's own chart, and its lagna is the one sign's share.
        let ring = share..share + share_counts[row];
        if mudda {
            assert_eq!((seeded[row], share_counts[row]), (1, 9), "row {row}");
            assert!(remaining[row] > 0.0 && remaining[row] <= 1.0, "row {row}");
            assert!(has_sign[ring.clone()].iter().all(|flag| *flag == 0));
            if year % 3 != 0 {
                assert_eq!(seeds[row], seeds[row - 2], "row {row}");
                assert_eq!(firsts[row], (firsts[row - 2] + 1) % 9, "row {row}");
            }
        } else {
            assert_eq!((seeded[row], seeds[row], share_counts[row]), (0, 0, 8));
            assert!(remaining[row].is_nan(), "row {row}");
            assert_eq!(has_sign[ring.clone()].iter().sum::<usize>(), 1, "row {row}");
        }
        assert!(weights[ring].iter().all(|weight| *weight >= 0.0));
        share += share_counts[row];
        // The mahadashas run end to end from the return to the close, and
        // each one's antardashas end to end across it.
        let periods = period..period + period_counts[row];
        let mut edge = opens[row];
        let mut parent: Option<(f64, f64)> = None;
        let mut inner = 0.0_f64;
        for k in periods.clone() {
            assert!(from[k] < to[k], "row {row} period {k}");
            if levels[k] == 1 {
                if let Some((_, end)) = parent {
                    assert_eq!(inner.to_bits(), end.to_bits(), "row {row} period {k}");
                }
                assert_eq!(from[k].to_bits(), edge.to_bits(), "row {row} period {k}");
                edge = to[k];
                parent = Some((from[k], to[k]));
                inner = from[k];
            } else {
                assert_eq!(levels[k], 2, "row {row} period {k}");
                assert_eq!(from[k].to_bits(), inner.to_bits(), "row {row} period {k}");
                inner = to[k];
            }
        }
        assert_eq!(edge.to_bits(), closes[row].to_bits(), "row {row}");
        let signs = period_signed[periods.clone()]
            .iter()
            .filter(|flag| **flag == 1);
        assert_eq!(signs.count() > 0, !mudda, "row {row}");
        period = periods.end;
    }

    // `"all"` is the three in the catalogue's order.
    let all = ask(r#"{"through":1,"place":"birth","dashas":"all"}"#).unwrap();
    assert_eq!(
        ints(&all, "year_dashas", "system"),
        [PATYAYINI, MUDDA, VARSHA_YOGINI].repeat(2)
    );

    // The rules are read: a year of 360 days is exactly that long, and one
    // level lists the mahadashas alone.
    let days = ask(
        r#"{"through":1,"place":"birth","dashas":["MUDDA"],"dashaRules":{"clock":{"DAYS":360},"depth":1}}"#,
    )
    .unwrap();
    let (opens, closes) = (
        cells(&days, "year_dashas", "from_jd"),
        cells(&days, "year_dashas", "to_jd"),
    );
    for (open, close) in opens.iter().zip(&closes) {
        assert_eq!((close - open).to_bits(), 360.0_f64.to_bits());
    }
    assert!(
        ints(&days, "year_dasha_periods", "level")
            .iter()
            .all(|level| *level == 1)
    );
    let whole =
        ask(r#"{"through":1,"place":"birth","dashas":["MUDDA"],"dashaRules":{"balance":"WHOLE"}}"#)
            .unwrap();
    assert!(
        cells(&whole, "year_dashas", "remaining")
            .iter()
            .all(|r| r.is_nan())
    );
    // Every reading the rules name is accepted as a binding spells it.
    for rules in [
        r#"{"clock":"EVEN","balance":"ENTRY_MOON","measure":"SPATIAL","birthPeriod":"ELAPSED","depth":3}"#,
        r#"{"clock":"SUN_DEGREES","balance":"NATAL_MOON","measure":"TEMPORAL","birthPeriod":"COMPRESSED"}"#,
    ] {
        let json =
            format!(r#"{{"through":1,"place":"birth","dashas":"all","dashaRules":{rules}}}"#);
        ask(&json).expect(&json);
    }

    // Not asked, nothing answered; an empty list asks for nothing.
    for json in [
        r#"{"through":2,"place":"birth"}"#,
        r#"{"through":2,"place":"birth","dashas":[]}"#,
    ] {
        let bytes = ask(json).unwrap();
        assert!(ints(&bytes, "year_dashas", "system").is_empty(), "{json}");
        assert!(
            ints(&bytes, "year_dasha_periods", "level").is_empty(),
            "{json}"
        );
        assert!(
            ints(&bytes, "annual_charts", "dasha_count")
                .iter()
                .all(|n| *n == 0)
        );
    }

    // Each refusal names the field the caller wrote.
    let refused = |json: &str, field: &str, says: &str| {
        let error = ask(json).expect_err(json);
        assert_eq!(error.2.as_deref(), Some(field), "{error:?}");
        assert!(error.1.contains(says), "{error:?}");
    };
    refused(
        r#"{"through":2,"dashas":["MUDDA"]}"#,
        "varsha.dashas",
        "place",
    );
    refused(
        r#"{"through":2,"place":"birth","dashas":["MUDDA","dasha_system.MUDDA"]}"#,
        "varsha.dashas",
        "twice",
    );
    refused(
        r#"{"through":2,"place":"birth","dashas":["VIMSHOTTARI"]}"#,
        "varsha.dashas",
        "not an annual dasha",
    );
    refused(
        r#"{"through":2,"place":"birth","dashas":["MUDA"]}"#,
        "varsha.dashas",
        "did you mean `MUDDA`",
    );
    refused(
        r#"{"through":2,"place":"birth","dashas":["graha.MUDDA"]}"#,
        "varsha.dashas",
        "graha.MUDDA",
    );
    refused(
        r#"{"through":2,"place":"birth","dashas":"some"}"#,
        "varsha.dashas",
        "\"all\"",
    );
    refused(
        r#"{"through":2,"place":"birth","dashas":["MUDDA"],"dashaRules":{"clock":{"DAYS":0}}}"#,
        "varsha.dashaRules.clock",
        "more than none",
    );
    refused(
        r#"{"through":2,"place":"birth","dashas":["MUDDA"],"dashaRules":{"clok":"EVEN"}}"#,
        "varsha.dashaRules.clok",
        "clok",
    );
}

/// A consumer's **sign-based** system crosses the same way: registered
/// through `options.dashas_json` under `"kernel":"RASHI"`, asked for by the
/// id `ts_key_parse` gives, and answered in the `dashas` section with the
/// periods the catalogued row it copies would give
/// (`03-design/dasha-coverage-measured.md`).
#[test]
fn a_consumer_sign_based_system_registers_and_crosses_by_its_id() {
    let chara = r#"{"kernel":"RASHI","key":"ACME_CHARA","start":"LAGNA","order":"CONSECUTIVE","length":"COUNT_TO_LORD","named_lord":"STRONGER"}"#;
    let ctx = Ctx::with_dashas(&format!("[{chara}]")).expect("a sign-based system registers");
    let full = CString::new("dasha_system.ACME_CHARA").unwrap();
    let mut id = 0u32;
    // SAFETY: a live handle and valid slots.
    assert_eq!(
        unsafe { ts_key_parse(ctx.handle, full.as_ptr(), &raw mut id) },
        Status::Ok,
        "{:?}",
        ctx.last_error()
    );

    let instants = [2_451_545.0];
    let dashas = [u16::try_from(id & 0xFFFF).unwrap(), DashaSystem::Chara.id()];
    let request = sized(
        TsChartRequest {
            instants: instants.as_ptr(),
            instant_count: instants.len(),
            latitude_deg: 27.7172,
            longitude_deg: 85.324,
            altitude_m: 1400.0,
            utc_offset_seconds: 20_700,
            dashas: dashas.as_ptr(),
            dasha_count: dashas.len(),
            ..TsChartRequest::default()
        },
        |r, s| r.struct_size = s,
    );
    let mut blob = TsBlob::empty();
    // SAFETY: a live context, a valid request and a valid slot.
    assert_eq!(
        unsafe { ts_chart_found(ctx.handle, &raw const request, &raw mut blob) },
        Status::Ok,
        "{:?}",
        ctx.last_error()
    );
    // SAFETY: the library wrote `len` bytes.
    let bytes = unsafe { core::slice::from_raw_parts(blob.data, blob.len) }.to_vec();
    // SAFETY: a descriptor the library wrote.
    unsafe { ts_blob_free(&raw mut blob) };
    let schema = schemas::charts();
    let reader = Reader::parse(&bytes, &schema).unwrap();
    let systems = reader.column("dashas", "system").unwrap();
    assert_eq!(
        (systems[0].as_i64(), systems[1].as_i64()),
        (0x8000, i64::from(DashaSystem::Chara.id()))
    );
    // The consumer's row is Chara's, so the two agree period for period.
    let counts = reader.column("dashas", "period_count").unwrap();
    assert_eq!(counts[0].as_i64(), counts[1].as_i64());

    // A sign-based row is refused by its own field, as a seeded one is.
    let refused = |rows: String| match Ctx::with_dashas(&rows) {
        Ok(_) => panic!("{rows} registered"),
        Err(record) => record,
    };
    let thirteenth = refused(format!(
        "[{}]",
        chara.replacen(
            "\"named_lord\":\"STRONGER\"",
            "\"named_lord\":\"STRONGER\",\"stronger_of\":[1,13]",
            1
        )
    ));
    assert_eq!(
        thirteenth.2.as_deref(),
        Some("options.dashas_json[0].stronger_of[1]"),
        "{thirteenth:?}"
    );
    // A field is spelt as the document spells it, and a misspelt one is
    // refused by name rather than read as its default.
    let camel = refused(format!(
        "[{}]",
        chara.replacen("\"named_lord\"", "\"namedLord\"", 1)
    ));
    assert_eq!(
        camel.2.as_deref(),
        Some("options.dashas_json[0].namedLord"),
        "{camel:?}"
    );
}

/// A chart request's `rules_json` answers rules over every chart in the same
/// crossing: section `rules` carries each chart's present rules by key, and
/// the longevity readings when asked; a rule that does not read is refused by
/// its place from the request's root (`03-design/rules-at-the-boundary.md`).
#[test]
fn a_chart_request_answers_rules_in_the_same_crossing() {
    let ctx = Ctx::with_ephemeris(
        0,
        TsEphemeris::Builtin,
        Some("conformance-baseline"),
        None,
        None,
    )
    .unwrap();
    let instants = [2_447_995.489_583_333_5, 2_451_545.0];
    let rules = CString::new(r#"{"shipped": ["NABHASAS"], "longevity": true}"#).unwrap();
    let request = sized(
        TsChartRequest {
            instants: instants.as_ptr(),
            instant_count: instants.len(),
            latitude_deg: 27.7172,
            longitude_deg: 85.324,
            altitude_m: 1400.0,
            utc_offset_seconds: 20_700,
            rules_json: rules.as_ptr(),
            ..TsChartRequest::default()
        },
        |r, s| r.struct_size = s,
    );
    let mut blob = TsBlob::empty();
    // SAFETY: a live context, a valid request and a valid slot.
    assert_eq!(
        unsafe { ts_chart_found(ctx.handle, &raw const request, &raw mut blob) },
        Status::Ok,
        "{:?}",
        ctx.last_error()
    );
    // SAFETY: the library wrote `len` bytes.
    let bytes = unsafe { core::slice::from_raw_parts(blob.data, blob.len) }.to_vec();
    // SAFETY: a descriptor the library wrote.
    unsafe { ts_blob_free(&raw mut blob) };
    let schema = schemas::charts();
    let reader = Reader::parse(&bytes, &schema).unwrap();
    let rules_json: serde_json::Value =
        serde_json::from_slice(reader.bytes("rules").unwrap()).unwrap();
    let per_chart = rules_json.as_array().unwrap();
    assert_eq!(per_chart.len(), 2, "one entry a chart");
    for chart in per_chart {
        let present = chart["present"].as_array().unwrap();
        assert!(!present.is_empty(), "`present` is empty");
        for held in present {
            // A rule by its key, never the whole rule again.
            assert!(held["rule"].is_string(), "{held}");
            assert_eq!(held["result"]["present"], serde_json::Value::Bool(true));
        }
        assert!(chart["longevity"]["ayurdaya"]["pindayu"]["years"].is_number());
        assert!(chart.get("houses").is_none(), "houses were not asked for");
    }

    // Each chart's own content hash rides beside the batch's, which hashes
    // the list: what a binding's `found(one)` stamps its chart with. They
    // are the hashes the façade seals over each chart, computed here
    // independently of the boundary.
    let hashes = reader.text("content_hashes").unwrap();
    assert_eq!(hashes.len(), 64 * instants.len());
    let provenance: serde_json::Value =
        serde_json::from_str(reader.text("provenance_json").unwrap()).unwrap();
    let sdk = teistro::Context::builder()
        .profile("conformance-baseline")
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap();
    let set = teistro::RuleRequest::from_json(rules.to_str().unwrap())
        .unwrap()
        .rule_set()
        .unwrap();
    let place = teistro::quantity::Place::new(
        teistro::quantity::Latitude::try_new(27.7172).unwrap(),
        teistro::quantity::Longitude::try_new(85.324).unwrap(),
        teistro::quantity::Altitude::try_new(1400.0).unwrap(),
    );
    let read = sdk
        .chart()
        .interpreted(
            &instants.map(teistro::quantity::JulianDay::literal),
            &teistro::ChartRequest::at(
                place,
                teistro::UtcOffset::try_from_seconds(20_700).unwrap(),
            ),
            Some(&set),
            teistro::PlanRequest::default(),
        )
        .unwrap();
    assert_eq!(
        provenance["content_hash"].as_str(),
        Some(read.provenance.content_hash.to_string().as_str())
    );
    for (at, chart) in read.value.iter().enumerate() {
        let own = &hashes[64 * at..64 * at + 64];
        assert_eq!(own, chart.content_hash.to_string(), "chart {at}");
        assert_ne!(Some(own), provenance["content_hash"].as_str());
    }

    // The same request without rules carries an empty section.
    let plain = TsChartRequest {
        rules_json: ptr::null(),
        interpret_json: ptr::null(),
        varsha_json: ptr::null(),
        ..request
    };
    let mut none = TsBlob::empty();
    // SAFETY: as above.
    assert_eq!(
        unsafe { ts_chart_found(ctx.handle, &raw const plain, &raw mut none) },
        Status::Ok
    );
    // SAFETY: as above.
    let plain_bytes = unsafe { core::slice::from_raw_parts(none.data, none.len) }.to_vec();
    // SAFETY: as above.
    unsafe { ts_blob_free(&raw mut none) };
    let plain_reader = Reader::parse(&plain_bytes, &schema).unwrap();
    assert!(
        plain_reader.bytes("rules").unwrap().is_empty(),
        "{:?}",
        plain_reader.bytes("rules").unwrap()
    );

    // A rule that does not read is refused from the request's root.
    let broken = CString::new(r#"{"rules": [{"key": "X", "category": "raja"}]}"#).unwrap();
    let refused = TsChartRequest {
        rules_json: broken.as_ptr(),
        interpret_json: ptr::null(),
        varsha_json: ptr::null(),
        ..request
    };
    let mut nothing = TsBlob::empty();
    // SAFETY: as above.
    let status = unsafe { ts_chart_found(ctx.handle, &raw const refused, &raw mut nothing) };
    assert_eq!(status, Status::InvalidArg);
    let record = ctx.last_error();
    assert_eq!(record.2.as_deref(), Some("rules.rules[0]"), "{record:?}");
}

/// A chart request composes narrative plans in the same crossing: the
/// placements and the readings of every chart, each holding no words, each
/// item's params the very JSON `ts_intl_render` takes — so the test says one
/// by handing an item straight back to the renderer, which is the property
/// the crossing exists for. A reading without rules is refused by name, and
/// a composer that is not one is refused beside the composers there are
/// (`03-design/plans-at-the-boundary.md`).
#[test]
fn a_chart_request_composes_plans_in_the_same_crossing_and_renders_them() {
    let ctx = Ctx::with_ephemeris(
        0,
        TsEphemeris::Builtin,
        Some("conformance-baseline"),
        None,
        None,
    )
    .unwrap();
    let instants = [2_447_995.489_583_333_5, 2_451_545.0];
    let rules = CString::new(r#"{"shipped": ["NABHASAS"]}"#).unwrap();
    let plans = CString::new(
        r#"{"placements": true, "readings": true, "strength": true, "houses": true,
            "positions": true, "aspects": true, "conditions": true, "karakas": true,
            "chalit": true}"#,
    )
    .unwrap();
    let request = sized(
        TsChartRequest {
            instants: instants.as_ptr(),
            instant_count: instants.len(),
            latitude_deg: 27.7172,
            longitude_deg: 85.324,
            altitude_m: 1400.0,
            utc_offset_seconds: 20_700,
            rules_json: rules.as_ptr(),
            interpret_json: plans.as_ptr(),
            ..TsChartRequest::default()
        },
        |r, s| r.struct_size = s,
    );
    let mut blob = TsBlob::empty();
    // SAFETY: a live context, a valid request and a valid slot.
    assert_eq!(
        unsafe { ts_chart_found(ctx.handle, &raw const request, &raw mut blob) },
        Status::Ok,
        "{:?}",
        ctx.last_error()
    );
    // SAFETY: the library wrote `len` bytes.
    let bytes = unsafe { core::slice::from_raw_parts(blob.data, blob.len) }.to_vec();
    // SAFETY: a descriptor the library wrote.
    unsafe { ts_blob_free(&raw mut blob) };
    let schema = schemas::charts();
    let reader = Reader::parse(&bytes, &schema).unwrap();
    let composed: serde_json::Value =
        serde_json::from_slice(reader.bytes("plans").unwrap()).unwrap();
    let per_chart = composed.as_array().unwrap();
    assert_eq!(per_chart.len(), 2, "one entry a chart");

    let mut said = 0;
    for chart in per_chart {
        let placements = chart["placements"].as_array().unwrap();
        assert!(!placements.is_empty(), "every chart places its grahas");
        assert!(chart["readings"].is_array(), "asked for, so present");
        // The strengths read the Shadbala, and `sections` never asked for
        // it: a composer's own section is computed for it, as a rule's is.
        let weighed = chart["strength"].as_array().unwrap();
        assert_eq!(
            weighed.len(),
            7 * 2,
            "the seven grahas, a score and a sufficiency each"
        );
        // And the houses read the bhavas, which `sections` never asked for
        // either.
        let lords = chart["houses"].as_array().unwrap();
        assert_eq!(lords.len(), 12 * 2, "a sign and a lord each");
        // And the positions read the same states the placements do, so one
        // request computing them serves both composers.
        let degrees = chart["positions"].as_array().unwrap();
        assert_eq!(degrees.len(), 10, "the lagna, then the nine grahas");
        // And the drishtis read the aspects section, which `sections` never
        // asked for either.
        let looks = chart["aspects"].as_array().unwrap();
        assert!(!looks.is_empty(), "every chart holds a drishti");
        // The conditions and the karakas read the graha states through
        // `RuleInputs`, as the placements do, so one section serves every
        // composer that reads what a graha *is* — and `sections` asked for
        // none of it.
        let conditions = chart["conditions"].as_array().unwrap();
        assert!(
            conditions.len() >= 9 * 2,
            "a dignity and a navamsha for each of the nine"
        );
        let karakas = chart["karakas"].as_array().unwrap();
        assert!(!karakas.is_empty(), "every chart ranks its chara karakas");
        // The chalit reads the chart's own grahas, so `sections` asked for
        // nothing on its behalf either; it says only the disagreements.
        let shifts = chart["chalit"].as_array().unwrap();
        assert!(shifts.len() <= 9, "at most one a graha");
        for item in placements
            .iter()
            .chain(chart["readings"].as_array().unwrap())
            .chain(weighed)
            .chain(lords)
            .chain(degrees)
            .chain(looks)
            .chain(conditions)
            .chain(karakas)
        {
            // A plan holds keys and slots, never a rendered word.
            let key = item["key"].as_str().unwrap();
            assert!(key.starts_with("sdk."), "{item}");
            // And its params are the renderer's own: handed straight back,
            // with nothing in between, they say the item.
            let key = CString::new(key).unwrap();
            let params = CString::new(serde_json::to_string(&item["params"]).unwrap()).unwrap();
            let mut rendered = TsBlob::empty();
            // SAFETY: a live context, two NUL-terminated strings, a valid slot.
            assert_eq!(
                unsafe {
                    ts_intl_render(ctx.handle, key.as_ptr(), params.as_ptr(), &raw mut rendered)
                },
                Status::Ok,
                "{:?}",
                ctx.last_error()
            );
            // SAFETY: the library wrote `len` bytes.
            let said_bytes =
                unsafe { core::slice::from_raw_parts(rendered.data, rendered.len) }.to_vec();
            // SAFETY: a descriptor the library wrote.
            unsafe { ts_blob_free(&raw mut rendered) };
            let render_schema = schemas::intl_render();
            let render_reader = Reader::parse(&said_bytes, &render_schema).unwrap();
            assert!(
                !render_reader.text("text").unwrap().is_empty(),
                "{key:?} said nothing"
            );
            // A fallback would mean the locale does not carry the key, and a
            // warning that a slot did not fit it.
            let flags = render_reader.fixed("flags").unwrap();
            assert_eq!(flags[0].as_i64(), 0, "{key:?} fell back");
            assert_eq!(flags[2].as_i64(), 0, "{key:?} warned");
            said += 1;
        }
    }
    assert!(said > 20, "only {said} items said");

    // The same request without a composer carries an empty section.
    let plain = TsChartRequest {
        interpret_json: ptr::null(),
        varsha_json: ptr::null(),
        ..request
    };
    let mut none = TsBlob::empty();
    // SAFETY: as above.
    assert_eq!(
        unsafe { ts_chart_found(ctx.handle, &raw const plain, &raw mut none) },
        Status::Ok
    );
    // SAFETY: as above.
    let plain_bytes = unsafe { core::slice::from_raw_parts(none.data, none.len) }.to_vec();
    // SAFETY: as above.
    unsafe { ts_blob_free(&raw mut none) };
    assert!(
        Reader::parse(&plain_bytes, &schema)
            .unwrap()
            .bytes("plans")
            .unwrap()
            .is_empty(),
        "{:?}",
        Reader::parse(&plain_bytes, &schema)
            .unwrap()
            .bytes("plans")
            .unwrap()
    );

    // A reading needs rules to say what they answered.
    let alone = CString::new(r#"{"readings": true}"#).unwrap();
    let refused = TsChartRequest {
        rules_json: ptr::null(),
        interpret_json: alone.as_ptr(),
        varsha_json: ptr::null(),
        ..request
    };
    let mut nothing = TsBlob::empty();
    // SAFETY: as above.
    let status = unsafe { ts_chart_found(ctx.handle, &raw const refused, &raw mut nothing) };
    assert_eq!(status, Status::InvalidArg);
    let record = ctx.last_error();
    assert_eq!(
        record.2.as_deref(),
        Some("interpret.readings"),
        "{record:?}"
    );

    // And a composer that is not one is refused beside the ones that are.
    let typo = CString::new(r#"{"readigns": true}"#).unwrap();
    let wrong = TsChartRequest {
        interpret_json: typo.as_ptr(),
        varsha_json: ptr::null(),
        ..request
    };
    let mut never = TsBlob::empty();
    // SAFETY: as above.
    let status = unsafe { ts_chart_found(ctx.handle, &raw const wrong, &raw mut never) };
    assert_eq!(status, Status::InvalidArg);
    let record = ctx.last_error();
    assert_eq!(record.2.as_deref(), Some("interpret"), "{record:?}");
    assert!(
        record.1.contains("placements")
            && record.1.contains("readings")
            && record.1.contains("strength")
            && record.1.contains("houses")
            && record.1.contains("positions")
            && record.1.contains("aspects")
            && record.1.contains("conditions")
            && record.1.contains("karakas"),
        "{record:?}"
    );
}

/// Every composer asked for **alone** answers, or says here why it cannot.
///
/// This is the maintainer's "no dead ends" rule as a check. A member of
/// `PlanRequest` is a promise that asking for it gets you something, and
/// the section it reads is computed for it: `sections_for` is the one
/// place that mapping lives and nothing held it.
///
/// **Alone, and one at a time**, because asking for several together
/// hides a missing section behind a sibling's — `strength` and `houses`
/// both bring the states that four other composers read, so a member
/// whose own section was forgotten still answers in company.
///
/// What it catches is a member that **refuses** or that **says nothing**.
/// It would not have caught the almanac bug of 2026-09-22 in its own
/// shape, and it is worth being exact about that: there the section was
/// asked for and the *document's* was never turned into the birth's
/// limbs, so `phala` returned an empty plan that this test excuses for a
/// context with no pack loaded. The pass that catches that one is
/// `cargo xtask interpret`'s "every key, emitted at least once", which
/// founds a chart with both corpora and requires every key. The two are
/// different questions — *can it be asked for* and *does it ever say
/// anything* — and both are needed.
///
/// The ones that are legitimately empty carry their reason, and the list
/// fails both ways: a member that says nothing and is not here fails, and
/// one here that says something fails too.
#[test]
fn every_composer_asked_for_alone_answers_or_says_why_not() {
    /// A composer that answers nothing for this chart, and why.
    const SILENT: [(&str, &str); 2] = [
        (
            "phala",
            "it says what a loaded corpus carries and this context has loaded none, which is the \
             composer working rather than failing: a chart composes to the same plan it did \
             before until a consumer asks for the words",
        ),
        (
            "sadeSati",
            "it says what a loaded corpus carries of Saturn's periods, and this context has \
             loaded none, as `phala`",
        ),
    ];

    let ctx = Ctx::with_ephemeris(
        0,
        TsEphemeris::Builtin,
        Some("conformance-baseline"),
        None,
        None,
    )
    .unwrap();
    let instants = [2_447_995.489_583_333_5];
    let rules = CString::new(r#"{"shipped": ["NABHASAS"]}"#).unwrap();
    // Beside the rules `readings` says, the window `sadeSati` says: one
    // instant, since what is under test is that it can be asked for.
    let window = CString::new(r#"{"from": 2460676.5}"#).unwrap();
    // And the instant `gochar` says the transits at.
    let gochar = CString::new(r#"{"instants": [2461000.5]}"#).unwrap();
    let silent: std::collections::BTreeMap<&str, &str> = SILENT.iter().copied().collect();

    for member in teistro::PlanRequest::MEMBERS {
        let plans = CString::new(format!(r#"{{"{member}": true}}"#)).unwrap();
        let request = sized(
            TsChartRequest {
                instants: instants.as_ptr(),
                instant_count: instants.len(),
                latitude_deg: 27.7172,
                longitude_deg: 85.324,
                altitude_m: 1400.0,
                utc_offset_seconds: 20_700,
                // Nothing asked for: a composer's own section is the
                // library's job, which is the whole point of the check.
                rules_json: rules.as_ptr(),
                interpret_json: plans.as_ptr(),
                gochar_json: gochar.as_ptr(),
                sade_sati_json: window.as_ptr(),
                ..TsChartRequest::default()
            },
            |r, s| r.struct_size = s,
        );
        let mut blob = TsBlob::empty();
        // SAFETY: a live context, a valid request and a valid slot.
        assert_eq!(
            unsafe { ts_chart_found(ctx.handle, &raw const request, &raw mut blob) },
            Status::Ok,
            "`{member}` alone: {:?}",
            ctx.last_error()
        );
        // SAFETY: the library wrote `len` bytes.
        let bytes = unsafe { core::slice::from_raw_parts(blob.data, blob.len) }.to_vec();
        // SAFETY: a descriptor the library wrote.
        unsafe { ts_blob_free(&raw mut blob) };
        let schema = schemas::charts();
        let reader = Reader::parse(&bytes, &schema).unwrap();
        let composed: serde_json::Value =
            serde_json::from_slice(reader.bytes("plans").unwrap()).unwrap();
        let chart = &composed.as_array().unwrap()[0];
        let items = chart[member]
            .as_array()
            .unwrap_or_else(|| panic!("`{member}` was asked for, so it is present"));

        match (items.is_empty(), silent.get(member)) {
            (true, None) => panic!(
                "`{member}` asked for alone says nothing, and SILENT does not say why — a member \
                 is a promise that asking for it gets you something"
            ),
            (false, Some(why)) => {
                panic!("`{member}` says something now, and SILENT still says: {why}")
            }
            _ => {}
        }
    }
}

/// Asks `ts_panchanga_days` for Kathmandu's days from 2026-11-25 to
/// 12-03, with `muhurta_json` beside them when given, and answers the
/// blob's bytes or the context's record.
fn panchanga_days(ctx: &Ctx, muhurta: Option<&str>) -> Result<Vec<u8>, Record> {
    panchanga_between(ctx, ((11, 25), (12, 3)), muhurta, None)
}

/// Asks `ts_panchanga_days` for Kathmandu's days of 2026 between two
/// (month, day) dates, with `muhurta_json` and `festivals_json` beside
/// them when given.
fn panchanga_between(
    ctx: &Ctx,
    range: ((u8, u8), (u8, u8)),
    muhurta: Option<&str>,
    festivals: Option<&str>,
) -> Result<Vec<u8>, Record> {
    panchanga_asked(ctx, range, (muhurta, festivals), 0)
}

/// Asks `ts_panchanga_days` for Kathmandu's days of 2026 between two
/// (month, day) dates, with `muhurta_json` and `festivals_json` beside
/// them when given and the `sections` bits set.
fn panchanga_asked(
    ctx: &Ctx,
    range: ((u8, u8), (u8, u8)),
    beside: (Option<&str>, Option<&str>),
    sections: u32,
) -> Result<Vec<u8>, Record> {
    panchanga_asked_in(ctx, 2026, range, beside, sections)
}

/// [`panchanga_asked`] over a range in another year.
fn panchanga_asked_in(
    ctx: &Ctx,
    year: i32,
    range: ((u8, u8), (u8, u8)),
    records: (Option<&str>, Option<&str>),
    sections: u32,
) -> Result<Vec<u8>, Record> {
    panchanga_stepped(ctx, year, range, records, sections, 0)
}

/// [`panchanga_asked_in`] with the sky's step.
fn panchanga_stepped(
    ctx: &Ctx,
    year: i32,
    ((from_month, from_day), (to_month, to_day)): ((u8, u8), (u8, u8)),
    (muhurta, festivals): (Option<&str>, Option<&str>),
    sections: u32,
    sky_step_minutes: u16,
) -> Result<Vec<u8>, Record> {
    let muhurta = muhurta.map(|text| CString::new(text).unwrap());
    let festivals = festivals.map(|text| CString::new(text).unwrap());
    let request = sized(
        TsPanchangaRequest {
            struct_size: 0,
            calendar: Calendar::Gregorian.id(),
            sky_step_minutes,
            from_year: year,
            from_month,
            from_day,
            to_month,
            to_day,
            to_year: year,
            latitude_deg: 27.7172,
            longitude_deg: 85.324,
            altitude_m: 1400.0,
            utc_offset_seconds: 20_700,
            sections,
            muhurta_json: muhurta.as_ref().map_or(ptr::null(), |text| text.as_ptr()),
            festivals_json: festivals.as_ref().map_or(ptr::null(), |text| text.as_ptr()),
            zone_json: ptr::null(),
        },
        |r, s| r.struct_size = s,
    );
    let mut blob = TsBlob::empty();
    // SAFETY: a live context, a valid request and a valid slot.
    let status = unsafe { ts_panchanga_days(ctx.handle, &raw const request, &raw mut blob) };
    if status != Status::Ok {
        return Err(ctx.last_error());
    }
    // SAFETY: the library wrote `len` bytes.
    let bytes = unsafe { core::slice::from_raw_parts(blob.data, blob.len) }.to_vec();
    // SAFETY: a descriptor the library wrote.
    unsafe { ts_blob_free(&raw mut blob) };
    Ok(bytes)
}

/// The clause kinds the search below never reaches, each with why:
/// refused both ways, so a kind it starts reaching, or one it stops
/// reaching, is seen rather than assumed (`muhurta-at-the-boundary.md`
/// §4).
const UNREACHED: [(&str, &str); 7] = [
    (
        "MONTH",
        "every day is in Margashirsha, which Raman grades ordinary, and a middling grade is not reported",
    ),
    (
        "SOLAR_MONTH",
        "Raman keys a marriage's month lunar (C161); the Sun's sign is the baseline's rules",
    ),
    (
        "KARTARI",
        "the malefics stand in Scorpio, Leo, Pisces and Aquarius, no two of them two signs apart, so no lagna has one either side; Rahu enters Capricorn late on 12-03, after the range",
    ),
    (
        "KENDRA_BENEFICS",
        "the Sun in Scorpio, Mars in Leo and Saturn in Pisces fit no lagna's 3rd, 6th and 11th (C167)",
    ),
    (
        "UNWANTED_PLACEMENT",
        "Raman's marriage lists no graha out of a house; the thread ceremony's search below reaches it",
    ),
    (
        "VRISHA_VASTU",
        "the bull of the house is read only where the rules set `vrishaVastu`, as Muhurta Chintamani's house rites do; Raman's marriage does not",
    ),
    (
        "PRADOSHA",
        "a day of pradosha is read only where the rules set `pradosha`, as Muhurta Chintamani's thread ceremony does; Raman's marriage does not",
    ),
];

#[test]
fn a_panchanga_request_answers_a_muhurta_over_its_own_days() {
    use teistro::muhurta::Answer;
    use teistro::muhurta::clause::ClauseKey;

    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    let text = r#"{"rules":"RAMAN_MARRIAGE","native":{"star":"ROHINI","moonSign":"rashi.TAURUS","lagna":"LEO"},"daysWithWindows":11,"most":1000}"#;
    let with = panchanga_days(&ctx, Some(text)).unwrap();
    let without = panchanga_days(&ctx, None).unwrap();
    let schema = schemas::panchanga();
    let (with, without) = (
        Reader::parse(&with, &schema).unwrap(),
        Reader::parse(&without, &schema).unwrap(),
    );

    // The days are the ones asked without a search: founded once, and
    // the same.
    assert_eq!(
        with.text("content_hashes").unwrap(),
        without.text("content_hashes").unwrap()
    );
    assert_eq!(without.text("muhurta").unwrap(), "");

    // The section is the façade's answer, its members written in full,
    // and the envelope is sealed over what it holds.
    let envelope: serde_json::Value = serde_json::from_str(with.text("muhurta").unwrap()).unwrap();
    let provenance: teistro::Provenance =
        serde_json::from_value(envelope["provenance"].clone()).unwrap();
    assert_eq!(
        provenance.content_hash,
        teistro::content_hash(&envelope["value"])
    );
    let answer: Answer = serde_json::from_value(envelope["value"].clone()).unwrap();
    let sdk = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap();
    let date = |month, day| teistro::CalendarDate::defined(Calendar::Gregorian, 2026, month, day);
    let expected = sdk
        .almanac()
        .muhurta(
            &date(11, 25),
            &date(12, 3),
            &teistro::quantity::Place::try_from_degrees(27.7172, 85.324, 1400.0).unwrap(),
            teistro::UtcOffset::try_from_seconds(20_700).unwrap(),
            &teistro::MuhurtaRequest::from_json(text).unwrap(),
        )
        .unwrap();
    assert_eq!(answer, expected.value);
    assert_eq!(provenance.input_hash, expected.provenance.input_hash);
    let star = envelope["value"]["windows"][0]["clauses"]
        .as_array()
        .unwrap()
        .iter()
        .find(|clause| clause["clause"] == "NAKSHATRA")
        .expect("every window names its day's star");
    assert!(
        star["nakshatra"]
            .as_str()
            .unwrap()
            .starts_with("nakshatra."),
        "{star}"
    );

    // Which kinds the search reached, against every kind there is.
    let reached: std::collections::BTreeSet<String> = answer
        .windows
        .iter()
        .flat_map(|window| &window.clauses)
        .map(|clause| {
            serde_json::to_value(clause.kind.key())
                .unwrap()
                .as_str()
                .unwrap()
                .to_owned()
        })
        .collect();
    let unreached: Vec<String> = ClauseKey::ALL
        .iter()
        .map(|key| {
            serde_json::to_value(key)
                .unwrap()
                .as_str()
                .unwrap()
                .to_owned()
        })
        .filter(|key| !reached.contains(key))
        .collect();
    let declared: Vec<&str> = UNREACHED.iter().map(|(key, _)| *key).collect();
    assert_eq!(unreached, declared, "reached: {reached:?}");
}

/// A rite beyond marriage crosses by name, and its unwanted placements
/// come back as the façade's, their grahas written in full.
#[test]
fn a_panchanga_request_answers_a_thread_ceremony_with_its_unwanted_placements() {
    use teistro::muhurta::Answer;
    use teistro::muhurta::clause::ClauseKind;

    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    let text = r#"{"rules":"RAMAN_UPANAYANA","daysWithWindows":11,"most":1000}"#;
    let blob = panchanga_days(&ctx, Some(text)).unwrap();
    let schema = schemas::panchanga();
    let reader = Reader::parse(&blob, &schema).unwrap();
    let envelope: serde_json::Value =
        serde_json::from_str(reader.text("muhurta").unwrap()).unwrap();
    let answer: Answer = serde_json::from_value(envelope["value"].clone()).unwrap();
    let sdk = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap();
    let date = |month, day| teistro::CalendarDate::defined(Calendar::Gregorian, 2026, month, day);
    let expected = sdk
        .almanac()
        .muhurta(
            &date(11, 25),
            &date(12, 3),
            &teistro::quantity::Place::try_from_degrees(27.7172, 85.324, 1400.0).unwrap(),
            teistro::UtcOffset::try_from_seconds(20_700).unwrap(),
            &teistro::MuhurtaRequest::from_json(text).unwrap(),
        )
        .unwrap();
    assert_eq!(answer, expected.value);
    let placed: Vec<&serde_json::Value> = envelope["value"]["windows"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|window| window["clauses"].as_array().unwrap())
        .filter(|clause| clause["clause"] == "UNWANTED_PLACEMENT")
        .collect();
    assert!(
        !placed.is_empty(),
        "a week of lagnas puts a graha somewhere unwanted"
    );
    for clause in &placed {
        let house = clause["house"].as_u64().unwrap();
        assert!((1..=12).contains(&house), "{clause}");
        assert!(
            clause["by"]
                .as_array()
                .unwrap()
                .iter()
                .all(|g| g.as_str().unwrap().starts_with("graha.")),
            "{clause}"
        );
    }
    // The 8th the rite says must be empty bars the window as its own
    // clause; the houses it only says should be empty weigh, never bar.
    let eighth = |kind: &ClauseKind| matches!(kind, ClauseKind::UnwantedPlacement { house: 8, .. });
    for window in &answer.windows {
        for bar in &window.barred_by {
            if let teistro::muhurta::Bar::Clause(kind @ ClauseKind::UnwantedPlacement { .. }) = bar
            {
                assert!(eighth(kind), "{kind:?}");
            }
        }
        if let Some(clause) = window.clauses.iter().find(|c| eighth(&c.kind)) {
            assert!(
                window
                    .barred_by
                    .contains(&teistro::muhurta::Bar::Clause(clause.kind.clone())),
                "an occupied 8th bars"
            );
        }
    }
}

/// Festivals beside a panchanga request's days (`festival-rules.md` §7):
/// the days are the ones asked without them, the section is the façade's
/// answer with its dates' calendar written in full and sealed over what
/// it holds, and a muhurta search asked beside it finds the same days.
#[test]
fn a_panchanga_request_answers_festivals_over_its_own_days() {
    use teistro::festival::Observances;

    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    let range = ((10, 15), (11, 10));
    let text = r#"{"rules":"DHARMASINDHU"}"#;
    let with = panchanga_between(&ctx, range, None, Some(text)).unwrap();
    let without = panchanga_between(&ctx, range, None, None).unwrap();
    let both = panchanga_between(
        &ctx,
        range,
        Some(r#"{"rules":"RAMAN_MARRIAGE"}"#),
        Some(text),
    )
    .unwrap();
    let schema = schemas::panchanga();
    let (with, without, both) = (
        Reader::parse(&with, &schema).unwrap(),
        Reader::parse(&without, &schema).unwrap(),
        Reader::parse(&both, &schema).unwrap(),
    );
    for asked in [&with, &both] {
        assert_eq!(
            asked.text("content_hashes").unwrap(),
            without.text("content_hashes").unwrap()
        );
    }
    assert_eq!(without.text("festivals").unwrap(), "");
    assert_eq!(
        both.text("festivals").unwrap(),
        with.text("festivals").unwrap()
    );
    assert_ne!(both.text("muhurta").unwrap(), "");

    let envelope: serde_json::Value =
        serde_json::from_str(with.text("festivals").unwrap()).unwrap();
    let provenance: teistro::Provenance =
        serde_json::from_value(envelope["provenance"].clone()).unwrap();
    assert_eq!(
        provenance.content_hash,
        teistro::content_hash(&envelope["value"])
    );
    assert_eq!(
        envelope["value"]["observances"][0]["day"]["calendar"],
        "calendar.GREGORIAN"
    );
    let answer: Observances = serde_json::from_value(envelope["value"].clone()).unwrap();
    let sdk = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap();
    let date = |month, day| teistro::CalendarDate::defined(Calendar::Gregorian, 2026, month, day);
    let expected = sdk
        .almanac()
        .festivals(
            &date(10, 15),
            &date(11, 10),
            &teistro::quantity::Place::try_from_degrees(27.7172, 85.324, 1400.0).unwrap(),
            teistro::UtcOffset::try_from_seconds(20_700).unwrap(),
            &teistro::FestivalRequest::from_json(text).unwrap(),
        )
        .unwrap();
    assert_eq!(answer, expected.value);
    assert_eq!(provenance.input_hash, expected.provenance.input_hash);
    let rules: Vec<&str> = answer.observances.iter().map(|o| o.rule.as_str()).collect();
    assert_eq!(
        rules,
        [
            "MAHA_NAVAMI",
            "VIJAYA_DASHAMI",
            "DEVI_VISARJAN",
            "SANKASHTA_CHATURTHI",
            "KARAKA_CHATURTHI",
            "LAKSHMI_PUJA",
            "BALI_PRATIPADA"
        ]
    );
}

/// The lunar years beside a panchanga request's days
/// (`calendar-indian-lunisolar.md` §10): asked by a bit, the days the
/// ones asked without it, the section the façade's years with their
/// members in full and sealed over what it holds; an unknown bit asks
/// for nothing.
#[test]
fn a_panchanga_request_answers_the_years_its_days_fall_in() {
    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    // Across Chaitra Shukla Pratipada of VS 2083, 19 March 2026.
    let range = ((3, 10), (4, 10));
    let asked = |sections| panchanga_asked(&ctx, range, (None, None), sections).unwrap();
    let (with, without, unknown) = (asked(TS_PANCHANGA_YEARS), asked(0), asked(1 << 31));
    let schema = schemas::panchanga();
    let (with, without, unknown) = (
        Reader::parse(&with, &schema).unwrap(),
        Reader::parse(&without, &schema).unwrap(),
        Reader::parse(&unknown, &schema).unwrap(),
    );
    assert_eq!(
        with.text("content_hashes").unwrap(),
        without.text("content_hashes").unwrap()
    );
    assert_eq!(without.text("years").unwrap(), "");
    assert_eq!(unknown.text("years").unwrap(), "");

    let envelope: serde_json::Value = serde_json::from_str(with.text("years").unwrap()).unwrap();
    let provenance: teistro::Provenance =
        serde_json::from_value(envelope["provenance"].clone()).unwrap();
    assert_eq!(
        provenance.content_hash,
        teistro::content_hash(&envelope["value"])
    );
    let named: Vec<&str> = envelope["value"]
        .as_array()
        .unwrap()
        .iter()
        .map(|year| year["samvatsara"].as_str().unwrap())
        .collect();
    assert_eq!(named, ["samvatsara.SIDDHARTHI", "samvatsara.RAUDRA"]);

    let years: Vec<teistro::LunarYear> = serde_json::from_value(envelope["value"].clone()).unwrap();
    let sdk = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap();
    let date = |month, day| teistro::CalendarDate::defined(Calendar::Gregorian, 2026, month, day);
    let expected = sdk
        .almanac()
        .years(
            &date(3, 10),
            &date(4, 10),
            &teistro::quantity::Place::try_from_degrees(27.7172, 85.324, 1400.0).unwrap(),
            teistro::UtcOffset::try_from_seconds(20_700).unwrap(),
        )
        .unwrap();
    assert_eq!(years, expected.value);
    assert_eq!(provenance.input_hash, expected.provenance.input_hash);
    let vikrama: Vec<i32> = years.iter().map(|year| year.vikrama).collect();
    assert_eq!(vikrama, [2082, 2083]);
}

/// The eclipses beside a panchanga request's days (`eclipses.md` §5):
/// asked by a bit beside the years', the days the ones asked without it,
/// the section the façade's envelope in camelCase, its kinds written in
/// full, and sealed over what it holds.
#[test]
fn a_panchanga_request_answers_the_eclipses_its_days_hold() {
    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    // The annular solar eclipse of 17 February 2026 and the total lunar
    // eclipse of 3 March.
    let range = ((2, 15), (3, 5));
    let asked = |sections| panchanga_asked(&ctx, range, (None, None), sections).unwrap();
    let schema = schemas::panchanga();
    let (with, without, both) = (
        asked(TS_PANCHANGA_ECLIPSES),
        asked(0),
        asked(TS_PANCHANGA_ECLIPSES | TS_PANCHANGA_YEARS),
    );
    let (with, without, both) = (
        Reader::parse(&with, &schema).unwrap(),
        Reader::parse(&without, &schema).unwrap(),
        Reader::parse(&both, &schema).unwrap(),
    );
    assert_eq!(
        with.text("content_hashes").unwrap(),
        without.text("content_hashes").unwrap()
    );
    assert_eq!(without.text("eclipses").unwrap(), "");
    assert_eq!(with.text("years").unwrap(), "");
    assert_eq!(
        both.text("eclipses").unwrap(),
        with.text("eclipses").unwrap()
    );
    assert_ne!(both.text("years").unwrap(), "");

    let envelope: serde_json::Value = serde_json::from_str(with.text("eclipses").unwrap()).unwrap();
    let provenance: teistro::Provenance =
        serde_json::from_value(envelope["provenance"].clone()).unwrap();
    assert_eq!(
        provenance.content_hash,
        teistro::content_hash(&envelope["value"])
    );
    assert_eq!(
        envelope["value"]["lunar"][0]["eclipse"]["kind"],
        "lunar_eclipse_kind.TOTAL"
    );
    assert_eq!(
        envelope["value"]["solar"][0]["eclipse"]["kind"],
        "solar_eclipse_kind.ANNULAR"
    );
    assert!(envelope["value"]["lunar"][0]["eclipse"]["umbralMagnitude"].is_number());
    assert!(envelope["value"]["lunar"][0]["here"]["p1"]["altitudeDeg"].is_number());
    // The largest phase seen crosses with its reason as a key, its moment
    // null exactly when nothing is seen.
    let largest = &envelope["value"]["lunar"][0]["here"]["seenMaximum"];
    let why = largest["why"].as_str().unwrap();
    assert!(
        teistro::eclipse::SeenAt::ALL
            .iter()
            .any(|member| member.key() == why),
        "{why}"
    );
    assert_eq!(largest["moment"].is_null(), why == "NOT_SEEN");
    assert_eq!(largest["umbralMagnitude"].is_null(), why == "NOT_SEEN");

    let sdk = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap();
    let date = |month, day| teistro::CalendarDate::defined(Calendar::Gregorian, 2026, month, day);
    let expected = sdk
        .almanac()
        .eclipses(
            &date(2, 15),
            &date(3, 5),
            &teistro::quantity::Place::try_from_degrees(27.7172, 85.324, 1400.0).unwrap(),
            teistro::UtcOffset::try_from_seconds(20_700).unwrap(),
        )
        .unwrap();
    assert_eq!(envelope["value"], expected.value.in_full().unwrap());
    assert_eq!(provenance.input_hash, expected.provenance.input_hash);
}

/// A day's lagna table crosses only when its bit asks for it, and the
/// days themselves stay out when theirs does, what was asked beside them
/// still answered (`amrit-kalam-and-lagnas.md` §2).
#[test]
fn a_panchanga_request_carries_lagnas_and_leaves_out_days_by_their_bits() {
    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    let range = ((10, 20), (10, 20));
    let asked = |sections| panchanga_asked_in(&ctx, 2025, range, (None, None), sections).unwrap();
    let schema = schemas::panchanga();
    let (lagnas, plain, without) = (
        asked(TS_PANCHANGA_LAGNAS),
        asked(0),
        asked(TS_PANCHANGA_WITHOUT_DAYS | TS_PANCHANGA_NEPAL_SAMBAT),
    );
    let (lagnas, plain, without) = (
        Reader::parse(&lagnas, &schema).unwrap(),
        Reader::parse(&plain, &schema).unwrap(),
        Reader::parse(&without, &schema).unwrap(),
    );
    assert!(lagnas.count("lagnas").unwrap() > 0);
    assert_eq!(plain.count("lagnas"), Some(0));
    assert_eq!(plain.count("homa_ahuti"), Some(0));
    let ahuti = asked(TS_PANCHANGA_HOMA_AHUTI);
    let ahuti = Reader::parse(&ahuti, &schema).unwrap();
    assert!(ahuti.count("homa_ahuti").unwrap() >= ahuti.count("nakshatra").unwrap());
    assert_eq!(plain.count("markers"), Some(0));
    // A month holds a junction star and the Moon's Scorpio at least once.
    let wide = ((10, 1), (10, 31));
    let marked = panchanga_asked_in(&ctx, 2025, wide, (None, None), TS_PANCHANGA_MARKERS).unwrap();
    let marked = Reader::parse(&marked, &schema).unwrap();
    assert!(
        marked.count("markers").unwrap() >= 3,
        "{:?}",
        marked.count("markers")
    );
    assert_eq!(plain.count("gowri"), Some(0));
    let gowri = asked(TS_PANCHANGA_GOWRI);
    let gowri = Reader::parse(&gowri, &schema).unwrap();
    assert_eq!(
        gowri.count("gowri"),
        Some(16),
        "eight by day and eight by night"
    );
    // #533: a Monday's vara vela, kaala vela and kaala ratri, only on asking.
    assert_eq!(plain.count("velas"), Some(0));
    let velas = asked(TS_PANCHANGA_VELAS);
    let velas = Reader::parse(&velas, &schema).unwrap();
    assert_eq!(velas.count("velas"), Some(3), "one of each on a Monday");
    // SR-104: one band a day, Delta T measured in 2025, so a limb's band
    // is milliseconds and a sunrise's a 365th of it.
    assert_eq!(plain.count("uncertainty"), Some(0));
    let banded = asked(TS_PANCHANGA_UNCERTAINTY);
    let banded = Reader::parse(&banded, &schema).unwrap();
    assert_eq!(banded.count("uncertainty"), Some(1));
    let float = |column| banded.column("uncertainty", column).unwrap()[0].as_f64();
    assert!((float("delta_t_seconds") - 69.2).abs() < 0.2);
    assert!(float("limbs_seconds") > 0.0 && float("limbs_seconds") < 0.01);
    assert!(float("sunrise_seconds") * 300.0 < float("limbs_seconds"));
    assert_eq!(
        banded.column("uncertainty", "band").unwrap()[0],
        ScalarValue::Uint(1),
        "MEASURED"
    );
    assert_eq!(plain.count("days"), Some(1));
    assert_eq!(without.count("days"), Some(0));
    assert_ne!(without.text("nepal_sambat").unwrap(), "");
}

/// A calendar id no calendar has is refused by its field.
#[test]
fn a_panchanga_request_in_no_calendar_is_refused_by_its_field() {
    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    let request = sized(
        TsPanchangaRequest {
            struct_size: 0,
            calendar: 0xFFFF,
            sky_step_minutes: 0,
            from_year: 2026,
            from_month: 1,
            from_day: 1,
            to_month: 1,
            to_day: 1,
            to_year: 2026,
            latitude_deg: 27.7172,
            longitude_deg: 85.324,
            altitude_m: 1400.0,
            utc_offset_seconds: 20_700,
            sections: 0,
            muhurta_json: ptr::null(),
            festivals_json: ptr::null(),
            zone_json: ptr::null(),
        },
        |r, s| r.struct_size = s,
    );
    let mut blob = TsBlob::empty();
    // SAFETY: a live context, a valid request and a valid slot.
    let status = unsafe { ts_panchanga_days(ctx.handle, &raw const request, &raw mut blob) };
    assert_eq!(status, Status::InvalidArg);
    assert_eq!(ctx.last_error().2.as_deref(), Some("calendar"));
}

/// Each day's Nepal Sambat date beside a panchanga request's days
/// (`calendar-indian-lunisolar.md` §11): asked by its own bit, one per
/// day in the days' order, its paksha written in full, sealed over what
/// it holds, and the year turning at Kachhala's first day.
#[test]
fn a_panchanga_request_answers_each_days_sky_at_its_step() {
    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    let range = ((10, 20), (10, 21));
    let asked = |sections, step| panchanga_stepped(&ctx, 2025, range, (None, None), sections, step);
    let schema = schemas::panchanga();
    let (with, without) = (asked(TS_PANCHANGA_SKY, 60).unwrap(), asked(0, 0).unwrap());
    let (with, without) = (
        Reader::parse(&with, &schema).unwrap(),
        Reader::parse(&without, &schema).unwrap(),
    );
    assert_eq!(
        with.text("content_hashes").unwrap(),
        without.text("content_hashes").unwrap()
    );
    assert_eq!(without.text("sky").unwrap(), "");
    let envelope: serde_json::Value = serde_json::from_str(with.text("sky").unwrap()).unwrap();
    let provenance: teistro::Provenance =
        serde_json::from_value(envelope["provenance"].clone()).unwrap();
    assert_eq!(
        provenance.content_hash,
        teistro::content_hash(&envelope["value"])
    );
    let days = envelope["value"].as_array().unwrap();
    assert_eq!(days.len(), 2);
    assert_eq!(days[0]["stepMinutes"], 60);
    assert_eq!(days[0]["sun"]["state"], "CROSSES");
    assert!(days[0]["moon"]["track"][0]["moon"]["illuminatedFraction"].is_f64());

    // Zero is the default's ten minutes, in the same field.
    let ten = asked(TS_PANCHANGA_SKY, 0).unwrap();
    let ten = Reader::parse(&ten, &schema).unwrap();
    let ten: serde_json::Value = serde_json::from_str(ten.text("sky").unwrap()).unwrap();
    assert_eq!(ten["value"][0]["stepMinutes"], 10);

    // A step past the most, and a step with nothing to step, say so.
    assert_eq!(
        asked(TS_PANCHANGA_SKY, 241).unwrap_err().2.as_deref(),
        Some("sky_step_minutes")
    );
    assert_eq!(
        asked(0, 60).unwrap_err().2.as_deref(),
        Some("sky_step_minutes")
    );
}

#[test]
fn a_panchanga_request_answers_each_days_nepal_sambat_date() {
    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    // Kartika's new moon of 2025 and the 1st after it, which opened 1146.
    let range = ((10, 20), (10, 23));
    let asked = |sections| panchanga_asked_in(&ctx, 2025, range, (None, None), sections).unwrap();
    let schema = schemas::panchanga();
    let (with, without) = (asked(TS_PANCHANGA_NEPAL_SAMBAT), asked(0));
    let (with, without) = (
        Reader::parse(&with, &schema).unwrap(),
        Reader::parse(&without, &schema).unwrap(),
    );
    assert_eq!(
        with.text("content_hashes").unwrap(),
        without.text("content_hashes").unwrap()
    );
    assert_eq!(without.text("nepal_sambat").unwrap(), "");
    assert_eq!(with.text("years").unwrap(), "");

    let envelope: serde_json::Value =
        serde_json::from_str(with.text("nepal_sambat").unwrap()).unwrap();
    let provenance: teistro::Provenance =
        serde_json::from_value(envelope["provenance"].clone()).unwrap();
    assert_eq!(
        provenance.content_hash,
        teistro::content_hash(&envelope["value"])
    );
    let read: Vec<(i64, i64, &str)> = envelope["value"]
        .as_array()
        .unwrap()
        .iter()
        .map(|date| {
            (
                date["year"].as_i64().unwrap(),
                date["month"].as_i64().unwrap(),
                date["paksha"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        read,
        [
            (1145, 12, "paksha.KRISHNA"),
            (1145, 12, "paksha.KRISHNA"),
            (1146, 1, "paksha.SHUKLA"),
            (1146, 1, "paksha.SHUKLA"),
        ]
    );

    let sdk = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap();
    let date = |day| teistro::CalendarDate::defined(Calendar::Gregorian, 2025, 10, day);
    let (days, _) = sdk
        .almanac()
        .of_each(
            &date(20),
            &date(23),
            &teistro::quantity::Place::try_from_degrees(27.7172, 85.324, 1400.0).unwrap(),
            teistro::UtcOffset::try_from_seconds(20_700).unwrap(),
        )
        .unwrap();
    let expected: Vec<teistro::NepalSambatDate> = days
        .value
        .iter()
        .map(teistro::Panchanga::nepal_sambat)
        .collect();
    assert_eq!(
        envelope["value"],
        teistro::NepalSambatDate::in_full(&expected).unwrap()
    );
}

/// `festivals.observer` through the C ABI (`03-design/festival-traditions.md`,
/// SR-116): a context opened with the Vaishnava observer answers the
/// Vaishnava's Ekadashi alone of *Dharmasindhu*'s three, each on the day the
/// default answer gives it; an observer no tradition is refused by its knob.
#[test]
fn a_context_s_observer_keeps_one_tradition_s_ekadashi() {
    use teistro::festival::Observances;

    let fasts = |settings: Option<&str>| {
        let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, settings, None).unwrap();
        let blob = panchanga_between(
            &ctx,
            ((10, 15), (11, 10)),
            None,
            Some(r#"{"rules":"DHARMASINDHU"}"#),
        )
        .unwrap();
        let schema = schemas::panchanga();
        let read = Reader::parse(&blob, &schema).unwrap();
        let envelope: serde_json::Value =
            serde_json::from_str(read.text("festivals").unwrap()).unwrap();
        let answer: Observances = serde_json::from_value(envelope["value"].clone()).unwrap();
        answer
            .ekadashis
            .into_iter()
            .map(|fast| (fast.rule, fast.day.month, fast.day.day))
            .collect::<Vec<_>>()
    };
    let every = fasts(None);
    let vaishnava = fasts(Some(r#"{"festivals": {"observer": "VAISHNAVA"}}"#));
    assert_ne!(vaishnava, []);
    assert_eq!(
        vaishnava,
        every
            .into_iter()
            .filter(|fast| fast.0 == "EKADASHI_VAISHNAVA")
            .collect::<Vec<_>>()
    );
    let refused = Ctx::new(
        0,
        None,
        Some(r#"{"festivals": {"observer": "SHAIVA"}}"#),
        None,
    )
    .unwrap_err();
    assert_eq!(refused.2.as_deref(), Some("settings.festivals.observer"));
}

#[test]
fn a_festivals_record_is_refused_by_the_key_that_is_wrong() {
    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    for (text, field) in [
        (r#"{"rules":"DHARMA"}"#, "festivals.rules"),
        (
            r#"{"rules":["DHARMASINDHU","DHARMA"]}"#,
            "festivals.rules[1]",
        ),
        (r#"{"rules":["DHARMASINDHU"],"most":1}"#, "festivals.most"),
        ("[]", "festivals"),
    ] {
        let (status, message, named, ..) =
            panchanga_between(&ctx, ((10, 15), (10, 16)), None, Some(text)).unwrap_err();
        assert_eq!(status, Status::InvalidArg, "{text}: {message}");
        assert_eq!(named.as_deref(), Some(field), "{text}: {message}");
    }
}

#[test]
fn a_muhurta_record_is_refused_by_the_key_that_is_wrong() {
    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    for (text, field) in [
        (r#"{"rules":"RAMAN"}"#, "muhurta.rules"),
        (r#"{"rules":"RAMAN_MARRIAGE","most":0}"#, "muhurta.most"),
        (
            r#"{"rules":"RAMAN_MARRIAGE","ranking":"BASELINE"}"#,
            "muhurta.rules.baseline",
        ),
        (
            r#"{"rules":"RAMAN_MARRIAGE","asta":"SURYA"}"#,
            "muhurta.asta",
        ),
        ("[]", "muhurta"),
    ] {
        let (status, message, named, ..) = panchanga_days(&ctx, Some(text)).unwrap_err();
        assert_eq!(status, Status::InvalidArg, "{text}: {message}");
        assert_eq!(named.as_deref(), Some(field), "{text}: {message}");
    }
}

/// Progressions cross: a request's `progressions_json` answers every
/// chart's progressed chart and direction in `progressions`, the planets in
/// `progressed_grahas` and `directed_grahas`, and the contacts in
/// `progressed_contacts` ragged by the row's count, each cell the façade's
/// own to the bit; none asked is empty sections, and a refusal is named by
/// the field the caller wrote (`03-design/western-progressions.md`).
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one assertion per column of four sections"
)]
fn a_chart_request_answers_the_progressions() {
    let ctx = Ctx::with_ephemeris(
        0,
        TsEphemeris::Builtin,
        Some("western-tropical-default"),
        None,
        None,
    )
    .unwrap();
    // Leo's birth and three more at London, read at one instant of life.
    let instants = [
        2_400_629.742_361_111,
        2_405_000.25,
        2_410_321.9,
        2_415_020.5,
    ];
    let base = chart_request(&instants, (51.5, -0.12), 0);
    let asked_text = r#"{"at": 2430000.5, "year": "NOON_SIDEREAL_TIME", "angles": "SOLAR_ARC_LONGITUDE",
        "contacts": {"from": 2425000.5, "to": 2428000.5, "grahas": ["MOON", "SUN"], "points": ["LAGNA", "MARS", "VENUS"],
                     "parallels": {"orbDeg": 1.5}, "mutual": true}}"#;
    let asked_json = CString::new(asked_text).unwrap();
    let bytes = chart_blob(
        &ctx,
        // Every section the batch can ask for, so the façade's bare
        // request below holds that a progressed chart is founded on the
        // batch's foundation alone: the sections cost, and change nothing.
        // The one exception is the outer planets, which the birth then
        // carries and its later charts place too. The avakahada is left
        // out as `with_everything` leaves it out: a tropical chart
        // refuses it.
        &TsChartRequest {
            progressions_json: asked_json.as_ptr(),
            sections: !teistro_ffi::chart::TS_CHART_AVAKAHADA,
            ..base
        },
    )
    .unwrap_or_else(|status| panic!("{status:?}: {:?}", ctx.last_error()));
    let schema = schemas::charts();
    let reader = Reader::parse(&bytes, &schema).unwrap();

    let sdk = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .profile("western-tropical-default")
        .build()
        .unwrap();
    let place = teistro::quantity::Place::try_from_degrees(51.5, -0.12, 0.0).unwrap();
    let request =
        teistro::ChartRequest::at(place, teistro::UtcOffset::try_from_seconds(0).unwrap());
    let natal = sdk
        .chart()
        .readings(
            &instants
                .iter()
                .map(|&jd| teistro::quantity::JulianDay::<teistro::quantity::Utc>::literal(jd))
                .collect::<Vec<_>>(),
            &request.clone().with_outer_planets(),
        )
        .unwrap()
        .value;
    let asked = teistro::ProgressionsRequest::from_json(asked_text).unwrap();
    let expected: Vec<teistro::Progressions> = natal
        .iter()
        .map(|document| {
            sdk.chart()
                .progressions(document, &asked, &request)
                .unwrap()
        })
        .collect();
    let ints = |section: &str, name: &str| -> Vec<i64> {
        reader
            .column(section, name)
            .unwrap()
            .into_iter()
            .map(ScalarValue::as_i64)
            .collect()
    };
    let bits = |section: &str, name: &str| -> Vec<u64> {
        reader
            .column(section, name)
            .unwrap()
            .into_iter()
            .map(|cell| cell.as_f64().to_bits())
            .collect()
    };
    let progressed = |read: &dyn Fn(&teistro::Progressed) -> f64| -> Vec<u64> {
        expected
            .iter()
            .map(|one| read(one.progressed.as_ref().unwrap()).to_bits())
            .collect()
    };
    let directed = |read: &dyn Fn(&teistro::Directed) -> f64| -> Vec<u64> {
        expected
            .iter()
            .map(|one| read(one.directed.as_ref().unwrap()).to_bits())
            .collect()
    };

    // A row a chart.
    assert_eq!(bits("progressions", "life"), progressed(&|p| p.life.get()));
    assert_eq!(bits("progressions", "sky"), progressed(&|p| p.sky.get()));
    assert_eq!(
        bits("progressions", "armc_deg"),
        progressed(&|p| p.armc_deg)
    );
    assert_eq!(
        bits("progressions", "ascendant_deg"),
        progressed(&|p| p.angles.ascendant_deg)
    );
    assert_eq!(
        bits("progressions", "midheaven_deg"),
        progressed(&|p| p.angles.midheaven_deg)
    );
    assert_eq!(bits("progressions", "arc_deg"), directed(&|d| d.arc_deg));
    assert_eq!(
        bits("progressions", "directed_ascendant_deg"),
        directed(&|d| d.ascendant_deg)
    );
    assert_eq!(
        bits("progressions", "directed_midheaven_deg"),
        directed(&|d| d.midheaven_deg)
    );
    let contacts: Vec<&teistro::ProgressedContact> = expected
        .iter()
        .flat_map(|one| one.contacts.as_deref().unwrap())
        .collect();
    assert!(!contacts.is_empty(), "the window holds contacts");
    assert_eq!(
        ints("progressions", "contact_count"),
        expected
            .iter()
            .map(|one| i64::try_from(one.contacts.as_ref().unwrap().len()).unwrap())
            .collect::<Vec<_>>()
    );

    assert_eq!(
        ints("progressions", "contacts_asked"),
        vec![1; instants.len()]
    );

    // The parallels, ragged the same way.
    assert_eq!(
        ints("progressions", "parallels_asked"),
        vec![1; instants.len()]
    );
    assert_eq!(
        ints("progressions", "parallel_count"),
        expected
            .iter()
            .map(|one| i64::try_from(one.parallels.as_ref().unwrap().len()).unwrap())
            .collect::<Vec<_>>()
    );
    let parallels: Vec<&teistro::ProgressedParallel> = expected
        .iter()
        .flat_map(|one| one.parallels.as_deref().unwrap())
        .collect();
    assert!(!parallels.is_empty(), "the window holds parallels");
    let parallel_bits = |read: &dyn Fn(&teistro::ProgressedParallel) -> f64| -> Vec<u64> {
        parallels.iter().map(|row| read(row).to_bits()).collect()
    };
    let instant_or_nan = |at: Option<teistro::quantity::JulianDay<teistro::quantity::Utc>>| {
        at.map_or(f64::NAN, teistro::quantity::JulianDay::get)
    };
    assert_eq!(
        bits("progressed_parallels", "closest"),
        parallel_bits(&|row| row.closest.get())
    );
    assert_eq!(
        bits("progressed_parallels", "enters"),
        parallel_bits(&|row| instant_or_nan(row.enters))
    );
    assert_eq!(
        bits("progressed_parallels", "leaves"),
        parallel_bits(&|row| instant_or_nan(row.leaves))
    );
    assert_eq!(
        bits("progressed_parallels", "closest_deg"),
        parallel_bits(&|row| row.closest_deg)
    );
    let parallel_ints = |read: &dyn Fn(&teistro::ProgressedParallel) -> i64| -> Vec<i64> {
        parallels.iter().map(|row| read(row)).collect()
    };
    assert_eq!(
        ints("progressed_parallels", "graha"),
        parallel_ints(&|row| i64::from(row.graha.id()))
    );
    assert_eq!(
        ints("progressed_parallels", "to_lagna"),
        parallel_ints(&|row| i64::from(row.to == teistro::NatalPoint::Lagna))
    );
    assert_eq!(
        ints("progressed_parallels", "to_graha"),
        parallel_ints(&|row| match row.to {
            teistro::NatalPoint::Graha { graha } => i64::from(graha.id()),
            teistro::NatalPoint::Lagna | teistro::NatalPoint::Midheaven => 0,
        })
    );
    assert_eq!(
        ints("progressed_parallels", "to_midheaven"),
        parallel_ints(&|row| i64::from(row.to == teistro::NatalPoint::Midheaven))
    );
    assert_eq!(
        ints("progressed_parallels", "contrary"),
        parallel_ints(&|row| i64::from(row.contrary))
    );

    // The progressed planets among themselves, ragged the same way.
    assert_eq!(
        ints("progressions", "mutual_asked"),
        vec![1; instants.len()]
    );
    assert_eq!(
        ints("progressions", "mutual_count"),
        expected
            .iter()
            .map(|one| i64::try_from(one.mutual.as_ref().unwrap().len()).unwrap())
            .collect::<Vec<_>>()
    );
    let mutual: Vec<&teistro::MutualContact> = expected
        .iter()
        .flat_map(|one| one.mutual.as_deref().unwrap())
        .collect();
    assert!(!mutual.is_empty(), "the window holds mutual contacts");
    assert_eq!(
        bits("progressed_mutual_contacts", "life"),
        mutual
            .iter()
            .map(|c| c.life.get().to_bits())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        bits("progressed_mutual_contacts", "sky"),
        mutual
            .iter()
            .map(|c| c.sky.get().to_bits())
            .collect::<Vec<_>>()
    );
    for (name, read) in [
        (
            "first",
            &(|c: &teistro::MutualContact| i64::from(c.first.id()))
                as &dyn Fn(&teistro::MutualContact) -> i64,
        ),
        ("second", &|c: &teistro::MutualContact| {
            i64::from(c.second.id())
        }),
        ("angle", &|c: &teistro::MutualContact| i64::from(c.angle)),
    ] {
        assert_eq!(
            ints("progressed_mutual_contacts", name),
            mutual.iter().map(|c| read(c)).collect::<Vec<_>>(),
            "{name}"
        );
    }

    // The planets, the same number a chart: every section asked, so the
    // nine and then the outer three.
    let grahas: Vec<&teistro_chart::foundation::GrahaPosition> = expected
        .iter()
        .flat_map(|one| {
            let later = &one.progressed.as_ref().unwrap().chart.value.foundation;
            later.grahas.iter().chain(&later.outer)
        })
        .collect();
    assert_eq!(grahas.len(), instants.len() * 12);
    assert_eq!(
        ints("progressed_grahas", "graha"),
        grahas
            .iter()
            .map(|at| i64::from(at.graha.id()))
            .collect::<Vec<_>>()
    );
    for (column, read) in [
        (
            "longitude_deg",
            (|at: &teistro_chart::foundation::GrahaPosition| at.longitude_deg)
                as fn(&teistro_chart::foundation::GrahaPosition) -> f64,
        ),
        ("tropical_deg", |at| at.tropical_deg),
        ("speed_deg_per_day", |at| at.speed_deg_per_day),
    ] {
        assert_eq!(
            bits("progressed_grahas", column),
            grahas
                .iter()
                .map(|at| read(at).to_bits())
                .collect::<Vec<_>>(),
            "{column}"
        );
    }
    let moved: Vec<&teistro::DirectedPlanet> = expected
        .iter()
        .flat_map(|one| &one.directed.as_ref().unwrap().planets)
        .collect();
    assert_eq!(
        ints("directed_grahas", "graha"),
        moved
            .iter()
            .map(|at| i64::from(at.graha.id()))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        bits("directed_grahas", "longitude_deg"),
        moved
            .iter()
            .map(|at| at.longitude_deg.to_bits())
            .collect::<Vec<_>>()
    );

    // The contacts, ragged.
    assert_eq!(
        bits("progressed_contacts", "life"),
        contacts
            .iter()
            .map(|c| c.life.get().to_bits())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        bits("progressed_contacts", "sky"),
        contacts
            .iter()
            .map(|c| c.sky.get().to_bits())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        ints("progressed_contacts", "graha"),
        contacts
            .iter()
            .map(|c| i64::from(c.graha.id()))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        ints("progressed_contacts", "to_lagna"),
        contacts
            .iter()
            .map(|c| i64::from(c.to == teistro::NatalPoint::Lagna))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        ints("progressed_contacts", "to_graha"),
        contacts
            .iter()
            .map(|c| match c.to {
                teistro::NatalPoint::Graha { graha } => i64::from(graha.id()),
                teistro::NatalPoint::Lagna | teistro::NatalPoint::Midheaven => 0,
            })
            .collect::<Vec<_>>()
    );
    assert_eq!(
        ints("progressed_contacts", "to_midheaven"),
        contacts
            .iter()
            .map(|c| i64::from(c.to == teistro::NatalPoint::Midheaven))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        ints("progressed_contacts", "angle"),
        contacts
            .iter()
            .map(|c| i64::from(c.angle))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        ints("progressed_contacts", "motion"),
        contacts
            .iter()
            .map(|c| i64::from(teistro_ffi::chart::TsMotion::from(c.motion) as u8))
            .collect::<Vec<_>>()
    );

    // None asked is empty sections.
    let bytes = chart_blob(&ctx, &base).unwrap();
    let reader = Reader::parse(&bytes, &schema).unwrap();
    for (section, column) in [
        ("progressions", "life"),
        ("progressed_grahas", "graha"),
        ("directed_grahas", "graha"),
        ("progressed_contacts", "life"),
    ] {
        assert_eq!(
            reader.column(section, column).unwrap().len(),
            0,
            "{section}"
        );
    }

    // A refusal is named by the field the caller wrote.
    let refused = CString::new(r#"{"at": 2430000.5, "direction": {"PER_YEAR": 0}}"#).unwrap();
    let status = chart_blob(
        &ctx,
        &TsChartRequest {
            progressions_json: refused.as_ptr(),
            ..base
        },
    )
    .unwrap_err();
    assert_eq!(status, Status::InvalidArg);
    assert_eq!(
        ctx.last_error().2.as_deref(),
        Some("progressions.direction")
    );
}

/// The Western aspects cross: a request's `western_aspects_json` answers
/// every chart's count in `western_aspects` and its rows in
/// `western_aspect_rows`, ragged by that count, each cell the façade's own
/// to the bit and the outer three among the pairs when the batch placed
/// them; none asked is empty sections, and refusals are named under the
/// record's root, the request's and the reading's alike
/// (`03-design/western-aspects.md`).
#[test]
fn a_chart_request_answers_the_western_aspects() {
    use teistro_ffi::chart::TsWesternAspect;

    let ctx = Ctx::with_ephemeris(
        0,
        TsEphemeris::Builtin,
        Some("western-tropical-default"),
        None,
        None,
    )
    .unwrap();
    // Edward VII's birth (Leo, *How to Judge a Nativity*, p. 295) and two more.
    let instants = [2_393_783.95, 2_420_000.25, 2_451_545.0];
    let base = chart_request(&instants, (51.501, -0.142), 0);
    let asked_json = CString::new("{}").unwrap();
    let bytes = chart_blob(
        &ctx,
        &TsChartRequest {
            western_aspects_json: asked_json.as_ptr(),
            sections: teistro_ffi::chart::TS_CHART_OUTER,
            ..base
        },
    )
    .unwrap_or_else(|status| panic!("{status:?}: {:?}", ctx.last_error()));
    let schema = schemas::charts();
    let reader = Reader::parse(&bytes, &schema).unwrap();

    let sdk = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .profile("western-tropical-default")
        .build()
        .unwrap();
    let place = teistro::quantity::Place::try_from_degrees(51.501, -0.142, 0.0).unwrap();
    let request =
        teistro::ChartRequest::at(place, teistro::UtcOffset::try_from_seconds(0).unwrap())
            .with_outer_planets();
    let expected: Vec<Vec<teistro::WesternAspectRow>> = sdk
        .chart()
        .readings(
            &instants
                .iter()
                .map(|&jd| teistro::quantity::JulianDay::<teistro::quantity::Utc>::literal(jd))
                .collect::<Vec<_>>(),
            &request,
        )
        .unwrap()
        .value
        .iter()
        .map(|document| {
            sdk.chart()
                .western_aspects(document, &teistro::AspectRequest::default())
                .unwrap()
        })
        .collect();
    let rows: Vec<&teistro::WesternAspectRow> = expected.iter().flatten().collect();
    assert!(
        rows.iter()
            .any(|row| row.second == teistro::catalogue::Graha::Uranus),
        "the outer three are among the pairs"
    );
    let ints = |section: &str, name: &str| -> Vec<i64> {
        reader
            .column(section, name)
            .unwrap()
            .into_iter()
            .map(ScalarValue::as_i64)
            .collect()
    };
    let bits = |name: &str| -> Vec<u64> {
        reader
            .column("western_aspect_rows", name)
            .unwrap()
            .into_iter()
            .map(|cell| cell.as_f64().to_bits())
            .collect()
    };
    assert_eq!(
        ints("western_aspects", "count"),
        expected
            .iter()
            .map(|one| i64::try_from(one.len()).unwrap())
            .collect::<Vec<_>>()
    );
    let int_of = |read: &dyn Fn(&teistro::WesternAspectRow) -> i64| -> Vec<i64> {
        rows.iter().map(|row| read(row)).collect()
    };
    let bits_of = |read: &dyn Fn(&teistro::WesternAspectRow) -> f64| -> Vec<u64> {
        rows.iter().map(|row| read(row).to_bits()).collect()
    };
    assert_eq!(
        ints("western_aspect_rows", "first"),
        int_of(&|row| i64::from(row.first.id()))
    );
    assert_eq!(
        ints("western_aspect_rows", "second"),
        int_of(&|row| i64::from(row.second.id()))
    );
    assert_eq!(
        ints("western_aspect_rows", "aspect"),
        int_of(&|row| i64::from(TsWesternAspect::of(row.aspect).unwrap() as u8))
    );
    assert_eq!(bits("apart_deg"), bits_of(&|row| row.apart_deg));
    assert_eq!(bits("from_exact_deg"), bits_of(&|row| row.from_exact_deg));
    assert_eq!(bits("orb_deg"), bits_of(&|row| row.orb_deg));
    assert_eq!(
        ints("western_aspect_rows", "applying"),
        int_of(&|row| i64::from(row.applying))
    );

    // None asked is empty sections.
    let bytes = chart_blob(&ctx, &base).unwrap();
    let reader = Reader::parse(&bytes, &schema).unwrap();
    for (section, column) in [
        ("western_aspects", "count"),
        ("western_aspect_rows", "first"),
    ] {
        assert_eq!(
            reader.column(section, column).unwrap().len(),
            0,
            "{section}"
        );
    }

    // A refusal is named by the field the caller wrote: in the request,
    // and in the reading, where Lilly's moieties meet Uranus.
    for (text, sections, field) in [
        (r#"{"aspects": []}"#, 0, "westernAspects.aspects"),
        (
            r#"{"orbs": {"model": "MOIETIES", "orbs": [{"graha": "SUN", "orbDeg": 17}]}}"#,
            0,
            "westernAspects.orbs.orbs",
        ),
    ] {
        let refused = CString::new(text).unwrap();
        let status = chart_blob(
            &ctx,
            &TsChartRequest {
                western_aspects_json: refused.as_ptr(),
                sections,
                ..base
            },
        )
        .unwrap_err();
        assert_eq!(status, Status::InvalidArg, "{text}");
        assert_eq!(ctx.last_error().2.as_deref(), Some(field), "{text}");
    }
}

/// Every chart's synastry with one partner crosses whole: each cell of
/// `synastry`, `synastry_rows` and the parallels' and antiscia's two
/// sections each is the facade's own, bit for bit, with
/// George V's birth (Leo, *How to Judge a Nativity*, p. 130) and another
/// read against Queen Mary's; none asked is empty sections, and a refusal
/// is named from the record's root (`03-design/western-synastry.md`).
#[test]
fn a_chart_request_answers_a_synastry_with_a_partner() {
    use teistro_ffi::chart::TsWesternAspect;
    /// A parallel row's cell, by its column's name.
    type Cell<T> = (&'static str, fn(&teistro::SynastryParallelRow) -> T);
    /// A pair in antiscion's cell, by its column's name.
    type Reflection<T> = (&'static str, fn(&teistro::AntiscionRow) -> T);

    let ctx = Ctx::with_ephemeris(
        0,
        TsEphemeris::Builtin,
        Some("western-tropical-default"),
        None,
        None,
    )
    .unwrap();
    let instants = [2_402_390.554_166_667, 2_399_390.304_166_667];
    let base = chart_request(&instants, (51.5045, -0.1366), 0);
    let text = r#"{"partner": {"instant": 2403113.499305556, "place": {"latitude": 51.5058, "longitude": -0.1878, "altitude": 0}}, "aspects": ["CONJUNCTION", "SEXTILE", "SQUARE", "TRINE", "OPPOSITION"], "parallels": {}, "antiscia": {}}"#;
    let asked_json = CString::new(text).unwrap();
    let bytes = chart_blob(
        &ctx,
        &TsChartRequest {
            synastry_json: asked_json.as_ptr(),
            sections: teistro_ffi::chart::TS_CHART_OUTER,
            ..base
        },
    )
    .unwrap_or_else(|status| panic!("{status:?}: {:?}", ctx.last_error()));
    let schema = schemas::charts();
    let reader = Reader::parse(&bytes, &schema).unwrap();

    let sdk = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .profile("western-tropical-default")
        .build()
        .unwrap();
    let place = teistro::quantity::Place::try_from_degrees(51.5045, -0.1366, 0.0).unwrap();
    let request =
        teistro::ChartRequest::at(place, teistro::UtcOffset::try_from_seconds(0).unwrap())
            .with_outer_planets();
    let charts = sdk
        .chart()
        .readings(
            &instants
                .iter()
                .map(|&jd| teistro::quantity::JulianDay::<teistro::quantity::Utc>::literal(jd))
                .collect::<Vec<_>>(),
            &request,
        )
        .unwrap()
        .value;
    let expected = sdk
        .chart()
        .synastry_with(&charts, &teistro::PartnerSynastry::from_json(text).unwrap())
        .unwrap();
    let rows: Vec<&teistro::SynastryRow> = expected.iter().flat_map(|one| &one.aspects).collect();
    let parallels: Vec<&teistro::SynastryParallelRow> = expected
        .iter()
        .flat_map(|one| one.parallels.as_deref().unwrap_or_default())
        .collect();
    assert!(!parallels.is_empty(), "the parallels cross too");
    assert!(
        rows.iter()
            .any(|row| row.second == teistro::NatalPoint::Lagna),
        "the partner's lagna is among the points"
    );
    let ints = |section: &str, name: &str| -> Vec<i64> {
        reader
            .column(section, name)
            .unwrap()
            .into_iter()
            .map(ScalarValue::as_i64)
            .collect()
    };
    let bits = |name: &str| -> Vec<u64> {
        reader
            .column("synastry_rows", name)
            .unwrap()
            .into_iter()
            .map(|cell| cell.as_f64().to_bits())
            .collect()
    };
    assert_eq!(
        ints("synastry", "count"),
        expected
            .iter()
            .map(|one| i64::try_from(one.aspects.len()).unwrap())
            .collect::<Vec<_>>()
    );
    let int_of = |read: &dyn Fn(&teistro::SynastryRow) -> i64| -> Vec<i64> {
        rows.iter().map(|row| read(row)).collect()
    };
    let bits_of = |read: &dyn Fn(&teistro::SynastryRow) -> f64| -> Vec<u64> {
        rows.iter().map(|row| read(row).to_bits()).collect()
    };
    let lagna = |point: teistro::NatalPoint| i64::from(point == teistro::NatalPoint::Lagna);
    let graha = |point: teistro::NatalPoint| match point {
        teistro::NatalPoint::Graha { graha } => i64::from(graha.id()),
        teistro::NatalPoint::Lagna | teistro::NatalPoint::Midheaven => 0,
    };
    assert_eq!(
        ints("synastry_rows", "first_lagna"),
        int_of(&|row| lagna(row.first))
    );
    assert_eq!(
        ints("synastry_rows", "first_graha"),
        int_of(&|row| graha(row.first))
    );
    assert_eq!(
        ints("synastry_rows", "second_lagna"),
        int_of(&|row| lagna(row.second))
    );
    assert_eq!(
        ints("synastry_rows", "second_graha"),
        int_of(&|row| graha(row.second))
    );
    assert_eq!(
        ints("synastry_rows", "aspect"),
        int_of(&|row| i64::from(TsWesternAspect::of(row.aspect).unwrap() as u8))
    );
    assert_eq!(bits("apart_deg"), bits_of(&|row| row.apart_deg));
    assert_eq!(bits("from_exact_deg"), bits_of(&|row| row.from_exact_deg));
    assert_eq!(bits("orb_deg"), bits_of(&|row| row.orb_deg));

    // The parallels across, counted and listed in sections of their own.
    assert_eq!(
        ints("synastry_parallels", "count"),
        expected
            .iter()
            .map(|one| i64::try_from(one.parallels.as_ref().unwrap().len()).unwrap())
            .collect::<Vec<_>>()
    );
    let across: [Cell<i64>; 5] = [
        ("first_lagna", |row| {
            i64::from(row.first == teistro::NatalPoint::Lagna)
        }),
        ("first_graha", |row| match row.first {
            teistro::NatalPoint::Graha { graha } => i64::from(graha.id()),
            teistro::NatalPoint::Lagna | teistro::NatalPoint::Midheaven => 0,
        }),
        ("second_lagna", |row| {
            i64::from(row.second == teistro::NatalPoint::Lagna)
        }),
        ("second_graha", |row| match row.second {
            teistro::NatalPoint::Graha { graha } => i64::from(graha.id()),
            teistro::NatalPoint::Lagna | teistro::NatalPoint::Midheaven => 0,
        }),
        ("contrary", |row| i64::from(row.contrary)),
    ];
    for (name, read) in across {
        assert_eq!(
            ints("synastry_parallel_rows", name),
            parallels.iter().map(|row| read(row)).collect::<Vec<_>>(),
            "{name}"
        );
    }
    let measures: [Cell<f64>; 2] = [
        ("apart_deg", |row| row.apart_deg),
        ("orb_deg", |row| row.orb_deg),
    ];
    for (name, read) in measures {
        let cells: Vec<u64> = reader
            .column("synastry_parallel_rows", name)
            .unwrap()
            .into_iter()
            .map(|cell| cell.as_f64().to_bits())
            .collect();
        assert_eq!(
            cells,
            parallels
                .iter()
                .map(|row| read(row).to_bits())
                .collect::<Vec<_>>(),
            "{name}"
        );
    }

    // The antiscia across, counted and listed in sections of their own.
    let reflected: Vec<&teistro::AntiscionRow> = expected
        .iter()
        .flat_map(|one| one.antiscia.as_deref().unwrap_or_default())
        .collect();
    assert!(!reflected.is_empty(), "the antiscia cross too");
    assert_eq!(
        ints("synastry_antiscia", "count"),
        expected
            .iter()
            .map(|one| i64::try_from(one.antiscia.as_ref().unwrap().len()).unwrap())
            .collect::<Vec<_>>()
    );
    let reflection: [Reflection<i64>; 3] = [
        ("first", |row| i64::from(row.first.id())),
        ("second", |row| i64::from(row.second.id())),
        ("contrary", |row| i64::from(row.contrary)),
    ];
    for (name, read) in reflection {
        assert_eq!(
            ints("synastry_antiscion_rows", name),
            reflected.iter().map(|row| read(row)).collect::<Vec<_>>(),
            "{name}"
        );
    }
    let reflected_measures: [Reflection<f64>; 2] = [
        ("apart_deg", |row| row.apart_deg),
        ("orb_deg", |row| row.orb_deg),
    ];
    for (name, read) in reflected_measures {
        let cells: Vec<u64> = reader
            .column("synastry_antiscion_rows", name)
            .unwrap()
            .into_iter()
            .map(|cell| cell.as_f64().to_bits())
            .collect();
        assert_eq!(
            cells,
            reflected
                .iter()
                .map(|row| read(row).to_bits())
                .collect::<Vec<_>>(),
            "{name}"
        );
    }

    // A synastry without parallels or antiscia counts neither for any
    // chart: the sections are empty, not rows of 0.
    let aspects_only =
        CString::new(text.replace(r#", "parallels": {}, "antiscia": {}"#, "")).unwrap();
    let bytes = chart_blob(
        &ctx,
        &TsChartRequest {
            synastry_json: aspects_only.as_ptr(),
            sections: teistro_ffi::chart::TS_CHART_OUTER,
            ..base
        },
    )
    .unwrap();
    let reader = Reader::parse(&bytes, &schema).unwrap();
    assert_eq!(
        reader.column("synastry", "count").unwrap().len(),
        instants.len()
    );
    for section in ["synastry_parallels", "synastry_antiscia"] {
        assert_eq!(
            reader.column(section, "count").unwrap().len(),
            0,
            "{section}"
        );
    }

    // None asked is empty sections.
    let bytes = chart_blob(&ctx, &base).unwrap();
    let reader = Reader::parse(&bytes, &schema).unwrap();
    for (section, column) in [
        ("synastry", "count"),
        ("synastry_rows", "first_lagna"),
        ("synastry_parallels", "count"),
        ("synastry_parallel_rows", "contrary"),
        ("synastry_antiscia", "count"),
        ("synastry_antiscion_rows", "first"),
    ] {
        assert_eq!(
            reader.column(section, column).unwrap().len(),
            0,
            "{section}"
        );
    }

    // A refusal is named by the field the caller wrote, under the record.
    for (text, field) in [
        (
            r#"{"partner": {"instant": 2403113.5, "place": {"latitude": 95, "longitude": 0, "altitude": 0}}}"#,
            "synastry.partner.place.latitude",
        ),
        (
            r#"{"partner": {"instant": 2403113.5, "place": {"latitude": 51.5, "longitude": 0, "altitude": 0}}, "orbs": {"model": "MOIETIES", "orbs": [{"graha": "SUN", "orbDeg": 17}]}}"#,
            "synastry.lagna",
        ),
        (
            r#"{"partner": {"instant": 2403113.5, "place": {"latitude": 51.5, "longitude": 0, "altitude": 0}}, "zodiac": "SIDEREAL"}"#,
            "synastry.zodiac",
        ),
        (
            r#"{"partner": {"instant": 2403113.5, "place": {"latitude": 51.5, "longitude": 0, "altitude": 0}}, "antiscia": {"orbs": {"model": "BY_ASPECT", "orbs": [{"aspect": "TRINE", "orbDeg": 3}]}}}"#,
            "synastry.antiscia.orbs.orbs",
        ),
        (r#"{"lagna": false}"#, "synastry.partner"),
    ] {
        let refused = CString::new(text).unwrap();
        let status = chart_blob(
            &ctx,
            &TsChartRequest {
                synastry_json: refused.as_ptr(),
                ..base
            },
        )
        .unwrap_err();
        assert_eq!(status, Status::InvalidArg, "{text}");
        assert_eq!(ctx.last_error().2.as_deref(), Some(field), "{text}");
    }
}

/// Every chart's declinations and parallels cross whole: each cell of
/// `declinations`, `declination_rows` and `parallel_rows` is the facade's
/// own, bit for bit, on George V's birth (Leo, *How to Judge a Nativity*,
/// p. 130) and another; none asked is empty sections, and a refusal is
/// named from the record's root (`03-design/western-declinations.md`).
#[test]
fn a_chart_request_answers_the_declinations_and_parallels() {
    let ctx = Ctx::with_ephemeris(
        0,
        TsEphemeris::Builtin,
        Some("western-tropical-default"),
        None,
        None,
    )
    .unwrap();
    let instants = [2_402_390.554_166_667, 2_399_390.304_166_667];
    let base = chart_request(&instants, (51.5045, -0.1366), 0);
    let text = r#"{"orbDeg": 1.5}"#;
    let asked_json = CString::new(text).unwrap();
    let bytes = chart_blob(
        &ctx,
        &TsChartRequest {
            parallels_json: asked_json.as_ptr(),
            sections: teistro_ffi::chart::TS_CHART_OUTER,
            ..base
        },
    )
    .unwrap_or_else(|status| panic!("{status:?}: {:?}", ctx.last_error()));
    let schema = schemas::charts();
    let reader = Reader::parse(&bytes, &schema).unwrap();

    let sdk = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .profile("western-tropical-default")
        .build()
        .unwrap();
    let place = teistro::quantity::Place::try_from_degrees(51.5045, -0.1366, 0.0).unwrap();
    let request =
        teistro::ChartRequest::at(place, teistro::UtcOffset::try_from_seconds(0).unwrap())
            .with_outer_planets();
    let charts = sdk
        .chart()
        .readings(
            &instants
                .iter()
                .map(|&jd| teistro::quantity::JulianDay::<teistro::quantity::Utc>::literal(jd))
                .collect::<Vec<_>>(),
            &request,
        )
        .unwrap()
        .value;
    let asked = teistro::ParallelRequest::from_json(text).unwrap();
    let declinations: Vec<teistro::Declinations> = charts
        .iter()
        .map(|chart| sdk.chart().declinations(chart).unwrap())
        .collect();
    let parallels: Vec<Vec<teistro::ParallelRow>> = charts
        .iter()
        .map(|chart| sdk.chart().parallels(chart, &asked).unwrap())
        .collect();
    assert!(
        parallels.iter().flatten().any(|row| row.contrary)
            && parallels.iter().flatten().any(|row| !row.contrary),
        "both kinds cross"
    );
    let ints = |section: &str, name: &str| -> Vec<i64> {
        reader
            .column(section, name)
            .unwrap()
            .into_iter()
            .map(ScalarValue::as_i64)
            .collect()
    };
    let bits = |section: &str, name: &str| -> Vec<u64> {
        reader
            .column(section, name)
            .unwrap()
            .into_iter()
            .map(|cell| cell.as_f64().to_bits())
            .collect()
    };
    let of = |read: &dyn Fn(&teistro::Declinations) -> f64| -> Vec<u64> {
        declinations.iter().map(|one| read(one).to_bits()).collect()
    };
    assert_eq!(
        bits("declinations", "obliquity_deg"),
        of(&|one| one.obliquity_deg)
    );
    assert_eq!(bits("declinations", "lagna_deg"), of(&|one| one.lagna_deg));
    assert_eq!(
        bits("declinations", "midheaven_deg"),
        of(&|one| one.midheaven_deg)
    );
    let count = |n: usize| i64::try_from(n).unwrap();
    assert_eq!(
        ints("declinations", "graha_count"),
        declinations
            .iter()
            .map(|one| count(one.grahas.len()))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        ints("declinations", "parallel_count"),
        parallels
            .iter()
            .map(|rows| count(rows.len()))
            .collect::<Vec<_>>()
    );
    let declined: Vec<&teistro::Declined> =
        declinations.iter().flat_map(|one| &one.grahas).collect();
    assert_eq!(
        ints("declination_rows", "graha"),
        declined
            .iter()
            .map(|one| i64::from(one.graha.id()))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        bits("declination_rows", "declination_deg"),
        declined
            .iter()
            .map(|one| one.declination_deg.to_bits())
            .collect::<Vec<_>>()
    );
    let rows: Vec<&teistro::ParallelRow> = parallels.iter().flatten().collect();
    let int_of = |read: &dyn Fn(&teistro::ParallelRow) -> i64| -> Vec<i64> {
        rows.iter().map(|row| read(row)).collect()
    };
    assert_eq!(
        ints("parallel_rows", "first"),
        int_of(&|row| i64::from(row.first.id()))
    );
    assert_eq!(
        ints("parallel_rows", "second"),
        int_of(&|row| i64::from(row.second.id()))
    );
    assert_eq!(
        ints("parallel_rows", "contrary"),
        int_of(&|row| i64::from(row.contrary))
    );
    assert_eq!(
        bits("parallel_rows", "apart_deg"),
        rows.iter()
            .map(|row| row.apart_deg.to_bits())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        bits("parallel_rows", "orb_deg"),
        rows.iter()
            .map(|row| row.orb_deg.to_bits())
            .collect::<Vec<_>>()
    );

    // None asked is empty sections.
    let bytes = chart_blob(&ctx, &base).unwrap();
    let reader = Reader::parse(&bytes, &schema).unwrap();
    for (section, column) in [
        ("declinations", "obliquity_deg"),
        ("declination_rows", "graha"),
        ("parallel_rows", "first"),
    ] {
        assert_eq!(
            reader.column(section, column).unwrap().len(),
            0,
            "{section}"
        );
    }

    // A refusal is named by the field the caller wrote, under the record.
    for (text, field) in [
        (r#"{"orbDeg": 0}"#, "parallels.orbDeg"),
        (r#"{"orbDeg": 11}"#, "parallels.orbDeg"),
        (r#"{"orb": 1}"#, "parallels.orb"),
    ] {
        let refused = CString::new(text).unwrap();
        let status = chart_blob(
            &ctx,
            &TsChartRequest {
                parallels_json: refused.as_ptr(),
                ..base
            },
        )
        .unwrap_err();
        assert_eq!(status, Status::InvalidArg, "{text}");
        assert_eq!(ctx.last_error().2.as_deref(), Some(field), "{text}");
    }
}

/// Every chart's antiscia cross whole: each cell of `antiscia`,
/// `antiscion_points` and `antiscion_rows` is the facade's own, bit for
/// bit, on George V's birth and another, under Lilly's moieties so the
/// outer three cross unpaired; none asked is empty sections, and a refusal
/// is named from the record's root (`03-design/western-antiscia.md`).
#[test]
fn a_chart_request_answers_the_antiscia() {
    let ctx = Ctx::with_ephemeris(
        0,
        TsEphemeris::Builtin,
        Some("western-tropical-default"),
        None,
        None,
    )
    .unwrap();
    let instants = [2_402_390.554_166_667, 2_399_390.304_166_667];
    let base = chart_request(&instants, (51.5045, -0.1366), 0);
    let asked_json = CString::new("{}").unwrap();
    let bytes = chart_blob(
        &ctx,
        &TsChartRequest {
            antiscia_json: asked_json.as_ptr(),
            sections: teistro_ffi::chart::TS_CHART_OUTER,
            ..base
        },
    )
    .unwrap_or_else(|status| panic!("{status:?}: {:?}", ctx.last_error()));
    let schema = schemas::charts();
    let reader = Reader::parse(&bytes, &schema).unwrap();

    let sdk = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .profile("western-tropical-default")
        .build()
        .unwrap();
    let place = teistro::quantity::Place::try_from_degrees(51.5045, -0.1366, 0.0).unwrap();
    let request =
        teistro::ChartRequest::at(place, teistro::UtcOffset::try_from_seconds(0).unwrap())
            .with_outer_planets();
    let charts = sdk
        .chart()
        .readings(
            &instants
                .iter()
                .map(|&jd| teistro::quantity::JulianDay::<teistro::quantity::Utc>::literal(jd))
                .collect::<Vec<_>>(),
            &request,
        )
        .unwrap()
        .value;
    let expected: Vec<teistro::Antiscia> = charts
        .iter()
        .map(|chart| {
            sdk.chart()
                .antiscia(chart, &teistro::AntisciaRequest::default())
                .unwrap()
        })
        .collect();
    let rows: Vec<&teistro::AntiscionRow> = expected.iter().flat_map(|one| &one.pairs).collect();
    assert!(!rows.is_empty(), "a pair crosses");
    let ints = |section: &str, name: &str| -> Vec<i64> {
        reader
            .column(section, name)
            .unwrap()
            .into_iter()
            .map(ScalarValue::as_i64)
            .collect()
    };
    let bits = |section: &str, name: &str| -> Vec<u64> {
        reader
            .column(section, name)
            .unwrap()
            .into_iter()
            .map(|cell| cell.as_f64().to_bits())
            .collect()
    };
    let count = |n: usize| i64::try_from(n).unwrap();
    assert_eq!(
        ints("antiscia", "point_count"),
        expected
            .iter()
            .map(|one| count(one.points.len()))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        ints("antiscia", "pair_count"),
        expected
            .iter()
            .map(|one| count(one.pairs.len()))
            .collect::<Vec<_>>()
    );
    let points: Vec<(&teistro::Antiscion, bool)> = expected
        .iter()
        .flat_map(|one| {
            one.points
                .iter()
                .map(|point| (point, !one.unpaired.contains(&point.graha)))
        })
        .collect();
    assert!(
        points.iter().any(|&(_, paired)| !paired),
        "the outer three cross unpaired"
    );
    assert_eq!(
        ints("antiscion_points", "graha"),
        points
            .iter()
            .map(|(point, _)| i64::from(point.graha.id()))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        ints("antiscion_points", "paired"),
        points
            .iter()
            .map(|&(_, paired)| i64::from(paired))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        bits("antiscion_points", "antiscion_deg"),
        points
            .iter()
            .map(|(point, _)| point.antiscion_deg.to_bits())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        bits("antiscion_points", "contrantiscion_deg"),
        points
            .iter()
            .map(|(point, _)| point.contrantiscion_deg.to_bits())
            .collect::<Vec<_>>()
    );
    let int_of = |read: &dyn Fn(&teistro::AntiscionRow) -> i64| -> Vec<i64> {
        rows.iter().map(|row| read(row)).collect()
    };
    assert_eq!(
        ints("antiscion_rows", "first"),
        int_of(&|row| i64::from(row.first.id()))
    );
    assert_eq!(
        ints("antiscion_rows", "second"),
        int_of(&|row| i64::from(row.second.id()))
    );
    assert_eq!(
        ints("antiscion_rows", "contrary"),
        int_of(&|row| i64::from(row.contrary))
    );
    assert_eq!(
        bits("antiscion_rows", "apart_deg"),
        rows.iter()
            .map(|row| row.apart_deg.to_bits())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        bits("antiscion_rows", "orb_deg"),
        rows.iter()
            .map(|row| row.orb_deg.to_bits())
            .collect::<Vec<_>>()
    );

    // None asked is empty sections.
    let bytes = chart_blob(&ctx, &base).unwrap();
    let reader = Reader::parse(&bytes, &schema).unwrap();
    for (section, column) in [
        ("antiscia", "point_count"),
        ("antiscion_points", "graha"),
        ("antiscion_rows", "first"),
    ] {
        assert_eq!(
            reader.column(section, column).unwrap().len(),
            0,
            "{section}"
        );
    }

    // A refusal is named by the field the caller wrote, under the record.
    for (text, field) in [
        (
            r#"{"orbs": {"model": "BY_ASPECT", "orbs": [{"aspect": "TRINE", "orbDeg": 3}]}}"#,
            "antiscia.orbs.orbs",
        ),
        (r#"{"orb": 1}"#, "antiscia.orb"),
    ] {
        let refused = CString::new(text).unwrap();
        let status = chart_blob(
            &ctx,
            &TsChartRequest {
                antiscia_json: refused.as_ptr(),
                ..base
            },
        )
        .unwrap_err();
        assert_eq!(status, Status::InvalidArg, "{text}");
        assert_eq!(ctx.last_error().2.as_deref(), Some(field), "{text}");
    }
}

/// Every chart's equal distances cross whole: each cell of `midpoints`
/// and `midpoint_rows` is the facade's own, bit for bit, on George V's
/// birth and another at 1.5° from the axis; none asked is empty sections,
/// and a refusal is named from the record's root
/// (`03-design/western-midpoints.md`).
#[test]
fn a_chart_request_answers_the_midpoints() {
    /// A row's cell, by its column's name.
    type Cell<T> = (&'static str, fn(&teistro::MidpointRow) -> T);

    let ctx = Ctx::with_ephemeris(
        0,
        TsEphemeris::Builtin,
        Some("western-tropical-default"),
        None,
        None,
    )
    .unwrap();
    let instants = [2_402_390.554_166_667, 2_399_390.304_166_667];
    let base = chart_request(&instants, (51.5045, -0.1366), 0);
    let asked_json = CString::new(r#"{"orbDeg": 1.5}"#).unwrap();
    let bytes = chart_blob(
        &ctx,
        &TsChartRequest {
            midpoints_json: asked_json.as_ptr(),
            sections: teistro_ffi::chart::TS_CHART_OUTER,
            ..base
        },
    )
    .unwrap_or_else(|status| panic!("{status:?}: {:?}", ctx.last_error()));
    let schema = schemas::charts();
    let reader = Reader::parse(&bytes, &schema).unwrap();

    let sdk = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .profile("western-tropical-default")
        .build()
        .unwrap();
    let place = teistro::quantity::Place::try_from_degrees(51.5045, -0.1366, 0.0).unwrap();
    let request =
        teistro::ChartRequest::at(place, teistro::UtcOffset::try_from_seconds(0).unwrap())
            .with_outer_planets();
    let charts = sdk
        .chart()
        .readings(
            &instants
                .iter()
                .map(|&jd| teistro::quantity::JulianDay::<teistro::quantity::Utc>::literal(jd))
                .collect::<Vec<_>>(),
            &request,
        )
        .unwrap()
        .value;
    let asked = teistro::MidpointRequest::default().with_orb_deg(1.5);
    let expected: Vec<Vec<teistro::MidpointRow>> = charts
        .iter()
        .map(|chart| sdk.chart().midpoints(chart, &asked).unwrap())
        .collect();
    let rows: Vec<&teistro::MidpointRow> = expected.iter().flatten().collect();
    assert!(rows.iter().any(|row| row.far), "a far point crosses");
    assert!(rows.iter().any(|row| !row.far), "a near point crosses");
    let ints = |section: &str, name: &str| -> Vec<i64> {
        reader
            .column(section, name)
            .unwrap()
            .into_iter()
            .map(ScalarValue::as_i64)
            .collect()
    };
    assert_eq!(
        ints("midpoints", "count"),
        expected
            .iter()
            .map(|one| i64::try_from(one.len()).unwrap())
            .collect::<Vec<_>>()
    );
    let named: [Cell<i64>; 4] = [
        ("first", |row| i64::from(row.first.id())),
        ("second", |row| i64::from(row.second.id())),
        ("middle", |row| i64::from(row.middle.id())),
        ("far", |row| i64::from(row.far)),
    ];
    for (name, read) in named {
        assert_eq!(
            ints("midpoint_rows", name),
            rows.iter().map(|row| read(row)).collect::<Vec<_>>(),
            "{name}"
        );
    }
    let measures: [Cell<f64>; 3] = [
        ("distance_deg", |row| row.distance_deg),
        ("from_axis_deg", |row| row.from_axis_deg),
        ("orb_deg", |row| row.orb_deg),
    ];
    for (name, read) in measures {
        let cells: Vec<u64> = reader
            .column("midpoint_rows", name)
            .unwrap()
            .into_iter()
            .map(|cell| cell.as_f64().to_bits())
            .collect();
        assert_eq!(
            cells,
            rows.iter()
                .map(|row| read(row).to_bits())
                .collect::<Vec<_>>(),
            "{name}"
        );
    }

    // None asked is empty sections.
    let bytes = chart_blob(&ctx, &base).unwrap();
    let reader = Reader::parse(&bytes, &schema).unwrap();
    for (section, column) in [("midpoints", "count"), ("midpoint_rows", "middle")] {
        assert_eq!(
            reader.column(section, column).unwrap().len(),
            0,
            "{section}"
        );
    }

    // A refusal is named by the field the caller wrote, under the record.
    for (text, field) in [
        (r#"{"orbDeg": 11}"#, "midpoints.orbDeg"),
        (r#"{"orb": 1}"#, "midpoints.orb"),
    ] {
        let refused = CString::new(text).unwrap();
        let status = chart_blob(
            &ctx,
            &TsChartRequest {
                midpoints_json: refused.as_ptr(),
                ..base
            },
        )
        .unwrap_err();
        assert_eq!(status, Status::InvalidArg, "{text}");
        assert_eq!(ctx.last_error().2.as_deref(), Some(field), "{text}");
    }
}

#[test]
fn a_chart_request_answers_a_synastrys_composites_and_davison_births() {
    let ctx = Ctx::with_ephemeris(
        0,
        TsEphemeris::Builtin,
        Some("western-tropical-default"),
        None,
        None,
    )
    .unwrap();
    let instants = [2_402_390.554_166_667, 2_399_390.304_166_667];
    // An hour east, so the Davison clock is the mean of two that differ.
    let base = chart_request(&instants, (51.5045, -0.1366), 3600);
    let text = r#"{"partner": {"instant": 2403113.499305556, "place": {"latitude": 51.5058, "longitude": -0.1878, "altitude": 20}, "utcOffsetSeconds": -7200}, "composite": true, "davison": true}"#;
    let asked_json = CString::new(text).unwrap();
    let bytes = chart_blob(
        &ctx,
        &TsChartRequest {
            synastry_json: asked_json.as_ptr(),
            sections: teistro_ffi::chart::TS_CHART_OUTER,
            ..base
        },
    )
    .unwrap_or_else(|status| panic!("{status:?}: {:?}", ctx.last_error()));
    let schema = schemas::charts();
    let reader = Reader::parse(&bytes, &schema).unwrap();

    let sdk = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .profile("western-tropical-default")
        .build()
        .unwrap();
    let place = teistro::quantity::Place::try_from_degrees(51.5045, -0.1366, 0.0).unwrap();
    let clock = teistro::UtcOffset::try_from_seconds(3600).unwrap();
    let charts = sdk
        .chart()
        .readings(
            &instants
                .iter()
                .map(|&jd| teistro::quantity::JulianDay::<teistro::quantity::Utc>::literal(jd))
                .collect::<Vec<_>>(),
            &teistro::ChartRequest::at(place, clock).with_outer_planets(),
        )
        .unwrap()
        .value;
    let asked = teistro::PartnerSynastry::from_json(text).unwrap();
    let composites: Vec<teistro::Composite> = sdk
        .chart()
        .synastry_with(&charts, &asked)
        .unwrap()
        .into_iter()
        .map(|one| one.composite.unwrap())
        .collect();
    let davisons = asked.davisons(&charts, &clock).unwrap().unwrap();
    let bits = |section: &str, name: &str| -> Vec<u64> {
        reader
            .column(section, name)
            .unwrap()
            .into_iter()
            .map(|cell| cell.as_f64().to_bits())
            .collect()
    };
    let ints = |section: &str, name: &str| -> Vec<i64> {
        reader
            .column(section, name)
            .unwrap()
            .into_iter()
            .map(ScalarValue::as_i64)
            .collect()
    };
    let of = |read: fn(&teistro::Composite) -> f64| -> Vec<u64> {
        composites.iter().map(|one| read(one).to_bits()).collect()
    };
    assert_eq!(
        bits("synastry_composites", "lagna_deg"),
        of(|one| one.lagna_deg)
    );
    assert_eq!(
        bits("synastry_composites", "midheaven_deg"),
        of(|one| one.midheaven_deg)
    );
    assert_eq!(
        ints("synastry_composites", "lagna_turned"),
        composites
            .iter()
            .map(|one| i64::from(one.lagna_turned))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        ints("synastry_composites", "count"),
        composites
            .iter()
            .map(|one| i64::try_from(one.planets.len()).unwrap())
            .collect::<Vec<_>>()
    );
    let planets: Vec<&teistro::western::Placed> =
        composites.iter().flat_map(|one| &one.planets).collect();
    assert_eq!(
        planets.len(),
        20,
        "ten planets a chart, the outer three too"
    );
    assert_eq!(
        ints("synastry_composite_rows", "graha"),
        planets
            .iter()
            .map(|at| i64::from(at.graha.id()))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        bits("synastry_composite_rows", "longitude_deg"),
        planets
            .iter()
            .map(|at| at.longitude_deg.to_bits())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        bits("synastry_composite_rows", "speed_deg_per_day"),
        planets
            .iter()
            .map(|at| at.speed_deg_per_day.to_bits())
            .collect::<Vec<_>>()
    );

    // The Davison births, on the mean of the batch's clock and the
    // partner's: an hour east and two hours west meet half an hour west.
    let birth = |read: fn(&teistro::Partner) -> f64| -> Vec<u64> {
        davisons.iter().map(|one| read(one).to_bits()).collect()
    };
    assert_eq!(
        bits("synastry_davisons", "instant"),
        birth(|one| one.instant.get())
    );
    assert_eq!(
        bits("synastry_davisons", "latitude_deg"),
        birth(|one| one.place.latitude.get())
    );
    assert_eq!(
        bits("synastry_davisons", "longitude_deg"),
        birth(|one| one.place.longitude.get())
    );
    assert_eq!(
        bits("synastry_davisons", "altitude_m"),
        birth(|one| one.place.altitude.get())
    );
    assert_eq!(
        ints("synastry_davisons", "utc_offset_seconds"),
        [-1800, -1800]
    );

    // Neither asked is empty sections, not rows of nothing.
    let plain = CString::new(r#"{"partner": {"instant": 2403113.5, "place": {"latitude": 51.5, "longitude": 0, "altitude": 0}}}"#).unwrap();
    for asked in [plain.as_ptr(), std::ptr::null()] {
        let bytes = chart_blob(
            &ctx,
            &TsChartRequest {
                synastry_json: asked,
                ..base
            },
        )
        .unwrap();
        let reader = Reader::parse(&bytes, &schema).unwrap();
        for (section, column) in [
            ("synastry_composites", "count"),
            ("synastry_composite_rows", "graha"),
            ("synastry_davisons", "instant"),
        ] {
            assert_eq!(
                reader.column(section, column).unwrap().len(),
                0,
                "{section}"
            );
        }
    }

    // A flag that is not one is named by its field, under the record.
    for (extra, field) in [
        (r#""composite": "yes""#, "synastry.composite"),
        (r#""davison": 1"#, "synastry.davison"),
    ] {
        let text = format!(
            r#"{{"partner": {{"instant": 2403113.5, "place": {{"latitude": 51.5, "longitude": 0, "altitude": 0}}}}, {extra}}}"#
        );
        let asked = CString::new(text.clone()).unwrap();
        let status = chart_blob(
            &ctx,
            &TsChartRequest {
                synastry_json: asked.as_ptr(),
                ..base
            },
        )
        .unwrap_err();
        assert_eq!(status, Status::InvalidArg, "{text}");
        assert_eq!(ctx.last_error().2.as_deref(), Some(field), "{text}");
    }
}

#[test]
fn a_chart_request_answers_a_synastrys_equal_distances() {
    /// An equal distance's cell, by its column's name.
    type Cell<T> = (&'static str, fn(&teistro::SynastryMidpointRow) -> T);

    let ctx = Ctx::with_ephemeris(
        0,
        TsEphemeris::Builtin,
        Some("western-tropical-default"),
        None,
        None,
    )
    .unwrap();
    let instants = [2_402_390.554_166_667, 2_399_390.304_166_667];
    let base = chart_request(&instants, (51.5045, -0.1366), 0);
    let text = r#"{"partner": {"instant": 2403113.499305556, "place": {"latitude": 51.5058, "longitude": -0.1878, "altitude": 0}}, "midpoints": {"orbDeg": 1}}"#;
    let asked_json = CString::new(text).unwrap();
    let bytes = chart_blob(
        &ctx,
        &TsChartRequest {
            synastry_json: asked_json.as_ptr(),
            sections: teistro_ffi::chart::TS_CHART_OUTER,
            ..base
        },
    )
    .unwrap_or_else(|status| panic!("{status:?}: {:?}", ctx.last_error()));
    let schema = schemas::charts();
    let reader = Reader::parse(&bytes, &schema).unwrap();

    let sdk = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .profile("western-tropical-default")
        .build()
        .unwrap();
    let place = teistro::quantity::Place::try_from_degrees(51.5045, -0.1366, 0.0).unwrap();
    let charts = sdk
        .chart()
        .readings(
            &instants
                .iter()
                .map(|&jd| teistro::quantity::JulianDay::<teistro::quantity::Utc>::literal(jd))
                .collect::<Vec<_>>(),
            &teistro::ChartRequest::at(place, teistro::UtcOffset::UTC).with_outer_planets(),
        )
        .unwrap()
        .value;
    let expected = sdk
        .chart()
        .synastry_with(&charts, &teistro::PartnerSynastry::from_json(text).unwrap())
        .unwrap();
    let rows: Vec<&teistro::SynastryMidpointRow> = expected
        .iter()
        .flat_map(|one| one.midpoints.as_deref().unwrap_or_default())
        .collect();
    assert!(
        rows.iter().any(|row| row.partners_pair) && rows.iter().any(|row| !row.partners_pair),
        "both sides cross"
    );
    let ints = |section: &str, name: &str| -> Vec<i64> {
        reader
            .column(section, name)
            .unwrap()
            .into_iter()
            .map(ScalarValue::as_i64)
            .collect()
    };
    assert_eq!(
        ints("synastry_midpoints", "count"),
        expected
            .iter()
            .map(|one| i64::try_from(one.midpoints.as_ref().unwrap().len()).unwrap())
            .collect::<Vec<_>>()
    );
    let named: [Cell<i64>; 5] = [
        ("first", |row| i64::from(row.first.id())),
        ("second", |row| i64::from(row.second.id())),
        ("middle", |row| i64::from(row.middle.id())),
        ("partners_pair", |row| i64::from(row.partners_pair)),
        ("far", |row| i64::from(row.far)),
    ];
    for (name, read) in named {
        assert_eq!(
            ints("synastry_midpoint_rows", name),
            rows.iter().map(|row| read(row)).collect::<Vec<_>>(),
            "{name}"
        );
    }
    let measures: [Cell<f64>; 3] = [
        ("distance_deg", |row| row.distance_deg),
        ("from_axis_deg", |row| row.from_axis_deg),
        ("orb_deg", |row| row.orb_deg),
    ];
    for (name, read) in measures {
        let cells: Vec<u64> = reader
            .column("synastry_midpoint_rows", name)
            .unwrap()
            .into_iter()
            .map(|cell| cell.as_f64().to_bits())
            .collect();
        assert_eq!(
            cells,
            rows.iter()
                .map(|row| read(row).to_bits())
                .collect::<Vec<_>>(),
            "{name}"
        );
    }

    // None asked is empty sections; a refusal is named by its field.
    let bytes = chart_blob(&ctx, &base).unwrap();
    let reader = Reader::parse(&bytes, &schema).unwrap();
    for (section, column) in [
        ("synastry_midpoints", "count"),
        ("synastry_midpoint_rows", "first"),
    ] {
        assert_eq!(
            reader.column(section, column).unwrap().len(),
            0,
            "{section}"
        );
    }
    let wide = CString::new(text.replace(r#""orbDeg": 1"#, r#""orbDeg": 11"#)).unwrap();
    let status = chart_blob(
        &ctx,
        &TsChartRequest {
            synastry_json: wide.as_ptr(),
            ..base
        },
    )
    .unwrap_err();
    assert_eq!(status, Status::InvalidArg);
    assert_eq!(
        ctx.last_error().2.as_deref(),
        Some("synastry.midpoints.orbDeg")
    );
}

#[test]
fn a_chart_request_answers_the_western_houses_and_what_reads_the_cusps() {
    let ctx = Ctx::with_ephemeris(
        0,
        TsEphemeris::Builtin,
        Some("western-tropical-default"),
        None,
        None,
    )
    .unwrap();
    let instants = [2_402_390.554_166_667, 2_399_390.304_166_667];
    let base = chart_request(&instants, (51.5045, -0.1366), 0);
    let houses_json = CString::new("{}").unwrap();
    let antiscia_text = r#"{"cusps": {"system": "PLACIDUS"}}"#;
    let antiscia_json = CString::new(antiscia_text).unwrap();
    let synastry_text = r#"{"partner": {"instant": 2403113.499305556, "place": {"latitude": 51.5058, "longitude": -0.1878, "altitude": 0}}, "composite": true}"#;
    let synastry_json = CString::new(synastry_text).unwrap();
    let bytes = chart_blob(
        &ctx,
        &TsChartRequest {
            western_houses_json: houses_json.as_ptr(),
            antiscia_json: antiscia_json.as_ptr(),
            synastry_json: synastry_json.as_ptr(),
            sections: teistro_ffi::chart::TS_CHART_OUTER,
            ..base
        },
    )
    .unwrap_or_else(|status| panic!("{status:?}: {:?}", ctx.last_error()));
    let schema = schemas::charts();
    let reader = Reader::parse(&bytes, &schema).unwrap();

    let sdk = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .profile("western-tropical-default")
        .build()
        .unwrap();
    let place = teistro::quantity::Place::try_from_degrees(51.5045, -0.1366, 0.0).unwrap();
    let charts = sdk
        .chart()
        .readings(
            &instants
                .iter()
                .map(|&jd| teistro::quantity::JulianDay::<teistro::quantity::Utc>::literal(jd))
                .collect::<Vec<_>>(),
            &teistro::ChartRequest::at(place, teistro::UtcOffset::UTC).with_outer_planets(),
        )
        .unwrap()
        .value;
    let houses: Vec<teistro::WesternHouses> = charts
        .iter()
        .map(|chart| {
            sdk.chart()
                .western_houses(chart, &teistro::HouseRequest::default())
                .unwrap()
        })
        .collect();
    let antiscia: Vec<teistro::Antiscia> = charts
        .iter()
        .map(|chart| {
            sdk.chart()
                .antiscia(
                    chart,
                    &teistro::AntisciaRequest::from_json(antiscia_text).unwrap(),
                )
                .unwrap()
        })
        .collect();
    let synastry = sdk
        .chart()
        .synastry_with(
            &charts,
            &teistro::PartnerSynastry::from_json(synastry_text).unwrap(),
        )
        .unwrap();
    let ints = |section: &str, name: &str| -> Vec<i64> {
        reader
            .column(section, name)
            .unwrap()
            .into_iter()
            .map(ScalarValue::as_i64)
            .collect()
    };
    let bits = |section: &str, name: &str| -> Vec<u64> {
        reader
            .column(section, name)
            .unwrap()
            .into_iter()
            .map(|cell| cell.as_f64().to_bits())
            .collect()
    };
    let id = |value: u16| i64::from(value);

    // The houses: a row a chart, twelve cusps a chart, the planets ragged.
    assert_eq!(
        ints("western_houses", "system"),
        houses
            .iter()
            .map(|one| id(one.system.id()))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        bits("western_houses", "reach_deg"),
        houses
            .iter()
            .map(|one| one.frame.reach_deg.to_bits())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        bits("western_house_cusps", "cusp_deg"),
        houses
            .iter()
            .flat_map(|one| one.frame.cusps_deg)
            .map(f64::to_bits)
            .collect::<Vec<_>>()
    );
    let planets: Vec<&teistro::HousePlacement> =
        houses.iter().flat_map(|one| &one.planets).collect();
    assert_eq!(
        ints("western_houses", "planet_count"),
        houses
            .iter()
            .map(|one| i64::try_from(one.planets.len()).unwrap())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        ints("western_house_planets", "house"),
        planets
            .iter()
            .map(|one| i64::from(one.house.get()))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        ints("western_house_planets", "with_ascendant"),
        planets
            .iter()
            .map(|one| i64::from(one.with_ascendant))
            .collect::<Vec<_>>()
    );

    // The composite's cusps, twelve a chart here.
    let composites: Vec<&teistro::Composite> = synastry
        .iter()
        .map(|one| one.composite.as_ref().unwrap())
        .collect();
    assert_eq!(ints("synastry_composites", "cusp_count"), [12, 12]);
    assert_eq!(
        bits("synastry_composite_cusps", "cusp_deg"),
        composites
            .iter()
            .flat_map(|one| one.cusps_deg.unwrap())
            .map(f64::to_bits)
            .collect::<Vec<_>>()
    );

    // The antiscia upon the cusps, in the division asked.
    assert_eq!(
        ints("antiscia", "cusp_system"),
        [id(teistro::catalogue::HouseSystem::Placidus.id()); 2]
    );
    let on_cusps: Vec<&teistro::CuspAntiscion> =
        antiscia.iter().flat_map(|one| &one.on_cusps).collect();
    assert_eq!(
        ints("antiscia", "cusp_count"),
        antiscia
            .iter()
            .map(|one| i64::try_from(one.on_cusps.len()).unwrap())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        ints("antiscion_cusp_rows", "house"),
        on_cusps
            .iter()
            .map(|one| i64::from(one.house.get()))
            .collect::<Vec<_>>()
    );

    // None asked is empty sections and no cusp division; a refusal is
    // named by its field.
    let plain = CString::new("{}").unwrap();
    let bytes = chart_blob(
        &ctx,
        &TsChartRequest {
            antiscia_json: plain.as_ptr(),
            ..base
        },
    )
    .unwrap();
    let reader = Reader::parse(&bytes, &schema).unwrap();
    for (section, column) in [
        ("western_houses", "system"),
        ("western_house_cusps", "cusp_deg"),
        ("western_house_planets", "graha"),
        ("antiscion_cusp_rows", "graha"),
    ] {
        assert_eq!(
            reader.column(section, column).unwrap().len(),
            0,
            "{section}"
        );
    }
    let unasked: Vec<i64> = reader
        .column("antiscia", "cusp_system")
        .unwrap()
        .into_iter()
        .map(ScalarValue::as_i64)
        .collect();
    assert_eq!(unasked, [i64::from(u16::MAX); 2]);
    let typo = CString::new(r#"{"system": "NOWHERE"}"#).unwrap();
    let status = chart_blob(
        &ctx,
        &TsChartRequest {
            western_houses_json: typo.as_ptr(),
            ..base
        },
    )
    .unwrap_err();
    assert_eq!(status, Status::InvalidArg);
    assert_eq!(ctx.last_error().2.as_deref(), Some("westernHouses.system"));
}

/// A chart's harmonic crosses whole: every cell of the three sections
/// equals the façade's bit for bit over a batch, the points' two cells
/// naming a planet or an angle, and a refusal is named by its field
/// (`03-design/western-harmonics.md`).
#[test]
fn a_chart_request_answers_its_harmonic() {
    let ctx = Ctx::with_ephemeris(
        0,
        TsEphemeris::Builtin,
        Some("western-tropical-default"),
        None,
        None,
    )
    .unwrap();
    let instants = [2_405_857.564_892, 2_402_390.554_166_667];
    let base = chart_request(&instants, (51.8414, -1.3611), 0);
    let text = r#"{"number": 9, "orbDeg": 6}"#;
    let harmonic_json = CString::new(text).unwrap();
    let bytes = chart_blob(
        &ctx,
        &TsChartRequest {
            harmonic_json: harmonic_json.as_ptr(),
            sections: teistro_ffi::chart::TS_CHART_OUTER,
            ..base
        },
    )
    .unwrap_or_else(|status| panic!("{status:?}: {:?}", ctx.last_error()));
    let schema = schemas::charts();
    let reader = Reader::parse(&bytes, &schema).unwrap();

    let sdk = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .profile("western-tropical-default")
        .build()
        .unwrap();
    let place = teistro::quantity::Place::try_from_degrees(51.8414, -1.3611, 0.0).unwrap();
    let asked = teistro::HarmonicRequest::from_json(text).unwrap();
    let harmonics: Vec<teistro::HarmonicChart> = sdk
        .chart()
        .readings(
            &instants
                .iter()
                .map(|&jd| teistro::quantity::JulianDay::<teistro::quantity::Utc>::literal(jd))
                .collect::<Vec<_>>(),
            &teistro::ChartRequest::at(place, teistro::UtcOffset::UTC).with_outer_planets(),
        )
        .unwrap()
        .value
        .iter()
        .map(|chart| sdk.chart().harmonic(chart, &asked).unwrap())
        .collect();
    let ints = |section: &str, name: &str| -> Vec<i64> {
        reader
            .column(section, name)
            .unwrap()
            .into_iter()
            .map(ScalarValue::as_i64)
            .collect()
    };
    let bits = |section: &str, name: &str| -> Vec<u64> {
        reader
            .column(section, name)
            .unwrap()
            .into_iter()
            .map(|cell| cell.as_f64().to_bits())
            .collect()
    };
    let cells = |point: teistro::HarmonicPoint| -> (i64, i64) {
        match point {
            teistro::HarmonicPoint::Graha { graha } => (0, i64::from(graha.id())),
            teistro::HarmonicPoint::Ascendant => (1, 0),
            teistro::HarmonicPoint::Midheaven => (2, 0),
        }
    };
    let count = |len: usize| i64::try_from(len).unwrap();

    assert_eq!(ints("harmonics", "number"), [9, 9]);
    assert_eq!(
        ints("harmonics", "point_count"),
        harmonics
            .iter()
            .map(|one| count(one.points.len()))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        ints("harmonics", "row_count"),
        harmonics
            .iter()
            .map(|one| count(one.rows.len()))
            .collect::<Vec<_>>()
    );
    let points: Vec<&teistro::HarmonicPlaced> =
        harmonics.iter().flat_map(|one| &one.points).collect();
    let (angle, graha): (Vec<i64>, Vec<i64>) = points.iter().map(|one| cells(one.point)).unzip();
    assert_eq!(ints("harmonic_points", "angle"), angle);
    assert_eq!(ints("harmonic_points", "graha"), graha);
    assert_eq!(
        bits("harmonic_points", "longitude_deg"),
        points
            .iter()
            .map(|one| one.longitude_deg.to_bits())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        ints("harmonic_points", "house"),
        points
            .iter()
            .map(|one| i64::from(one.house.get()))
            .collect::<Vec<_>>()
    );
    let rows: Vec<&teistro::HarmonicRow> = harmonics.iter().flat_map(|one| &one.rows).collect();
    assert!(!rows.is_empty(), "a 6° orb in the 9th meets somewhere");
    let (first_angle, first_graha): (Vec<i64>, Vec<i64>) =
        rows.iter().map(|one| cells(one.first)).unzip();
    let (second_angle, second_graha): (Vec<i64>, Vec<i64>) =
        rows.iter().map(|one| cells(one.second)).unzip();
    assert_eq!(ints("harmonic_rows", "first_angle"), first_angle);
    assert_eq!(ints("harmonic_rows", "first_graha"), first_graha);
    assert_eq!(ints("harmonic_rows", "second_angle"), second_angle);
    assert_eq!(ints("harmonic_rows", "second_graha"), second_graha);
    assert_eq!(
        bits("harmonic_rows", "apart_deg"),
        rows.iter()
            .map(|one| one.apart_deg.to_bits())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        ints("harmonic_rows", "multiple"),
        rows.iter()
            .map(|one| i64::from(one.multiple))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        bits("harmonic_rows", "orb_deg"),
        [6.0_f64.to_bits()].repeat(rows.len())
    );

    // None asked is empty sections; a refusal is named by its field.
    let bytes = chart_blob(&ctx, &base).unwrap();
    let reader = Reader::parse(&bytes, &schema).unwrap();
    for (section, column) in [
        ("harmonics", "number"),
        ("harmonic_points", "angle"),
        ("harmonic_rows", "apart_deg"),
    ] {
        assert_eq!(
            reader.column(section, column).unwrap().len(),
            0,
            "{section}"
        );
    }
    let wide = CString::new(r#"{"number": 361}"#).unwrap();
    let status = chart_blob(
        &ctx,
        &TsChartRequest {
            harmonic_json: wide.as_ptr(),
            ..base
        },
    )
    .unwrap_err();
    assert_eq!(status, Status::InvalidArg);
    assert_eq!(ctx.last_error().2.as_deref(), Some("harmonic.number"));
}

/// The avakahada crosses whole: every cell and syllable equals the
/// façade's over a batch, nothing asked is empty sections, and a tropical
/// chart refuses it by name (`03-design/matching.md`, C301).
#[test]
fn a_chart_request_answers_its_avakahada() {
    use teistro_ffi::chart::TS_CHART_AVAKAHADA;
    use teistro_ffi::naam::TsNameVarga;

    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    let instants = [2_451_545.0, 2_451_552.5, 2_451_561.25];
    let base = chart_request(&instants, (27.7172, 85.324), 20_700);
    let asked = TsChartRequest {
        sections: TS_CHART_AVAKAHADA,
        ..base
    };
    let bytes = chart_blob(&ctx, &asked)
        .unwrap_or_else(|status| panic!("{status:?}: {:?}", ctx.last_error()));
    let schema = schemas::charts();
    let reader = Reader::parse(&bytes, &schema).unwrap();

    let sdk = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap();
    let place = teistro::quantity::Place::try_from_degrees(27.7172, 85.324, 0.0).unwrap();
    let readings: Vec<teistro::Avakahada> = sdk
        .chart()
        .readings(
            &instants
                .iter()
                .map(|&jd| teistro::quantity::JulianDay::<teistro::quantity::Utc>::literal(jd))
                .collect::<Vec<_>>(),
            &teistro::ChartRequest::at(
                place,
                teistro::UtcOffset::try_from_seconds(20_700).unwrap(),
            )
            .with_avakahada(),
        )
        .unwrap()
        .value
        .into_iter()
        .map(|document| document.avakahada.unwrap())
        .collect();
    let ints = |name: &str| -> Vec<i64> {
        reader
            .column("avakahada", name)
            .unwrap()
            .into_iter()
            .map(ScalarValue::as_i64)
            .collect()
    };
    for (column, cell) in [
        (
            "nakshatra",
            &(|read: &teistro::Avakahada| i64::from(read.nakshatra.id()))
                as &dyn Fn(&teistro::Avakahada) -> i64,
        ),
        ("pada", &|read: &teistro::Avakahada| i64::from(read.pada)),
        ("rashi", &|read: &teistro::Avakahada| {
            i64::from(read.rashi.id())
        }),
        ("nakshatra_lord", &|read: &teistro::Avakahada| {
            i64::from(read.nakshatra_lord.id())
        }),
        ("rashi_lord", &|read: &teistro::Avakahada| {
            i64::from(read.rashi_lord.id())
        }),
        ("varna", &|read: &teistro::Avakahada| {
            i64::from(read.varna.id())
        }),
        ("yoni", &|read: &teistro::Avakahada| {
            i64::from(read.yoni.id())
        }),
        ("gana", &|read: &teistro::Avakahada| {
            i64::from(read.gana.id())
        }),
        ("nadi", &|read: &teistro::Avakahada| {
            i64::from(read.nadi.id())
        }),
        ("cell", &|read: &teistro::Avakahada| {
            i64::from(read.syllable.cell)
        }),
        ("varga", &|read: &teistro::Avakahada| {
            TsNameVarga::from(read.syllable.varga) as i64
        }),
    ] {
        assert_eq!(
            ints(column),
            readings.iter().map(cell).collect::<Vec<_>>(),
            "{column}"
        );
    }
    let syllables: Vec<[String; 2]> =
        serde_json::from_slice(reader.bytes("avakahada_syllables").unwrap()).unwrap();
    assert_eq!(
        syllables,
        readings
            .iter()
            .map(|read| [read.syllable.devanagari.clone(), read.syllable.iast.clone()])
            .collect::<Vec<_>>()
    );

    // None asked is empty sections; a tropical chart refuses it by name.
    let bytes = chart_blob(&ctx, &base).unwrap();
    let reader = Reader::parse(&bytes, &schema).unwrap();
    assert_eq!(reader.column("avakahada", "pada").unwrap().len(), 0);
    assert_eq!(reader.bytes("avakahada_syllables").unwrap(), b"");
    let western = Ctx::with_ephemeris(
        0,
        TsEphemeris::Builtin,
        Some("western-tropical-default"),
        None,
        None,
    )
    .unwrap();
    assert_eq!(
        chart_blob(&western, &asked).unwrap_err(),
        Status::InvalidArg
    );
    assert_eq!(western.last_error().2.as_deref(), Some("avakahada"));
}

/// The moment crosses whole: every cell equals the façade's over a batch
/// holding the lunar eclipse of 2025 March 14 seen from New York, an edge
/// unknown is NaN, and nothing asked is an empty section (C378).
#[test]
fn a_chart_request_answers_its_moment() {
    use teistro_ffi::chart::{TS_CHART_MOMENT, TsBirthEclipse};

    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    let instants = [2_460_748.790_8, 2_460_749.790_8, 2_451_545.0];
    let base = chart_request(&instants, (40.71, -74.0), 0);
    let asked = TsChartRequest {
        sections: TS_CHART_MOMENT,
        ..base
    };
    let bytes = chart_blob(&ctx, &asked)
        .unwrap_or_else(|status| panic!("{status:?}: {:?}", ctx.last_error()));
    let schema = schemas::charts();
    let reader = Reader::parse(&bytes, &schema).unwrap();

    let sdk = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap();
    let place = teistro::quantity::Place::try_from_degrees(40.71, -74.0, 0.0).unwrap();
    let moments: Vec<teistro::Moment> = sdk
        .chart()
        .readings(
            &instants
                .iter()
                .map(|&jd| teistro::quantity::JulianDay::<teistro::quantity::Utc>::literal(jd))
                .collect::<Vec<_>>(),
            &teistro::ChartRequest::at(place, teistro::UtcOffset::UTC).with_moment(),
        )
        .unwrap()
        .value
        .into_iter()
        .map(|document| document.moment.unwrap())
        .collect();
    let column = |name: &str| reader.column("moment", name).unwrap();
    let bits = |values: Vec<f64>| values.into_iter().map(f64::to_bits).collect::<Vec<_>>();
    let floats = |name: &str| bits(column(name).into_iter().map(ScalarValue::as_f64).collect());
    let ints =
        |name: &str| -> Vec<i64> { column(name).into_iter().map(ScalarValue::as_i64).collect() };
    let edge = |at: Option<teistro::quantity::JulianDay<teistro::quantity::Utc>>| {
        at.map_or(f64::NAN, teistro::quantity::JulianDay::get)
    };
    assert_eq!(
        ints("sign"),
        moments
            .iter()
            .map(|m| i64::from(m.rising.sign.id()))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        floats("rose"),
        bits(moments.iter().map(|m| edge(m.rising.rose)).collect())
    );
    assert_eq!(
        floats("sets"),
        bits(moments.iter().map(|m| edge(m.rising.sets)).collect())
    );
    assert_eq!(
        ints("eclipse"),
        moments
            .iter()
            .map(|m| i64::from(TsBirthEclipse::of(m.eclipse).0 as u8))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        floats("greatest"),
        bits(
            moments
                .iter()
                .map(|m| TsBirthEclipse::of(m.eclipse).1)
                .collect()
        )
    );
    // The first instant is in the eclipse and the second, a day on, is not.
    assert_eq!(
        &ints("eclipse")[..2],
        &[TsBirthEclipse::Lunar as i64, TsBirthEclipse::None as i64]
    );
    assert!(column("greatest")[1].as_f64().is_nan());

    // None asked is an empty section.
    let bytes = chart_blob(&ctx, &base).unwrap();
    let reader = Reader::parse(&bytes, &schema).unwrap();
    assert_eq!(reader.column("moment", "sign").unwrap().len(), 0);
}

/// A match crosses whole: every cell of the two sections equals the
/// façade's over a batch, each chart on the side the partner leaves it, and
/// a refusal is named by its field (`03-design/matching.md`).
#[test]
fn a_chart_request_answers_its_matching() {
    use teistro::{KootaReading, PoruthamReading};
    use teistro_ffi::chart::{
        TsBhakootDosha, TsDhinamRule, TsDoshaSystem, TsMaitriRelation, TsMatchRole, TsRajju,
        TsVashyaRelation, TsYoniRelation,
    };

    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    let instants = [2_451_545.0, 2_451_552.5, 2_451_561.25];
    let base = chart_request(&instants, (27.7172, 85.324), 20_700);
    let text = r#"{"partner": {"instant": 2447892.5, "place": {"latitude": 27.7172, "longitude": 85.324, "altitude": 1400}, "utcOffsetSeconds": 20700}, "partnerRole": "GROOM", "rules": {"bhakootLift": "GARGA"}, "kuja": {"houses": "WITH_SECOND"}}"#;
    let matching_json = CString::new(text).unwrap();
    let bytes = chart_blob(
        &ctx,
        &TsChartRequest {
            matching_json: matching_json.as_ptr(),
            ..base
        },
    )
    .unwrap_or_else(|status| panic!("{status:?}: {:?}", ctx.last_error()));
    let schema = schemas::charts();
    let reader = Reader::parse(&bytes, &schema).unwrap();

    let sdk = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap();
    let place = teistro::quantity::Place::try_from_degrees(27.7172, 85.324, 0.0).unwrap();
    let charts = sdk
        .chart()
        .readings(
            &instants
                .iter()
                .map(|&jd| teistro::quantity::JulianDay::<teistro::quantity::Utc>::literal(jd))
                .collect::<Vec<_>>(),
            &teistro::ChartRequest::at(
                place,
                teistro::UtcOffset::try_from_seconds(20_700).unwrap(),
            ),
        )
        .unwrap()
        .value;
    let matched = sdk
        .chart()
        .matching_with(&charts, &teistro::PartnerMatching::from_json(text).unwrap())
        .unwrap();
    let ints = |section: &str, name: &str| -> Vec<i64> {
        reader
            .column(section, name)
            .unwrap()
            .into_iter()
            .map(ScalarValue::as_i64)
            .collect()
    };
    let bits = |section: &str, name: &str| -> Vec<u64> {
        reader
            .column(section, name)
            .unwrap()
            .into_iter()
            .map(|cell| cell.as_f64().to_bits())
            .collect()
    };

    assert_eq!(
        bits("matchings", "total"),
        matched
            .iter()
            .map(|one| one.ashta_koota.total.to_bits())
            .collect::<Vec<_>>()
    );
    let rows: Vec<&teistro::KootaRow> = matched
        .iter()
        .flat_map(|one| &one.ashta_koota.kootas)
        .collect();
    assert_eq!(rows.len(), 8 * instants.len());
    assert_eq!(
        ints("matching_kootas", "koota"),
        rows.iter()
            .map(|row| i64::from(row.reading.koota().id()))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        bits("matching_kootas", "points"),
        rows.iter()
            .map(|row| row.points.to_bits())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        bits("matching_kootas", "max_points"),
        rows.iter()
            .map(|row| row.max_points.to_bits())
            .collect::<Vec<_>>()
    );

    // Every reading's cells, column by column, as the façade read them.
    let mut expected = std::collections::BTreeMap::<&str, Vec<i64>>::new();
    let mut put = |name: &'static str, value: i64| expected.entry(name).or_default().push(value);
    for row in &rows {
        match row.reading {
            KootaReading::Varna { bride, groom } => {
                put("bride_varna", i64::from(bride.id()));
                put("groom_varna", i64::from(groom.id()));
            }
            KootaReading::Vashya { relation } => {
                put("vashya", TsVashyaRelation::from(relation) as i64);
            }
            KootaReading::Tara {
                bride_to_groom,
                groom_to_bride,
            } => {
                put("tara_bride_to_groom", i64::from(bride_to_groom));
                put("tara_groom_to_bride", i64::from(groom_to_bride));
            }
            KootaReading::Yoni {
                bride,
                groom,
                relation,
            } => {
                put("bride_yoni", i64::from(bride.id()));
                put("groom_yoni", i64::from(groom.id()));
                put("yoni", TsYoniRelation::from(relation) as i64);
            }
            KootaReading::GrahaMaitri {
                bride,
                groom,
                relation,
                lifted,
            } => {
                put("bride_lord", i64::from(bride.id()));
                put("groom_lord", i64::from(groom.id()));
                put("maitri", TsMaitriRelation::from(relation) as i64);
                put("maitri_lifted", i64::from(lifted));
            }
            KootaReading::Gana {
                bride,
                groom,
                dosha,
                lifted,
            } => {
                put("bride_gana", i64::from(bride.id()));
                put("groom_gana", i64::from(groom.id()));
                put("gana_dosha", i64::from(dosha));
                put("gana_lifted", i64::from(lifted));
            }
            KootaReading::Bhakoot {
                apart,
                dosha,
                exceptions,
                lifted,
            } => {
                put("bhakoot_apart", i64::from(apart));
                put("bhakoot_dosha", TsBhakootDosha::from(dosha) as i64);
                put("bhakoot_one_lord", i64::from(exceptions.one_lord));
                put("bhakoot_lords_friends", i64::from(exceptions.lords_friends));
                put(
                    "bhakoot_navamsha_lords_friends",
                    i64::from(exceptions.navamsha_lords_friends),
                );
                put("bhakoot_tara_pure", i64::from(exceptions.tara_pure));
                put("bhakoot_vashya", i64::from(exceptions.vashya));
                put("bhakoot_lifted", i64::from(lifted));
            }
            KootaReading::Nadi {
                bride,
                groom,
                dosha,
                lifted,
            } => {
                put("bride_nadi", i64::from(bride.id()));
                put("groom_nadi", i64::from(groom.id()));
                put("nadi_dosha", i64::from(dosha));
                put("nadi_lifted", i64::from(lifted));
            }
        }
    }
    assert_eq!(expected.len(), 28, "every reading column but the total");
    for (name, cells) in &expected {
        assert_eq!(&ints("matchings", name), cells, "{name}");
    }

    // The ten considerations, the same way.
    let mut expected = std::collections::BTreeMap::<&str, Vec<i64>>::new();
    let mut put = |name: &'static str, value: i64| expected.entry(name).or_default().push(value);
    for ten in matched.iter().map(|one| &one.porutham) {
        put("agreeing", i64::from(ten.agreeing));
        put("chief_agreeing", i64::from(ten.chief_agreeing));
        put("one_lord", i64::from(ten.exception.one_lord));
        put("lords_friendly", i64::from(ten.exception.lords_friendly));
        put("opposite", i64::from(ten.exception.opposite));
        for row in &ten.considerations {
            match row.reading {
                PoruthamReading::Tara { count, rule } => {
                    put("count", i64::from(count));
                    put("dhinam_rule", TsDhinamRule::from(rule) as i64);
                }
                PoruthamReading::Gana {
                    bride,
                    groom,
                    diminished,
                } => {
                    put("bride_gana", i64::from(bride.id()));
                    put("groom_gana", i64::from(groom.id()));
                    put("gana_diminished", i64::from(diminished));
                }
                PoruthamReading::Mahendra { .. } | PoruthamReading::StreeDeergha { .. } => {}
                PoruthamReading::Yoni {
                    bride,
                    groom,
                    hostile,
                } => {
                    put("bride_yoni", i64::from(bride.id()));
                    put("groom_yoni", i64::from(groom.id()));
                    put("yoni_hostile", i64::from(hostile));
                }
                PoruthamReading::Bhakoot { apart } => put("apart", i64::from(apart)),
                PoruthamReading::GrahaMaitri {
                    bride,
                    groom,
                    bride_calls_friend,
                    groom_calls_friend,
                } => {
                    put("bride_lord", i64::from(bride.id()));
                    put("groom_lord", i64::from(groom.id()));
                    put("bride_calls_friend", i64::from(bride_calls_friend));
                    put("groom_calls_friend", i64::from(groom_calls_friend));
                }
                PoruthamReading::Vashya {
                    bride_to_groom,
                    groom_to_bride,
                } => {
                    put("bride_to_groom", i64::from(bride_to_groom));
                    put("groom_to_bride", i64::from(groom_to_bride));
                }
                PoruthamReading::Rajju { bride, groom } => {
                    put("bride_rajju", TsRajju::from(bride) as i64);
                    put("groom_rajju", TsRajju::from(groom) as i64);
                }
                PoruthamReading::Vedha { pierced } => put("pierced", i64::from(pierced)),
            }
        }
    }
    assert_eq!(expected.len(), 23, "every column of the row a chart");
    for (name, cells) in &expected {
        assert_eq!(&ints("poruthams", name), cells, "{name}");
    }
    let tens: Vec<&teistro::PoruthamRow> = matched
        .iter()
        .flat_map(|one| &one.porutham.considerations)
        .collect();
    assert_eq!(tens.len(), 10 * instants.len());
    for (column, cell) in [
        (
            "koota",
            &(|row: &teistro::PoruthamRow| i64::from(row.reading.koota().id()))
                as &dyn Fn(&teistro::PoruthamRow) -> i64,
        ),
        ("agrees", &|row: &teistro::PoruthamRow| {
            i64::from(row.agrees)
        }),
        ("lifted", &|row: &teistro::PoruthamRow| {
            i64::from(row.lifted)
        }),
    ] {
        assert_eq!(
            ints("porutham_rows", column),
            tens.iter().map(|row| cell(row)).collect::<Vec<_>>(),
            "{column}"
        );
    }

    // The Kuja dosha, a side's seven cells and whether both carry it.
    let mut expected = std::collections::BTreeMap::<String, Vec<i64>>::new();
    for one in matched.iter().map(|one| &one.kuja) {
        for (who, side) in [("bride", &one.bride), ("groom", &one.groom)] {
            for (from, reading) in ["lagna", "moon", "venus"].iter().zip(&side.readings) {
                expected
                    .entry(format!("{who}_{from}_house"))
                    .or_default()
                    .push(i64::from(reading.house));
                expected
                    .entry(format!("{who}_{from}_in_houses"))
                    .or_default()
                    .push(i64::from(reading.in_houses));
            }
            expected
                .entry(format!("{who}_dosha"))
                .or_default()
                .push(i64::from(side.dosha));
        }
        expected
            .entry("both".to_owned())
            .or_default()
            .push(i64::from(one.both));
    }
    assert_eq!(expected.len(), 15, "every column of the row a chart");
    for (name, cells) in &expected {
        assert_eq!(&ints("kujas", name), cells, "{name}");
    }

    // The marriage doshas, a count a chart and the entries ragged under it.
    assert_eq!(
        ints("marriage_doshas", "count"),
        matched
            .iter()
            .map(|one| i64::try_from(one.doshas().len()).unwrap())
            .collect::<Vec<_>>()
    );
    let listed: Vec<teistro::MarriageDosha> =
        matched.iter().flat_map(teistro::Matched::doshas).collect();
    assert!(
        listed.iter().any(|one| one.side.is_none()),
        "a dosha between the two"
    );
    for (column, cell) in [
        (
            "system",
            &(|one: &teistro::MarriageDosha| TsDoshaSystem::from(one.system) as i64)
                as &dyn Fn(&teistro::MarriageDosha) -> i64,
        ),
        ("koota", &|one: &teistro::MarriageDosha| {
            one.koota.map_or(0, |koota| i64::from(koota.id()))
        }),
        ("side", &|one: &teistro::MarriageDosha| {
            one.side.map_or(0, |side| TsMatchRole::from(side) as i64)
        }),
        ("lifted", &|one: &teistro::MarriageDosha| {
            i64::from(one.lifted)
        }),
    ] {
        assert_eq!(
            ints("marriage_dosha_rows", column),
            listed.iter().map(cell).collect::<Vec<_>>(),
            "{column}"
        );
    }

    // None asked is empty sections; a refusal is named by its field.
    let bytes = chart_blob(&ctx, &base).unwrap();
    let reader = Reader::parse(&bytes, &schema).unwrap();
    for (section, column) in [
        ("matchings", "total"),
        ("matching_kootas", "koota"),
        ("poruthams", "agreeing"),
        ("porutham_rows", "koota"),
        ("kujas", "both"),
        ("marriage_doshas", "count"),
        ("marriage_dosha_rows", "system"),
    ] {
        assert_eq!(
            reader.column(section, column).unwrap().len(),
            0,
            "{section}"
        );
    }
    let unsided = CString::new(
        r#"{"partner": {"instant": 2447892.5, "place": {"latitude": 27.7, "longitude": 85.3, "altitude": 0}}, "partnerRole": "UNCLE"}"#,
    )
    .unwrap();
    let status = chart_blob(
        &ctx,
        &TsChartRequest {
            matching_json: unsided.as_ptr(),
            ..base
        },
    )
    .unwrap_err();
    assert_eq!(status, Status::InvalidArg);
    assert_eq!(ctx.last_error().2.as_deref(), Some("matching.partnerRole"));
}

fn naam_blob(ctx: &Ctx, request: &str) -> Result<Vec<u8>, Status> {
    let request = CString::new(request).unwrap();
    let mut blob = TsBlob::empty();
    // SAFETY: a live context, a NUL-terminated request and a valid slot.
    let status =
        unsafe { teistro_ffi::naam::ts_naam_milan(ctx.handle, request.as_ptr(), &raw mut blob) };
    let bytes = (status == Status::Ok).then(|| {
        // SAFETY: the library wrote `len` bytes.
        unsafe { core::slice::from_raw_parts(blob.data, blob.len) }.to_vec()
    });
    // SAFETY: a descriptor the library wrote, or the empty one.
    unsafe { ts_blob_free(&raw mut blob) };
    bytes.ok_or(status)
}

/// Two names cross as the kernel reads them, the match in the chart's own
/// sections, and a refusal is named down to its side.
#[test]
fn two_names_cross_as_the_kernel_matches_them() {
    use teistro_ffi::naam::{TsNameVarga, TsVargaRelation};

    let ctx = Ctx::defaults();
    let schema = teistro_ffi::schemas::naam();
    let request =
        r#"{"bride": "सीता", "groom": "जोशी", "rules": {"name": {"abhijit": "SHRAVANA"}}}"#;
    let bytes = naam_blob(&ctx, request).unwrap();
    let reader = Reader::parse(&bytes, &schema).unwrap();
    let ints = |section: &str, name: &str| -> Vec<i64> {
        reader
            .column(section, name)
            .unwrap()
            .into_iter()
            .map(ScalarValue::as_i64)
            .collect()
    };
    let read = teistro::NaamRequest::from_json(request)
        .unwrap()
        .answer()
        .unwrap();
    let names = [read.bride, read.groom];
    for (column, cell) in [
        (
            "cell",
            &(|one: &teistro::NameSyllable| i64::from(one.cell))
                as &dyn Fn(&teistro::NameSyllable) -> i64,
        ),
        ("nakshatra", &|one: &teistro::NameSyllable| {
            one.nakshatra.map_or(0, |star| i64::from(star.id()))
        }),
        ("abhijit", &|one: &teistro::NameSyllable| {
            i64::from(one.nakshatra.is_none())
        }),
        ("quarter", &|one: &teistro::NameSyllable| {
            i64::from(one.quarter)
        }),
        ("varga", &|one: &teistro::NameSyllable| {
            TsNameVarga::from(one.varga) as i64
        }),
    ] {
        assert_eq!(
            ints("naam_names", column),
            names.iter().map(cell).collect::<Vec<_>>(),
            "{column}"
        );
    }
    // The groom's syllable is Abhijit's, placed in Shravana's first pada.
    assert_eq!(ints("naam_names", "abhijit"), [0, 1]);
    assert_eq!(
        reader.fixed("naam_varga").unwrap()[0].as_i64(),
        TsVargaRelation::from(read.varga.relation) as i64
    );
    assert_eq!(
        reader.column("matchings", "total").unwrap()[0].as_f64(),
        read.ashta.total
    );
    assert_eq!(
        ints("matching_kootas", "koota"),
        read.ashta
            .kootas
            .iter()
            .map(|row| i64::from(row.reading.koota().id()))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        ints("poruthams", "agreeing"),
        [i64::from(read.porutham.agreeing)]
    );
    assert_eq!(ints("porutham_rows", "agrees").len(), 10);

    // The four match sections share their shapes with a chart's.
    let charts = teistro_ffi::schemas::charts();
    for name in ["matchings", "matching_kootas", "poruthams", "porutham_rows"] {
        let (_, mine) = schema.section(name).unwrap();
        let (_, chart) = charts.section(name).unwrap();
        assert_eq!(
            (mine.shape.as_deref(), chart.shape.as_deref()),
            (Some(name), Some(name))
        );
    }

    // A refusal is named down to the side and the knob.
    for (request, field) in [
        (
            r#"{"bride": "सीता", "groom": "जोशी"}"#,
            "naam.groom.abhijit",
        ),
        (r#"{"bride": "Sita", "groom": "राम"}"#, "naam.bride.name"),
        (r#"{"bride": "सीता"}"#, "naam"),
    ] {
        assert_eq!(
            naam_blob(&ctx, request).unwrap_err(),
            Status::InvalidArg,
            "{request}"
        );
        assert_eq!(ctx.last_error().2.as_deref(), Some(field), "{request}");
    }
}

/// An entry point that reads a JSON request and answers JSON.
type JsonEntry = unsafe extern "C" fn(*const TsContext, *const c_char, *mut TsString) -> Status;

/// What a JSON entry point answers, or the status it refuses with.
fn entry_json(entry: JsonEntry, ctx: &Ctx, request: &str) -> Result<String, Status> {
    let request = CString::new(request).unwrap();
    let mut json = TsString::empty();
    // SAFETY: a live context, a NUL-terminated request and a valid slot.
    let status = unsafe { entry(ctx.handle, request.as_ptr(), &raw mut json) };
    if status == Status::Ok {
        Ok(owned(json))
    } else {
        // SAFETY: the empty descriptor a refusal leaves.
        unsafe { ts_string_free(&raw mut json) };
        Err(status)
    }
}

fn numerology_json(ctx: &Ctx, request: &str) -> Result<String, Status> {
    entry_json(teistro_ffi::numerology::ts_numerology_profile, ctx, request)
}

/// A name and a date cross as the façade reads them, the profile as its
/// own JSON, and a refusal is named under `numerology`.
#[test]
fn a_name_and_a_date_cross_as_the_kernel_reads_them() {
    let ctx = Ctx::defaults();
    let request = r#"{"name": "Henry Elder", "date": {"year": 1872, "month": 1, "day": 17}}"#;
    let crossed = numerology_json(&ctx, request).unwrap();
    let kernel = teistro::NumerologyRequest::from_json(request)
        .and_then(|asked| asked.answer())
        .unwrap();
    assert_eq!(crossed, teistro_core::envelope::canonical_json(&kernel));
    let read: serde_json::Value = serde_json::from_str(&crossed).unwrap();
    assert_eq!(
        read["pythagoreanName"]["reduction"]["steps"],
        serde_json::json!([15, 6])
    );
    assert_eq!(
        read["pythagoreanName"]["words"][0]["letters"][0],
        serde_json::json!({"letter": "H", "value": 8})
    );
    assert_eq!(
        read["pythagoreanBirth"]["sum"]["steps"],
        serde_json::json!([18, 9])
    );
    assert_eq!(read["baseline"], serde_json::Value::Null);

    for (request, field) in [
        (
            r#"{"name": "Kṛṣṇa", "date": {"year": 1990, "month": 1, "day": 1}}"#,
            "numerology.name",
        ),
        (
            r#"{"name": "Rama", "date": {"year": 1900, "month": 2, "day": 29}}"#,
            "numerology.date",
        ),
        (
            r#"{"name": "Rama", "date": {"year": 1990, "month": 1, "day": 1}, "rules": {"master": "NONE"}}"#,
            "numerology.rules.master",
        ),
        (r#"{"name": "Rama"}"#, "numerology"),
    ] {
        assert_eq!(
            numerology_json(&ctx, request).unwrap_err(),
            Status::InvalidArg,
            "{request}"
        );
        assert_eq!(ctx.last_error().2.as_deref(), Some(field), "{request}");
    }
}

/// A mundane chart's moment, a relocation and a map's lines cross as the
/// façade answers them, and a refusal is named under each record
/// (`03-design/mundane-charts.md`, `03-design/astrocartography.md`).
#[cfg(all(feature = "western", feature = "builtin-ephemeris"))]
#[test]
fn a_mundane_moment_a_relocation_and_a_map_cross_as_the_facade_answers_them() {
    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    let sdk = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap();
    let mundane = r#"{"kind": "NEW_MOON_BEFORE_INGRESS", "year": 2024, "ingress": "ARIES_INGRESS", "latitudeDeg": 51.5, "longitudeDeg": -0.12}"#;
    let crossed = entry_json(teistro_ffi::mundane::ts_chart_mundane, &ctx, mundane).unwrap();
    let kernel = sdk
        .chart()
        .mundane_moment(&teistro::MundaneRequest::from_json(mundane).unwrap())
        .unwrap();
    assert_eq!(crossed, teistro_core::envelope::canonical_json(&kernel));
    let relocated = r#"{"instant": 2447000.25, "places": [{"latitudeDeg": 27.7172, "longitudeDeg": 85.324}, {"latitudeDeg": -33.9, "longitudeDeg": 18.4}]}"#;
    let crossed = entry_json(teistro_ffi::mapping::ts_chart_relocated, &ctx, relocated).unwrap();
    let kernel = sdk
        .chart()
        .relocated(&teistro::RelocationRequest::from_json(relocated).unwrap())
        .unwrap();
    assert_eq!(crossed, teistro_core::envelope::canonical_json(&kernel));
    let map = r#"{"instant": 2447000.25, "bodies": ["MOON", "SATURN"], "stepDeg": 5, "projection": "ZODIACAL"}"#;
    let crossed = entry_json(teistro_ffi::mapping::ts_chart_astrocartography, &ctx, map).unwrap();
    let kernel = sdk
        .chart()
        .astrocartography(&teistro::AstrocartographyRequest::from_json(map).unwrap())
        .unwrap();
    assert_eq!(crossed, teistro_core::envelope::canonical_json(&kernel));
    for (entry, request, field) in [
        (
            teistro_ffi::mundane::ts_chart_mundane as JsonEntry,
            r#"{"kind": "EVENT", "latitudeDeg": 0, "longitudeDeg": 0}"#,
            "mundane.event",
        ),
        (
            teistro_ffi::mapping::ts_chart_relocated,
            r#"{"instant": 2447000.25, "places": []}"#,
            "relocated.places",
        ),
        (
            teistro_ffi::mapping::ts_chart_astrocartography,
            r#"{"instant": 2447000.25, "bodies": ["SUN"], "stepDeg": 0}"#,
            "astrocartography.stepDeg",
        ),
        (
            teistro_ffi::mapping::ts_chart_astrocartography,
            r#"{"instant": 2447000.25, "bodies": ["KETU", "PLUTO"], "pole": 1}"#,
            "astrocartography.pole",
        ),
    ] {
        assert_eq!(
            entry_json(entry, &ctx, request).unwrap_err(),
            Status::InvalidArg,
            "{request}"
        );
        assert_eq!(ctx.last_error().2.as_deref(), Some(field), "{request}");
    }
}

/// A birth star's navatara chakra crosses as the kernel answers it, the
/// special stars at the verse's counts, and a refusal is named under
/// `navatara` (`03-design/navatara-chakra.md`).
#[cfg(feature = "muhurta")]
#[test]
fn a_navatara_chakra_crosses_as_the_kernel_answers_it() {
    let ctx = Ctx::defaults();
    let request = r#"{"birth": "ASHWINI"}"#;
    let crossed = entry_json(teistro_ffi::navatara::ts_navatara, &ctx, request).unwrap();
    let kernel = teistro::NavataraRequest::from_json(request)
        .unwrap()
        .answer();
    assert_eq!(crossed, teistro_core::envelope::canonical_json(&kernel));
    let read: Vec<serde_json::Value> = serde_json::from_str(&crossed).unwrap();
    let special: Vec<(u64, &str, &str)> = read
        .iter()
        .filter(|row| !row["special"].is_null())
        .map(|row| {
            (
                row["count"].as_u64().unwrap(),
                row["nakshatra"].as_str().unwrap(),
                row["special"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        special,
        [
            (1, "ASHWINI", "JANMA"),
            (10, "MAGHA", "KARMA"),
            (16, "VISHAKHA", "SANGHATIKA"),
            (18, "JYESHTHA", "SAMUDAYA"),
            (23, "DHANISHTHA", "VAINASHIKA"),
            (25, "PURVA_BHADRAPADA", "MANASA"),
        ]
    );
    for (request, field) in [
        (r#"{"birth": "ABHIJIT"}"#, "navatara.birth"),
        (r#"{"birth": "ASHWINI", "star": "MAGHA"}"#, "navatara.star"),
    ] {
        assert_eq!(
            entry_json(teistro_ffi::navatara::ts_navatara, &ctx, request).unwrap_err(),
            Status::InvalidArg,
            "{request}"
        );
        assert_eq!(ctx.last_error().2.as_deref(), Some(field), "{request}");
    }
}

/// An aayadi reading crosses as the kernel answers it: the gloss's 29 by
/// 7 hastas reckon the lion, Rohini and vyaya 4 under *Muhurta
/// Chintamani*, and every refusal is named under `aayadi`
/// (`03-design/aayadi.md`).
#[cfg(feature = "muhurta")]
#[test]
fn an_aayadi_reading_crosses_as_the_kernel_answers_it() {
    let ctx = Ctx::defaults();
    let request = r#"{"system": "CHINTAMANI", "length": 29, "breadth": 7, "owner": "ANURADHA"}"#;
    let crossed = entry_json(teistro_ffi::aayadi::ts_aayadi, &ctx, request).unwrap();
    let kernel = teistro::AayadiRequest::from_json(request)
        .unwrap()
        .answer()
        .unwrap();
    assert_eq!(crossed, teistro_core::envelope::canonical_json(&kernel));
    let read: serde_json::Value = serde_json::from_str(&crossed).unwrap();
    let counts: Vec<u64> = read["quantities"]
        .as_array()
        .unwrap()
        .iter()
        .map(|reckoned| reckoned["count"].as_u64().unwrap())
        .collect();
    assert_eq!(counts, [3, 7, 3, 4, 1, 4, 4, 2, 64, 4]);
    assert_eq!(read["quantities"][0]["yoni"], "SIMHA");
    assert_eq!(read["quantities"][5]["nakshatra"], "ROHINI");
    assert_eq!(read["tara"], "SADHANA");
    for (request, field) in [
        (
            r#"{"system": "MAYAMATA", "length": 0, "breadth": 7}"#,
            "aayadi.length",
        ),
        (
            r#"{"system": "MAYAMATA", "length": 7, "breadth": 1000001}"#,
            "aayadi.breadth",
        ),
        (
            r#"{"system": "MAYAMATA", "length": 7, "breadth": 7, "measure": "SUM"}"#,
            "aayadi.measure",
        ),
    ] {
        assert_eq!(
            entry_json(teistro_ffi::aayadi::ts_aayadi, &ctx, request).unwrap_err(),
            Status::InvalidArg,
            "{request}"
        );
        assert_eq!(ctx.last_error().2.as_deref(), Some(field), "{request}");
    }
}

/// The naming of a child crosses as the façade answers it: each entry's
/// JSON is the façade's own, a book loaded through the boundary is the
/// context's for a later suggestion, and every refusal is named under
/// `naming` (`03-design/namakarana.md` §10).
#[test]
fn a_child_is_named_across_the_boundary() {
    use teistro_ffi::naming::{
        ts_naming_check, ts_naming_load, ts_naming_of, ts_naming_read, ts_naming_suggest,
        ts_naming_syllables,
    };
    let ctx = Ctx::defaults();
    let facade = teistro::Context::builder().build().unwrap();
    let syllables = r#"{"of": {"of": "RASHI", "rashi": "CAPRICORN"}}"#;
    assert_eq!(
        entry_json(ts_naming_syllables, &ctx, syllables).unwrap(),
        teistro_core::envelope::canonical_json(
            &teistro::NamingSyllablesRequest::from_json(syllables)
                .and_then(|asked| asked.answer(&facade))
                .unwrap()
        )
    );
    let read = r#"{"names": ["राम", "ऐश्वर्य"]}"#;
    assert_eq!(
        entry_json(ts_naming_read, &ctx, read).unwrap(),
        teistro_core::envelope::canonical_json(
            &teistro::NamingReadRequest::from_json(read)
                .unwrap()
                .answer(&facade)
        )
    );
    let check = r#"{"names": ["चूडामणि"], "birth": {"nakshatra": "ASHWINI", "pada": 1}}"#;
    assert_eq!(
        entry_json(ts_naming_check, &ctx, check).unwrap(),
        teistro_core::envelope::canonical_json(
            &teistro::NamingCheckRequest::from_json(check)
                .and_then(|asked| asked.answer(&facade))
                .unwrap()
        )
    );
    let of = r#"{"birth": {"nakshatra": "KRITTIKA", "pada": 1}}"#;
    assert_eq!(
        entry_json(ts_naming_of, &ctx, of).unwrap(),
        teistro_core::envelope::canonical_json(
            &teistro::NamingOfRequest::from_json(of)
                .and_then(|asked| asked.answer(&facade))
                .unwrap()
        )
    );

    let book =
        r#"{"book": {"names": [{"devanagari": "गणेश"}, {"devanagari": "गीता", "sex": "FEMALE"}]}}"#;
    let loaded: serde_json::Value =
        serde_json::from_str(&entry_json(ts_naming_load, &ctx, book).unwrap()).unwrap();
    assert_eq!(loaded["names"], 2);
    let id = loaded["book"].as_str().unwrap();
    let asked = format!(r#"{{"bookId": "{id}", "birth": {{"nakshatra": "ARDRA", "pada": 3}}}}"#);
    let found: serde_json::Value =
        serde_json::from_str(&entry_json(ts_naming_suggest, &ctx, &asked).unwrap()).unwrap();
    assert_eq!(found["book"], id);
    assert_eq!(found["names"].as_array().map(Vec::len), Some(2));

    let refusals: [(JsonEntry, &str, &str); 6] = [
        (
            ts_naming_syllables,
            r#"{"of": {"of": "PADA", "nakshatra": "ASHWINI", "pada": 9}}"#,
            "naming.of.pada",
        ),
        (ts_naming_read, r#"{"names": "राम"}"#, "naming.names"),
        (
            ts_naming_check,
            r#"{"names": [], "birth": {"nakshatra": "ASHWINI", "pada": 0}}"#,
            "naming.birth.pada",
        ),
        (
            ts_naming_of,
            r#"{"birth": {"nakshatra": "ASHWINI", "pada": 1}, "colour": 1}"#,
            "naming.colour",
        ),
        (
            ts_naming_load,
            r#"{"book": {"names": [{"devanagari": "Ram"}]}}"#,
            "naming.book.names[0].devanagari",
        ),
        (
            ts_naming_suggest,
            r#"{"bookId": "x", "birth": {"nakshatra": "ASHWINI", "pada": 1}}"#,
            "naming.bookId",
        ),
    ];
    for (entry, request, field) in refusals {
        assert_eq!(
            entry_json(entry, &ctx, request).unwrap_err(),
            Status::InvalidArg,
            "{request}"
        );
        assert_eq!(ctx.last_error().2.as_deref(), Some(field), "{request}");
    }
}

/// A stored baseline snapshot crosses as the translation reads it, the
/// translation as its own JSON; a refusal names the stored field under
/// `snapshot`, a decision with its crux as the hint
/// (`03-design/compat-shim.md` §4).
#[test]
fn a_stored_baseline_snapshot_crosses_as_the_translation_reads_it() {
    use teistro_core::settings::recorded::{Snapshot, recorded};

    let ctx = Ctx::defaults();
    let entry = teistro_ffi::recorded::ts_recorded_settings;
    let snapshot = r#"{"ayanamsaId": 3, "houseSystem": "placidus", "locale": {"language": "ne", "script": "Deva"}}"#;
    let crossed = entry_json(entry, &ctx, snapshot).unwrap();
    let kernel = recorded(&Snapshot::from_json(snapshot).unwrap()).unwrap();
    assert_eq!(crossed, teistro_core::envelope::canonical_json(&kernel));
    let read: serde_json::Value = serde_json::from_str(&crossed).unwrap();
    assert_eq!(read["locale"], "ne-Deva-NP");

    for (snapshot, status, field, hint) in [
        (
            r#"{"suryaBija": true}"#,
            Status::Unsupported,
            "snapshot.suryaBija",
            Some("C777"),
        ),
        (
            r#"{"nodeType": "osculating"}"#,
            Status::InvalidArg,
            "snapshot.nodeType",
            Some("03-design/compat-shim.md §4.2"),
        ),
        ("[1]", Status::InvalidArg, "snapshot", None),
    ] {
        assert_eq!(
            entry_json(entry, &ctx, snapshot).unwrap_err(),
            status,
            "{snapshot}"
        );
        let record = ctx.last_error();
        assert_eq!(record.2.as_deref(), Some(field), "{snapshot}");
        assert_eq!(record.3.as_deref(), hint, "{snapshot}");
    }
    // A null snapshot is named, and nothing is written.
    let mut json = TsString::empty();
    // SAFETY: a live context, a null snapshot the entry refuses, a valid slot.
    let status = unsafe { entry(ctx.handle, core::ptr::null(), &raw mut json) };
    assert_eq!(status, Status::InvalidArg);
    assert_eq!(ctx.last_error().2.as_deref(), Some("snapshot_json"));
}

/// Prashna crosses: a request's `prashna_json` answers every chart as the
/// chart of its question's moment, canonical JSON in the `prashna`
/// section, the façade's own reading over the Shadbala the request asks
/// for itself, spelled as the section's description says; none asked is
/// an empty section, and a refusal names the field under `prashna`
/// (`03-design/prashna.md`).
#[test]
fn a_chart_request_answers_prashna() {
    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    let births = [2_447_995.489_583_333_5, 2_451_545.0];
    let base = chart_request(&births, (27.7172, 85.324), 20_700);
    let text =
        r#"{"question":{"house":7,"number":14},"rules":{"score":"BASELINE","graded":"PARASHARI"}}"#;
    let json = CString::new(text).unwrap();
    let section = |asked: &TsChartRequest| {
        let bytes = chart_blob(&ctx, asked)
            .unwrap_or_else(|status| panic!("{status:?}: {:?}", ctx.last_error()));
        let schema = schemas::charts();
        let reader = Reader::parse(&bytes, &schema).unwrap();
        String::from_utf8(reader.bytes("prashna").unwrap().to_vec()).unwrap()
    };
    let crossed: serde_json::Value = serde_json::from_str(&section(&TsChartRequest {
        prashna_json: json.as_ptr(),
        ..base
    }))
    .unwrap();

    // The façade's own reading, over a document carrying its Shadbala.
    let sdk = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap();
    let place = teistro::quantity::Place::try_from_degrees(27.7172, 85.324, 0.0).unwrap();
    let clock = teistro::UtcOffset::try_from_seconds(20_700).unwrap();
    let natal = sdk
        .chart()
        .readings(
            &births.map(teistro::quantity::JulianDay::<teistro::quantity::Utc>::literal),
            &teistro::ChartRequest::at(place, clock).with_shadbala(),
        )
        .unwrap()
        .value;
    let asked = teistro::PrashnaRequest::from_json(text).unwrap();
    let expected: Vec<teistro::prashna::Prashna> = natal
        .iter()
        .map(|document| sdk.chart().prashna(document, &asked).unwrap())
        .collect();
    let canonical: serde_json::Value =
        serde_json::from_str(&teistro_core::envelope::canonical_json(&expected)).unwrap();
    assert_eq!(crossed, canonical);

    // Spelled as the section says, member for member.
    let keys = |value: &serde_json::Value| {
        let mut keys: Vec<String> = value.as_object().unwrap().keys().cloned().collect();
        keys.sort();
        keys
    };
    let one = &crossed[0];
    assert_eq!(
        keys(one),
        [
            "change",
            "graded",
            "link",
            "links",
            "mook",
            "moon",
            "numberSign",
            "rules",
            "score",
            "timing",
            "triKala",
            "verdict",
            "weak"
        ]
    );
    assert_eq!(
        keys(&one["link"]),
        [
            "kamboola",
            "kind",
            "meaning",
            "moonless",
            "samarasimha",
            "through",
            "yoga"
        ]
    );
    assert_eq!(
        keys(&one["triKala"]),
        ["future", "lagnesha", "past", "present"]
    );
    assert_eq!(one["weak"].as_array().map(Vec::len), Some(7));
    assert_eq!(
        keys(&one["graded"]),
        [
            "grades",
            "ill",
            "lagneshaSeesLagna",
            "lords",
            "moonFree",
            "moonSeesLagna",
            "onLagna",
            "onLagnesha",
            "rule"
        ]
    );
    assert_eq!(keys(&one["verdict"]), ["clauses", "outcome"]);
    assert_eq!(
        keys(&one["timing"]),
        [
            "amount",
            "between",
            "count",
            "graha",
            "multiplier",
            "rule",
            "tie",
            "unit"
        ]
    );
    assert_eq!(
        keys(&one["mook"]),
        ["graha", "house", "person", "rule", "thought", "tie"]
    );
    assert_eq!(keys(&one["moon"]), ["clauses", "rules"]);
    assert_eq!(
        keys(&one["score"]),
        ["answer", "applyingTo", "factors", "points", "void"]
    );
    assert_eq!(
        keys(&one["links"]),
        [
            "between",
            "held",
            "house",
            "karyesha",
            "lagnesha",
            "sameLord",
            "sign",
            "states",
            "unanswered"
        ]
    );
    assert_eq!(one["numberSign"], "TAURUS");

    // None asked is an empty section.
    assert_eq!(section(&base), "");

    // A refusal names the field under the record.
    let bad = CString::new(r#"{"question":{"house":13}}"#).unwrap();
    let refused = chart_blob(
        &ctx,
        &TsChartRequest {
            prashna_json: bad.as_ptr(),
            ..base
        },
    );
    assert_eq!(refused, Err(Status::InvalidArg));
    assert_eq!(
        ctx.last_error().2.as_deref(),
        Some("prashna.question.house")
    );
}

/// Remedies cross: a request's `remedies_json` answers every chart's
/// remedies as canonical JSON in the `remedies` section, the façade's own
/// over the Vimśottarī daśā the record asks for itself, spelled as the
/// section's description says; none asked is an empty section, and a
/// refusal names the field under `remedies` (`03-design/remedies.md`).
#[test]
fn a_chart_request_answers_remedies() {
    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    let births = [2_447_995.489_583_333_5, 2_451_545.0];
    let base = chart_request(&births, (27.7172, 85.324), 20_700);
    let text = r#"{"at":2460676.5,"rules":{"shanti":{"rik":"YAJNAVALKYA"}}}"#;
    let json = CString::new(text).unwrap();
    let section = |asked: &TsChartRequest| {
        let bytes = chart_blob(&ctx, asked)
            .unwrap_or_else(|status| panic!("{status:?}: {:?}", ctx.last_error()));
        let schema = schemas::charts();
        let reader = Reader::parse(&bytes, &schema).unwrap();
        String::from_utf8(reader.bytes("remedies").unwrap().to_vec()).unwrap()
    };
    let crossed: serde_json::Value = serde_json::from_str(&section(&TsChartRequest {
        remedies_json: json.as_ptr(),
        ..base
    }))
    .unwrap();

    // The façade's own, over a document carrying the Vimśottarī daśā.
    let sdk = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap();
    let place = teistro::quantity::Place::try_from_degrees(27.7172, 85.324, 0.0).unwrap();
    let clock = teistro::UtcOffset::try_from_seconds(20_700).unwrap();
    let natal = sdk
        .chart()
        .readings(
            &births.map(teistro::quantity::JulianDay::<teistro::quantity::Utc>::literal),
            &teistro::ChartRequest::at(place, clock)
                .with_dashas([teistro::catalogue::DashaSystem::Vimshottari]),
        )
        .unwrap()
        .value;
    let asked = teistro::RemedyRequest::from_json(text).unwrap();
    let expected: Vec<teistro::remedies::Remedies> = natal
        .iter()
        .map(|document| sdk.chart().remedies(document, &asked).unwrap())
        .collect();
    let canonical: serde_json::Value =
        serde_json::from_str(&teistro_core::envelope::canonical_json(&expected)).unwrap();
    assert_eq!(crossed, canonical);

    // Spelled as the section says, member for member.
    let keys = |value: &serde_json::Value| {
        let mut keys: Vec<String> = value.as_object().unwrap().keys().cloned().collect();
        keys.sort();
        keys
    };
    let one = &crossed[0];
    assert_eq!(
        keys(one),
        ["functional", "ishtaDevata", "rules", "shantis", "subjects"]
    );
    assert_eq!(keys(&one["rules"]), ["devata", "functional", "shanti"]);
    assert_eq!(
        keys(&one["functional"]),
        [
            "badhaka",
            "lagna",
            "marakas",
            "rows",
            "scheme",
            "yogakarakas"
        ]
    );
    assert_eq!(
        keys(&one["functional"]["rows"][0]),
        ["clauses", "graha", "houses", "nature"]
    );
    assert_eq!(keys(&one["subjects"]), ["antardasha", "subjects"]);
    assert_eq!(keys(&one["subjects"]["antardasha"]), ["holds", "shanti"]);
    assert_eq!(
        keys(&one["subjects"]["antardasha"]["shanti"]),
        [
            "antardasha",
            "chapter",
            "conditions",
            "mahadasha",
            "page",
            "remedies",
            "verses"
        ]
    );
    assert_eq!(
        keys(&one["shantis"][0]),
        [
            "dakshina",
            "direction",
            "food",
            "gem",
            "graha",
            "image",
            "japaThousands",
            "mandala",
            "rik",
            "samidh",
            "substance"
        ]
    );
    assert_eq!(
        keys(&one["ishtaDevata"]),
        ["amatya", "atmakaraka", "inNavamsha", "inRasi", "karakamsha"]
    );
    assert_eq!(
        keys(&one["ishtaDevata"]["inRasi"]),
        ["devotions", "minor", "rules", "sign"]
    );
    assert_eq!(
        keys(&one["ishtaDevata"]["amatya"]),
        ["amsha", "graha", "inNavamsha", "inRasi"]
    );
    assert_eq!(
        keys(&one["ishtaDevata"]["amatya"]["inRasi"]),
        ["house", "joined", "sign", "twelfth"]
    );

    // None asked is an empty section.
    assert_eq!(section(&base), "");

    // A refusal names the field under the record.
    let bad = CString::new(r#"{"rules":{"devatas":{}}}"#).unwrap();
    let refused = chart_blob(
        &ctx,
        &TsChartRequest {
            remedies_json: bad.as_ptr(),
            ..base
        },
    );
    assert_eq!(refused, Err(Status::InvalidArg));
    assert_eq!(
        ctx.last_error().2.as_deref(),
        Some("remedies.rules.devatas")
    );
}

/// A chart request's `lalkitab_json` reads every chart's Lal Kitab
/// through the façade, the section carrying what the façade answers and
/// spelled as its description says; a refusal names the field under
/// `lalkitab` (`03-design/lalkitab.md`).
#[test]
fn a_chart_request_answers_lalkitab() {
    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    let births = [2_447_995.489_583_333_5, 2_451_545.0];
    let base = chart_request(&births, (27.7172, 85.324), 20_700);
    let text = r#"{"cycle":{"planet":"graha.VENUS","year":17},"year":43}"#;
    let json = CString::new(text).unwrap();
    let section = |asked: &TsChartRequest| {
        let bytes = chart_blob(&ctx, asked)
            .unwrap_or_else(|status| panic!("{status:?}: {:?}", ctx.last_error()));
        let schema = schemas::charts();
        let reader = Reader::parse(&bytes, &schema).unwrap();
        String::from_utf8(reader.bytes("lalkitab").unwrap().to_vec()).unwrap()
    };
    let crossed: serde_json::Value = serde_json::from_str(&section(&TsChartRequest {
        lalkitab_json: json.as_ptr(),
        ..base
    }))
    .unwrap();

    // The façade's own.
    let sdk = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap();
    let place = teistro::quantity::Place::try_from_degrees(27.7172, 85.324, 0.0).unwrap();
    let clock = teistro::UtcOffset::try_from_seconds(20_700).unwrap();
    let natal = sdk
        .chart()
        .readings(
            &births.map(teistro::quantity::JulianDay::<teistro::quantity::Utc>::literal),
            &teistro::ChartRequest::at(place, clock),
        )
        .unwrap()
        .value;
    let asked = teistro::LalKitabRequest::from_json(text).unwrap();
    let expected: Vec<teistro::lalkitab::Life> = natal
        .iter()
        .map(|document| sdk.chart().lalkitab(document, &asked).unwrap())
        .collect();
    let canonical: serde_json::Value =
        serde_json::from_str(&teistro_core::envelope::canonical_json(&expected)).unwrap();
    assert_eq!(crossed, canonical);

    // Spelled as the section says, member for member.
    let keys = |value: &serde_json::Value| {
        let mut keys: Vec<String> = value.as_object().unwrap().keys().cloned().collect();
        keys.sort();
        keys
    };
    let one = &crossed[0];
    assert_eq!(keys(one), ["cycle", "periods", "reading", "year"]);
    assert_eq!(
        keys(&one["reading"]),
        ["flags", "houses", "masnui", "pitri", "planets", "rinas"]
    );
    assert_eq!(
        keys(&one["reading"]["planets"][0]),
        [
            "awake",
            "casts",
            "dignities",
            "graha",
            "house",
            "kayam",
            "owners"
        ]
    );
    assert_eq!(
        keys(&one["reading"]["houses"][0]),
        ["awake", "house", "lookedAtBy", "occupants", "waker"]
    );
    assert_eq!(
        keys(&one["reading"]["flags"]),
        ["dharmi", "nabalig", "ratandha", "sathi"]
    );
    assert_eq!(keys(&one["cycle"]), ["planet", "year"]);
    assert_eq!(keys(&one["periods"][0]), ["from", "planet", "to"]);
    assert_eq!(keys(&one["year"]), ["annual", "ruler", "thirds", "year"]);
    assert_eq!(one["year"]["ruler"], "JUPITER");
    assert_eq!(one["year"]["annual"], serde_json::Value::Null);

    // None asked is an empty section.
    assert_eq!(section(&base), "");

    // A refusal names the field under the record.
    let bad = CString::new(r#"{"year":121}"#).unwrap();
    let refused = chart_blob(
        &ctx,
        &TsChartRequest {
            lalkitab_json: bad.as_ptr(),
            ..base
        },
    );
    assert_eq!(refused, Err(Status::InvalidArg));
    assert_eq!(ctx.last_error().2.as_deref(), Some("lalkitab.year"));
}

/// A chart request's `sarvatobhadra_json` reads every chart's chakra
/// through the façade, the transit charts founded once for the batch, the
/// section carrying what the façade answers and spelled as its
/// description says; a refusal names the field under `sarvatobhadra`
/// (`03-design/gochar.md` §8).
#[test]
fn a_chart_request_answers_the_sarvatobhadra() {
    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    let births = [2_447_995.489_583_333_5, 2_451_545.0];
    let base = chart_request(&births, (27.7172, 85.324), 20_700);
    let text =
        r#"{"instants":[2460676.5,2460776.5],"motion":"SUN","name":{"letter":"र","vowel":"A"}}"#;
    let json = CString::new(text).unwrap();
    let section = |asked: &TsChartRequest| {
        let bytes = chart_blob(&ctx, asked)
            .unwrap_or_else(|status| panic!("{status:?}: {:?}", ctx.last_error()));
        let schema = schemas::charts();
        let reader = Reader::parse(&bytes, &schema).unwrap();
        String::from_utf8(reader.bytes("sarvatobhadra").unwrap().to_vec()).unwrap()
    };
    let crossed: serde_json::Value = serde_json::from_str(&section(&TsChartRequest {
        sarvatobhadra_json: json.as_ptr(),
        ..base
    }))
    .unwrap();

    // The façade's own, each natal chart founded with its panchanga.
    let sdk = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap();
    let place = teistro::quantity::Place::try_from_degrees(27.7172, 85.324, 0.0).unwrap();
    let clock = teistro::UtcOffset::try_from_seconds(20_700).unwrap();
    let natal = sdk
        .chart()
        .readings(
            &births.map(teistro::quantity::JulianDay::<teistro::quantity::Utc>::literal),
            &teistro::ChartRequest::at(place, clock).with_panchanga(),
        )
        .unwrap()
        .value;
    let asked = teistro::SarvatobhadraRequest::from_json(text).unwrap();
    let expected: Vec<_> = natal
        .iter()
        .map(|document| sdk.chart().sarvatobhadra(document, &asked).unwrap().value)
        .collect();
    let canonical: serde_json::Value =
        serde_json::from_str(&teistro_core::envelope::canonical_json(&expected)).unwrap();
    assert_eq!(crossed, canonical);

    // Spelled as the section says: a chart's readings, an instant each.
    let keys = |value: &serde_json::Value| {
        let mut keys: Vec<String> = value.as_object().unwrap().keys().cloned().collect();
        keys.sort();
        keys
    };
    assert_eq!(crossed.as_array().unwrap().len(), 2);
    assert_eq!(crossed[0].as_array().unwrap().len(), 2);
    let one = &crossed[0][0];
    assert_eq!(
        keys(one),
        ["grahas", "maleficPoints", "native", "points", "rules"]
    );
    assert_eq!(keys(&one["rules"]), ["corner", "front", "sight"]);
    assert_eq!(
        keys(&one["native"]),
        ["nakshatra", "name", "rashi", "tithi", "vara"]
    );
    assert_eq!(keys(&one["native"]["name"]), ["letter", "vowel"]);
    assert_eq!(one["grahas"].as_array().unwrap().len(), 9);
    assert_eq!(
        keys(&one["grahas"][0]),
        [
            "cells", "graha", "joinedBy", "lines", "motion", "nature", "place", "points", "waning"
        ]
    );
    assert_eq!(one["grahas"][0]["graha"], "SUN");
    assert_eq!(
        keys(&one["grahas"][0]["place"]),
        ["nakshatra", "pada", "star"]
    );
    assert_eq!(keys(&one["points"][0]), ["benefics", "malefics", "point"]);

    // None asked is an empty section.
    assert_eq!(section(&base), "");

    // A refusal names the field under the record.
    let bad = CString::new(r#"{"instants":[]}"#).unwrap();
    let refused = chart_blob(
        &ctx,
        &TsChartRequest {
            sarvatobhadra_json: bad.as_ptr(),
            ..base
        },
    );
    assert_eq!(refused, Err(Status::InvalidArg));
    assert_eq!(
        ctx.last_error().2.as_deref(),
        Some("sarvatobhadra.instants")
    );
}

/// A chart request's `tithi_pravesha_json` finds every chart's years
/// through the façade, the section carrying what the façade answers and
/// spelled as its description says; a refusal names the field under
/// `tithiPravesha` (`03-design/tithi-pravesha.md`).
#[test]
fn a_chart_request_answers_the_tithi_praveshas() {
    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    let births = [2_447_995.489_583_333_5, 2_451_545.0];
    let base = chart_request(&births, (27.7172, 85.324), 20_700);
    let text = r#"{"through":3,"rule":"NEAREST_RETURN"}"#;
    let json = CString::new(text).unwrap();
    let section = |asked: &TsChartRequest| {
        let bytes = chart_blob(&ctx, asked)
            .unwrap_or_else(|status| panic!("{status:?}: {:?}", ctx.last_error()));
        let schema = schemas::charts();
        let reader = Reader::parse(&bytes, &schema).unwrap();
        String::from_utf8(reader.bytes("tithi_pravesha").unwrap().to_vec()).unwrap()
    };
    let crossed: serde_json::Value = serde_json::from_str(&section(&TsChartRequest {
        tithi_pravesha_json: json.as_ptr(),
        ..base
    }))
    .unwrap();

    // The façade's own, chart by chart.
    let sdk = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap();
    let place = teistro::quantity::Place::try_from_degrees(27.7172, 85.324, 0.0).unwrap();
    let clock = teistro::UtcOffset::try_from_seconds(20_700).unwrap();
    let natal = sdk
        .chart()
        .readings(
            &births.map(teistro::quantity::JulianDay::<teistro::quantity::Utc>::literal),
            &teistro::ChartRequest::at(place, clock),
        )
        .unwrap()
        .value;
    let expected: Vec<_> = natal
        .iter()
        .map(|document| {
            sdk.chart()
                .tithi_praveshas(document, teistro::TithiRule::NearestReturn, 3)
                .unwrap()
        })
        .collect();
    let canonical: serde_json::Value =
        serde_json::from_str(&teistro_core::envelope::canonical_json(&expected)).unwrap();
    assert_eq!(crossed, canonical);

    // Spelled as the section says: a chart's years, `1` up.
    let charts = crossed.as_array().unwrap();
    assert_eq!(charts.len(), 2);
    let years = charts[0].as_array().unwrap();
    assert_eq!(years.len(), 3);
    let mut keys: Vec<&str> = years[0]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "at",
            "elongationDeg",
            "inSign",
            "picked",
            "rule",
            "solarReturn",
            "year"
        ]
    );
    assert_eq!(years[0]["year"], 1);
    assert_eq!(years[0]["rule"], "NEAREST_RETURN");

    // None asked is an empty section.
    assert_eq!(section(&base), "");

    // A refusal names the field under the record.
    let bad = CString::new(r#"{"through":0}"#).unwrap();
    let refused = chart_blob(
        &ctx,
        &TsChartRequest {
            tithi_pravesha_json: bad.as_ptr(),
            ..base
        },
    );
    assert_eq!(refused, Err(Status::InvalidArg));
    assert_eq!(ctx.last_error().2.as_deref(), Some("tithiPravesha.through"));
}

/// A chart request's `dossier_json` writes every chart's dossier, the
/// section carrying the façade's own text a chart; a refusal names the
/// field under `dossier` (`03-design/dossier.md`).
#[test]
fn a_chart_request_answers_the_dossier() {
    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    let births = [2_447_995.489_583_333_5, 2_451_545.0];
    let base = chart_request(&births, (27.7172, 85.324), 20_700);
    let text = r#"{"sections":["GRAHAS","ASHTAKAVARGA"]}"#;
    let json = CString::new(text).unwrap();
    let section = |asked: &TsChartRequest| {
        let bytes = chart_blob(&ctx, asked)
            .unwrap_or_else(|status| panic!("{status:?}: {:?}", ctx.last_error()));
        let schema = schemas::charts();
        let reader = Reader::parse(&bytes, &schema).unwrap();
        String::from_utf8(reader.bytes("dossier").unwrap().to_vec()).unwrap()
    };
    let crossed: Vec<String> = serde_json::from_str(&section(&TsChartRequest {
        dossier_json: json.as_ptr(),
        masa_pravesha_json: ptr::null(),
        western_configurations_json: ptr::null(),
        ..base
    }))
    .unwrap();

    // The façade's own: the record widens the request with the
    // ashtakavarga, and the clock is the request's.
    let sdk = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap();
    let place = teistro::quantity::Place::try_from_degrees(27.7172, 85.324, 0.0).unwrap();
    let clock = teistro::UtcOffset::try_from_seconds(20_700).unwrap();
    let natal = sdk
        .chart()
        .readings(
            &births.map(teistro::quantity::JulianDay::<teistro::quantity::Utc>::literal),
            &teistro::ChartRequest::at(place, clock).with_ashtakavarga(),
        )
        .unwrap()
        .value;
    let mut options = teistro::dossier::DossierOptions::from_json(
        text,
        &[teistro::RulesSection::KEY, teistro::GocharSection::KEY],
    )
    .unwrap();
    options.utc_offset_seconds = Some(20_700);
    let expected: Vec<String> = natal
        .iter()
        .map(|document| teistro::dossier::dossier(document, &options, &[]).unwrap())
        .collect();
    assert_eq!(crossed, expected);
    assert!(crossed[0].starts_with(&format!(
        "# teistro dossier {}\n",
        teistro::dossier::DOSSIER_FORMAT
    )));
    assert!(crossed[0].contains("== ASHTAKAVARGA ==\n"));

    // None asked is an empty section.
    assert_eq!(section(&base), "");

    // A refusal names the field under the record.
    let bad = CString::new(r#"{"sections":["PLANETS"]}"#).unwrap();
    let refused = chart_blob(
        &ctx,
        &TsChartRequest {
            dossier_json: bad.as_ptr(),
            masa_pravesha_json: ptr::null(),
            western_configurations_json: ptr::null(),
            ..base
        },
    );
    assert_eq!(refused, Err(Status::InvalidArg));
    assert_eq!(ctx.last_error().2.as_deref(), Some("dossier.sections[0]"));
}

fn rashifal_json(ctx: &Ctx, request: &str) -> Result<String, Status> {
    entry_json(teistro_ffi::rashifal::ts_rashifal, ctx, request)
}

/// A week at Kathmandu crosses as the façade reads it, each period as its
/// own JSON with the baseline's twelve scores when asked, and a refusal is
/// named under `rashifal`.
#[test]
fn a_rashifal_crosses_as_the_facade_reads_it() {
    // A context without an ephemeris cannot place the sky.
    let bare = Ctx::defaults();
    let one = r#"{"periods": [{"first": {"year": 2026, "month": 10, "day": 4}, "latitudeDeg": 27.7, "longitudeDeg": 85.3, "utcOffsetSeconds": 20700}]}"#;
    assert_eq!(rashifal_json(&bare, one).unwrap_err(), Status::Capability);
    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    let week = r#"{"first": {"year": 2026, "month": 10, "day": 4},
        "last": {"year": 2026, "month": 10, "day": 10},
        "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1400,
        "utcOffsetSeconds": 20700}"#;
    let request = format!(r#"{{"periods": [{week}], "baseline": "WEEKLY"}}"#);
    let crossed = rashifal_json(&ctx, &request).unwrap();
    let facade = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap();
    let kernel = facade
        .chart()
        .rashifal_answers(&teistro::RashifalBatch::from_json(&request).unwrap())
        .unwrap();
    // The envelope, as research's crosses: the provenance seals the
    // request, so a binding can quote what produced a reading.
    assert_eq!(crossed, teistro_core::envelope::canonical_json(&kernel));
    let read: serde_json::Value = serde_json::from_str(&crossed).unwrap();
    assert!(read["provenance"]["input_hash"].is_string());
    let read = &read["value"];
    let period = &read[0]["period"];
    assert_eq!(period["reference"]["day"], serde_json::json!(7));
    assert_eq!(period["readings"].as_array().map(Vec::len), Some(12));
    assert_eq!(period["transits"].as_array().map(Vec::len), Some(9));
    assert_eq!(read[0]["baseline"].as_array().map(Vec::len), Some(12));
    // No baseline asked, none answered.
    let plain = rashifal_json(&ctx, &format!(r#"{{"periods": [{week}]}}"#)).unwrap();
    let read: serde_json::Value = serde_json::from_str(&plain).unwrap();
    assert_eq!(read["value"][0].get("baseline"), None);

    for (request, field) in [
        (r#"{"periods": []}"#, "rashifal.periods"),
        (
            r#"{"periods": [{"first": {"year": 2026, "month": 10, "day": 4}, "last": {"year": 2026, "month": 10, "day": 3}, "latitudeDeg": 27.7, "longitudeDeg": 85.3, "utcOffsetSeconds": 20700}]}"#,
            "rashifal.periods[0].last",
        ),
        (
            r#"{"periods": [{"first": {"year": 2026, "month": 10, "day": 4}, "latitudeDeg": 95, "longitudeDeg": 85.3, "utcOffsetSeconds": 20700}]}"#,
            "rashifal.periods[0].latitudeDeg",
        ),
        (
            r#"{"periods": [{"first": {"year": 2026, "month": 10, "day": 4}, "latitudeDeg": 27.7, "longitudeDeg": 85.3, "utcOffsetSeconds": 20700, "events": ["MARS", "graha.MARS"]}]}"#,
            "rashifal.periods[0].events",
        ),
        (
            r#"{"periods": [{"first": {"year": 2026, "month": 10, "day": 4}, "latitudeDeg": 27.7, "longitudeDeg": 85.3, "utcOffsetSeconds": 20700}], "baseline": "HOURLY"}"#,
            "rashifal.baseline",
        ),
    ] {
        assert_eq!(
            rashifal_json(&ctx, request).unwrap_err(),
            Status::InvalidArg,
            "{request}"
        );
        assert_eq!(ctx.last_error().2.as_deref(), Some(field), "{request}");
    }
}

fn pakshi_json(ctx: &Ctx, request: &str) -> Result<String, Status> {
    entry_json(teistro_ffi::pakshi::ts_pakshi, ctx, request)
}

/// Days of a native's bird cross as the façade reads them, one entry per
/// day, and a refusal is named under `pakshi` (`03-design/pakshi.md`).
#[test]
fn pakshi_days_cross_as_the_facade_reads_them() {
    let days = r#"{"first": {"year": 1984, "month": 10, "day": 30},
        "last": {"year": 1984, "month": 11, "day": 1},
        "latitudeDeg": 13.0827, "longitudeDeg": 80.2707, "altitudeM": 6,
        "utcOffsetSeconds": 19800,
        "native": {"nakshatra": "nakshatra.UTTARA_ASHADHA", "paksha": "paksha.SHUKLA"}}"#;
    assert_eq!(
        pakshi_json(&Ctx::defaults(), days).unwrap_err(),
        Status::Capability
    );
    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    let crossed = pakshi_json(&ctx, days).unwrap();
    let facade = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap();
    let kernel = facade
        .almanac()
        .pakshi_request(&teistro::PakshiRequest::from_json(days).unwrap())
        .unwrap();
    // The envelope, as research's crosses: the provenance seals the
    // request, so a binding can quote what produced a reading.
    assert_eq!(crossed, teistro_core::envelope::canonical_json(&kernel));
    let read: serde_json::Value = serde_json::from_str(&crossed).unwrap();
    assert!(read["provenance"]["input_hash"].is_string());
    let read = &read["value"];
    assert_eq!(read.as_array().map(Vec::len), Some(3));
    let wednesday = &read[1]["reading"];
    assert_eq!(wednesday["bird"], serde_json::json!("COCK"));
    assert_eq!(wednesday["yamas"].as_array().map(Vec::len), Some(10));
    assert_eq!(
        wednesday["yamas"][1]["activity"],
        serde_json::json!("SLEEPING")
    );
    for (request, field) in [
        (
            r#"{"first": {"year": 1984, "month": 10, "day": 31}, "latitudeDeg": 13, "longitudeDeg": 80, "utcOffsetSeconds": 19800, "native": {"bird": "OWL", "nakshatra": "BHARANI", "paksha": "SHUKLA"}}"#,
            "pakshi.native.bird",
        ),
        (
            r#"{"first": {"year": 1984, "month": 10, "day": 31}, "latitudeDeg": 13, "longitudeDeg": 80, "utcOffsetSeconds": 19800, "native": {"nakshatra": "BHARANI"}}"#,
            "pakshi.native.paksha",
        ),
        (
            r#"{"first": {"year": 1984, "month": 10, "day": 31}, "latitudeDeg": 95, "longitudeDeg": 80, "utcOffsetSeconds": 19800, "native": {"bird": "OWL"}}"#,
            "pakshi.latitudeDeg",
        ),
        (
            r#"{"first": {"year": 1984, "month": 10, "day": 31}, "latitudeDeg": 13, "longitudeDeg": 80, "utcOffsetSeconds": 19800, "native": {"bird": "OWL"}, "rules": {"clock": "SUNDIAL"}}"#,
            "pakshi.rules.clock",
        ),
    ] {
        assert_eq!(
            pakshi_json(&ctx, request).unwrap_err(),
            Status::InvalidArg,
            "{request}"
        );
        assert_eq!(ctx.last_error().2.as_deref(), Some(field), "{request}");
    }
}

/// A study crosses as the façade answers it, its envelope whole so the
/// input hash a study publishes reaches the binding, and a refusal is
/// named under `research` (`03-design/research.md`).
#[test]
fn a_study_crosses_as_the_facade_answers_it() {
    let births: Vec<String> = (0..8)
        .map(|i| {
            format!(
                r#"{{"instant": {}, "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "utcOffsetSeconds": 20700}}"#,
                2_447_000.25 + 977.3 * f64::from(i)
            )
        })
        .collect();
    let study = format!(
        r#"{{"study": "COMPARE", "rules": {{"shipped": ["YOGAS"]}}, "births": [{}],
            "design": {{"groups": [0, 1, 0, 1, 0, 1, 0, 1]}},
            "test": {{"seed": 5, "permutations": 99, "contrast": {{"kind": "CASE_VS_REST", "case": 1}}}}}}"#,
        births.join(", ")
    );
    assert_eq!(
        research_json(&Ctx::defaults(), &study).unwrap_err(),
        Status::Capability
    );
    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    let crossed = research_json(&ctx, &study).unwrap();
    let facade = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap();
    let answer = facade
        .research()
        .request(&teistro::ResearchRequest::from_json(&study).unwrap())
        .unwrap();
    assert_eq!(crossed, teistro_core::envelope::canonical_json(&answer));
    let read: serde_json::Value = serde_json::from_str(&crossed).unwrap();
    // C(8, 4) = 70 labellings, fewer than the 99 asked: walked whole.
    assert_eq!(read["value"]["permutations"], serde_json::json!(70));
    assert_eq!(read["value"]["enumerated"], serde_json::json!(true));
    assert!(read["provenance"]["input_hash"].is_string());
    for (request, field) in [
        (
            study.replace(r#""seed": 5"#, r#""seed": "five""#),
            "research.test.seed",
        ),
        (
            study.replace(r#""study": "COMPARE""#, r#""study": "COUNTS""#),
            "research.test",
        ),
        (
            study.replace("27.7172", "97.7"),
            "research.births[0].latitudeDeg",
        ),
    ] {
        assert_eq!(
            research_json(&ctx, &request).unwrap_err(),
            Status::InvalidArg,
            "{request}"
        );
        assert_eq!(ctx.last_error().2.as_deref(), Some(field), "{request}");
    }
}

fn research_json(ctx: &Ctx, request: &str) -> Result<String, Status> {
    entry_json(teistro_ffi::research::ts_research, ctx, request)
}

/// A chart request's `rectification` record answers the `rectification`
/// section, the façade's own readings around each chart's instant on the
/// request's clock, spelled as the section's description says; none
/// asked is an empty section, and a refusal names the field under
/// `rectification` (`03-design/rectification.md`, step 8).
#[test]
fn a_chart_request_answers_rectification() {
    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    let births = [2_451_779.135_417];
    let base = chart_request(&births, (28.2096, 83.9856), 20_700);
    let text = r#"{"purify":{"minutes":20},"conception":{},"circumstance":{"facts":{"fatherPresent":false}},"baseline":{"uncertaintyMinutes":30,"sex":"MALE"}}"#;
    let json = CString::new(text).unwrap();
    let blob = |asked: &TsChartRequest| chart_blob(&ctx, asked);
    let section = |asked: &TsChartRequest| {
        let bytes =
            blob(asked).unwrap_or_else(|status| panic!("{status:?}: {:?}", ctx.last_error()));
        let schema = schemas::charts();
        let reader = Reader::parse(&bytes, &schema).unwrap();
        String::from_utf8(reader.bytes("rectification").unwrap().to_vec()).unwrap()
    };
    let crossed: serde_json::Value = serde_json::from_str(&section(&TsChartRequest {
        rectification_json: json.as_ptr(),
        ..base
    }))
    .unwrap();

    // The façade's own readings, over the same chart on the same clock.
    let sdk = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap();
    let place = teistro::quantity::Place::try_from_degrees(28.2096, 83.9856, 0.0).unwrap();
    let clock = teistro::UtcOffset::try_from_seconds(20_700).unwrap();
    let natal = sdk
        .chart()
        .readings(
            &births.map(teistro::quantity::JulianDay::<teistro::quantity::Utc>::literal),
            &teistro::ChartRequest::at(place, clock),
        )
        .unwrap()
        .value;
    let asked = teistro::RectificationRequest::from_json(text).unwrap();
    let expected: Vec<teistro::Rectification> = natal
        .iter()
        .map(|document| sdk.chart().rectification(document, clock, &asked).unwrap())
        .collect();
    let canonical: serde_json::Value =
        serde_json::from_str(&teistro_core::envelope::canonical_json(&expected)).unwrap();
    assert_eq!(crossed, canonical);

    // Spelled as the section says, member for member.
    let keys = |value: &serde_json::Value| {
        let mut keys: Vec<String> = value.as_object().unwrap().keys().cloned().collect();
        keys.sort();
        keys
    };
    let one = &crossed[0];
    assert_eq!(
        keys(one),
        ["baseline", "circumstance", "conception", "purified"]
    );
    assert_eq!(
        keys(&one["purified"]),
        ["edges", "grid", "intervals", "removed"]
    );
    assert_eq!(
        keys(&one["conception"]),
        ["birth", "moon", "nisheka", "pranapadaHouse"]
    );
    assert_eq!(
        keys(&one["circumstance"]),
        [
            "attending",
            "father",
            "lamp",
            "presentation",
            "sky",
            "weights"
        ]
    );
    assert_eq!(
        keys(&one["baseline"]),
        [
            "candidates",
            "concentration",
            "eventsHeldOut",
            "eventsUsed",
            "holdOut",
            "intervalWidthMinutes",
            "intervals",
            "resolutionMinutes",
            "stages",
            "suggested",
            "sunrise",
            "window"
        ]
    );

    // None asked is an empty section, and a refusal names its field.
    assert_eq!(section(&base), "");
    let refused = CString::new(r#"{"purify":{"minutes":0}}"#).unwrap();
    assert!(
        blob(&TsChartRequest {
            rectification_json: refused.as_ptr(),
            ..base
        })
        .is_err()
    );
    let (_, _, field, _, _) = ctx.last_error();
    assert_eq!(field.as_deref(), Some("rectification.purify.minutes"));
}

/// The Black Moon Lilith crosses in the `lilith` section, one row a chart
/// in `grahas`'s columns and each bit-identical to the façade's own: none
/// when the field is zero, which is every caller that wrote it as
/// reserved, and a value no member has refused by the field's name
/// (`03-design/lilith.md`).
#[test]
fn a_chart_request_places_the_lilith_it_names() {
    use teistro_ffi::chart::TsLilith;
    let ctx = Ctx::with_ephemeris(
        0,
        TsEphemeris::Builtin,
        Some("western-tropical-default"),
        None,
        None,
    )
    .unwrap();
    let instants = [2_393_783.95, 2_451_545.0];
    let base = chart_request(&instants, (51.501, -0.142), 0);
    let schema = schemas::charts();
    let sdk = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .profile("western-tropical-default")
        .build()
        .unwrap();
    let place = teistro::quantity::Place::try_from_degrees(51.501, -0.142, 0.0).unwrap();
    let jds: Vec<_> = instants
        .iter()
        .map(|&jd| teistro::quantity::JulianDay::<teistro::quantity::Utc>::literal(jd))
        .collect();

    let none = chart_blob(&ctx, &base).unwrap();
    let reader = Reader::parse(&none, &schema).unwrap();
    assert_eq!(reader.column("lilith", "apogee").unwrap().len(), 0);

    for (asked, apogee) in [
        (TsLilith::Mean, teistro::Apogee::Mean),
        (TsLilith::Osculating, teistro::Apogee::Osculating),
    ] {
        let bytes = chart_blob(
            &ctx,
            &TsChartRequest {
                lilith: asked as u16,
                ..base
            },
        )
        .unwrap_or_else(|status| panic!("{status:?}: {:?}", ctx.last_error()));
        let reader = Reader::parse(&bytes, &schema).unwrap();
        let request =
            teistro::ChartRequest::at(place, teistro::UtcOffset::try_from_seconds(0).unwrap())
                .with_lilith(apogee);
        let expected: Vec<teistro::LilithPosition> = sdk
            .chart()
            .readings(&jds, &request)
            .unwrap()
            .value
            .iter()
            .map(|document| document.foundation.lilith.expect("asked for"))
            .collect();
        let bits = |name: &str| -> Vec<u64> {
            reader
                .column("lilith", name)
                .unwrap()
                .into_iter()
                .map(|cell| cell.as_f64().to_bits())
                .collect()
        };
        let ints = |name: &str| -> Vec<i64> {
            reader
                .column("lilith", name)
                .unwrap()
                .into_iter()
                .map(ScalarValue::as_i64)
                .collect()
        };
        assert_eq!(ints("apogee"), vec![i64::from(asked as u16); 2]);
        let of = |read: fn(&teistro::LilithPosition) -> f64| -> Vec<u64> {
            expected.iter().map(|l| read(l).to_bits()).collect()
        };
        assert_eq!(bits("longitude_deg"), of(|l| l.longitude_deg));
        assert_eq!(bits("tropical_deg"), of(|l| l.tropical_deg));
        assert_eq!(bits("latitude_deg"), of(|l| l.latitude_deg));
        assert_eq!(bits("distance_au"), of(|l| l.distance_au));
        assert_eq!(bits("speed_deg_per_day"), of(|l| l.speed_deg_per_day));
        assert_eq!(
            ints("house_bhava"),
            expected
                .iter()
                .map(|l| i64::from(l.house.bhava))
                .collect::<Vec<_>>()
        );
        // The nine are what they were without it, to the bit.
        let plain = Reader::parse(&none, &schema).unwrap();
        assert_eq!(
            reader.column("grahas", "longitude_deg").unwrap(),
            plain.column("grahas", "longitude_deg").unwrap()
        );
    }

    let refused = TsChartRequest { lilith: 3, ..base };
    let mut out = TsBlob::empty();
    // SAFETY: a valid context and request, and an empty blob to fill.
    let status = unsafe { ts_chart_found(ctx.handle, &raw const refused, &raw mut out) };
    assert_eq!(status, Status::InvalidArg);
    assert_eq!(ctx.last_error().2.as_deref(), Some("lilith"));
}

/// The sthira karakas and the karaka bhavas cross as the document holds
/// them, ten and seven a chart that asked for the Jaimini reading and none
/// for a chart that did not (`03-design/jaimini-significators.md` §7).
#[test]
fn a_chart_request_carries_its_fixed_karakas() {
    use teistro_ffi::chart::{TsChosenBy, TsSignification};
    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    let instants = [2_451_545.0, 2_460_482.5];
    let base = chart_request(&instants, (27.7172, 85.324), 20_700);
    let schema = schemas::charts();

    let none = chart_blob(&ctx, &base).unwrap();
    let reader = Reader::parse(&none, &schema).unwrap();
    assert_eq!(
        reader
            .column("jaimini_sthira_karakas", "graha")
            .unwrap()
            .len(),
        0
    );
    assert_eq!(
        reader
            .column("jaimini_karaka_bhavas", "graha")
            .unwrap()
            .len(),
        0
    );

    let bytes = chart_blob(
        &ctx,
        &TsChartRequest {
            sections: teistro_ffi::chart::TS_CHART_JAIMINI,
            ..base
        },
    )
    .unwrap_or_else(|status| panic!("{status:?}: {:?}", ctx.last_error()));
    let reader = Reader::parse(&bytes, &schema).unwrap();
    let sdk = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap();
    let place = teistro::quantity::Place::try_from_degrees(27.7172, 85.324, 0.0).unwrap();
    let jds: Vec<_> = instants
        .iter()
        .map(|&jd| teistro::quantity::JulianDay::<teistro::quantity::Utc>::literal(jd))
        .collect();
    let request =
        teistro::ChartRequest::at(place, teistro::UtcOffset::try_from_seconds(20_700).unwrap())
            .with_jaimini();
    let readings: Vec<_> = sdk
        .chart()
        .readings(&jds, &request)
        .unwrap()
        .value
        .into_iter()
        .map(|document| document.jaimini.expect("asked for"))
        .collect();
    let ints = |section: &str, name: &str| -> Vec<i64> {
        reader
            .column(section, name)
            .unwrap()
            .into_iter()
            .map(ScalarValue::as_i64)
            .collect()
    };
    let sthira: Vec<_> = readings.iter().flat_map(|r| &r.sthira_karakas).collect();
    assert_eq!(sthira.len(), 20, "ten a chart");
    let section = "jaimini_sthira_karakas";
    assert_eq!(
        ints(section, "signification"),
        sthira
            .iter()
            .map(|k| i64::from(TsSignification::from(k.signification) as u16))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        ints(section, "candidates"),
        sthira
            .iter()
            .map(|k| {
                k.candidates
                    .iter()
                    .fold(0, |bits, g| bits | (1_i64 << g.id()))
            })
            .collect::<Vec<_>>()
    );
    assert_eq!(
        ints(section, "graha"),
        sthira
            .iter()
            .map(|k| i64::from(k.graha.id()))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        ints(section, "chosen_by"),
        sthira
            .iter()
            .map(|k| i64::from(TsChosenBy::from(k.chosen_by) as u8))
            .collect::<Vec<_>>()
    );
    // The father's karaka is the Sun or Venus, as the verse pairs them.
    let father = (1_i64 << teistro::catalogue::Graha::Sun.id())
        | (1_i64 << teistro::catalogue::Graha::Venus.id());
    assert_eq!(ints(section, "candidates")[0], father);

    let bhavas: Vec<_> = readings.iter().flat_map(|r| &r.karaka_bhavas).collect();
    assert_eq!(bhavas.len(), 14, "seven a chart");
    let section = "jaimini_karaka_bhavas";
    assert_eq!(
        ints(section, "graha"),
        bhavas
            .iter()
            .map(|b| i64::from(b.graha.id()))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        ints(section, "house"),
        bhavas
            .iter()
            .map(|b| i64::from(b.house.get()))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        ints(section, "signification"),
        bhavas
            .iter()
            .map(|b| i64::from(TsSignification::from(b.signification) as u16))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        ints(section, "sign"),
        bhavas
            .iter()
            .map(|b| i64::from(b.sign.id()))
            .collect::<Vec<_>>()
    );
}

fn disagreements_json(ctx: &Ctx, other: *const TsContext, request: &str) -> Result<String, Status> {
    let request = CString::new(request).unwrap();
    let mut json = TsString::empty();
    // SAFETY: a live context, a live or null other, a NUL-terminated
    // request and a valid slot.
    let status = unsafe {
        teistro_ffi::panchanga::ts_almanac_disagreements(
            ctx.handle,
            other,
            request.as_ptr(),
            &raw mut json,
        )
    };
    if status == Status::Ok {
        Ok(owned(json))
    } else {
        // SAFETY: the empty descriptor a refusal leaves.
        unsafe { ts_string_free(&raw mut json) };
        Err(status)
    }
}

/// Two contexts' reckonings of a month cross as the façade compares them,
/// written in full; a null second context and a request that compares
/// nothing are refused by name (`03-design/setup-disagreements.md` §5).
#[test]
fn two_reckonings_compare_as_the_facade_compares_them() {
    let month = r#"{"first": {"year": 2025, "month": 11, "day": 1},
        "last": {"year": 2025, "month": 11, "day": 30},
        "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1400,
        "utcOffsetSeconds": 20700, "festivals": {"rules": "NEPAL"}}"#;
    let official = Ctx::with_ephemeris(
        0,
        TsEphemeris::SuryaSiddhanta,
        Some("nepali-committee"),
        None,
        None,
    )
    .unwrap();
    let modern =
        Ctx::with_ephemeris(0, TsEphemeris::Builtin, Some("nepali-drik"), None, None).unwrap();
    let crossed: serde_json::Value =
        serde_json::from_str(&disagreements_json(&official, modern.handle, month).unwrap())
            .unwrap();

    let facade = |profile: &str, ephemeris| {
        teistro::Context::builder()
            .profile(profile)
            .ephemeris([ephemeris])
            .build()
            .unwrap()
    };
    let kernel = facade("nepali-committee", teistro::Ephemeris::SuryaSiddhanta)
        .almanac()
        .disagreements_request(
            &facade("nepali-drik", teistro::Ephemeris::Builtin),
            &teistro::DisagreementRequest::from_json(month).unwrap(),
        )
        .unwrap();
    assert_eq!(
        crossed,
        serde_json::from_str::<serde_json::Value>(&teistro_core::envelope::canonical_json(&kernel))
            .unwrap()
    );
    assert_ne!(
        crossed["days"]["value"]["days"],
        serde_json::json!([]),
        "the two reckonings disagree on some day"
    );
    assert_eq!(crossed["days"]["value"]["otherProfile"], "nepali-drik");

    assert_eq!(
        disagreements_json(&official, ptr::null(), month).unwrap_err(),
        Status::InvalidArg
    );
    assert_eq!(official.last_error().2.as_deref(), Some("other"));
    let nothing = r#"{"first": {"year": 2025, "month": 11, "day": 1},
        "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "utcOffsetSeconds": 20700, "days": false}"#;
    assert_eq!(
        disagreements_json(&official, modern.handle, nothing).unwrap_err(),
        Status::InvalidArg
    );
    assert_eq!(
        official.last_error().2.as_deref(),
        Some("disagreements.days")
    );
}

fn sankalpa_json(ctx: &Ctx, request: &str) -> Result<String, Status> {
    let request = CString::new(request).unwrap();
    let mut json = TsString::empty();
    // SAFETY: a live context, a NUL-terminated request and a valid slot.
    let status = unsafe {
        teistro_ffi::panchanga::ts_almanac_sankalpa(ctx.handle, request.as_ptr(), &raw mut json)
    };
    if status == Status::Ok {
        Ok(owned(json))
    } else {
        // SAFETY: the empty descriptor a refusal leaves.
        unsafe { ts_string_free(&raw mut json) };
        Err(status)
    }
}

/// A sankalpa crosses as the façade answers it, written in full, and a
/// place out of range is refused by name (`03-design/sankalpa.md`).
#[test]
fn a_sankalpa_crosses_as_the_facade_answers_it() {
    let morning = r#"{"at": 2461055.59375, "latitudeDeg": 27.7172, "longitudeDeg": 85.324,
        "altitudeM": 1400, "utcOffsetSeconds": 20700, "ayana": "TROPICAL"}"#;
    let ctx =
        Ctx::with_ephemeris(0, TsEphemeris::Builtin, Some("nepali-drik"), None, None).unwrap();
    let crossed: serde_json::Value =
        serde_json::from_str(&sankalpa_json(&ctx, morning).unwrap()).unwrap();
    let kernel = teistro::Context::builder()
        .profile("nepali-drik")
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap()
        .almanac()
        .sankalpa_request(&teistro::SankalpaRequest::from_json(morning).unwrap())
        .unwrap();
    assert_eq!(
        crossed,
        serde_json::from_str::<serde_json::Value>(&teistro_core::envelope::canonical_json(&kernel))
            .unwrap()
    );
    assert_eq!(crossed["value"]["ayanaReckoning"], "TROPICAL");
    assert_eq!(crossed["value"]["sun"], "rashi.CAPRICORN");

    let nowhere = r#"{"at": 2461055.59375, "latitudeDeg": 97, "longitudeDeg": 85.324,
        "utcOffsetSeconds": 20700}"#;
    assert_eq!(
        sankalpa_json(&ctx, nowhere).unwrap_err(),
        Status::InvalidArg
    );
    assert_eq!(ctx.last_error().2.as_deref(), Some("sankalpa.latitudeDeg"));
}

/// Claims cross as the façade judges them, sealed, and a refusal is named
/// under `claims` (`03-design/lexicon.md` §3).
#[test]
fn claims_cross_as_the_facade_judges_them() {
    let asked = r#"{"text": "The Sun is in Capricorn. Is it Ekadashi?", "at": 2461055.59375,
        "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1400, "utcOffsetSeconds": 20700}"#;
    let ctx =
        Ctx::with_ephemeris(0, TsEphemeris::Builtin, Some("nepali-drik"), None, None).unwrap();
    let call = |request: &str| -> Result<String, Status> {
        let request = CString::new(request).unwrap();
        let mut json = TsString::empty();
        // SAFETY: a live context, a NUL-terminated request and a valid slot.
        let status = unsafe {
            teistro_ffi::verify::ts_verify_claims(ctx.handle, request.as_ptr(), &raw mut json)
        };
        if status == Status::Ok {
            Ok(owned(json))
        } else {
            // SAFETY: the empty descriptor a refusal leaves.
            unsafe { ts_string_free(&raw mut json) };
            Err(status)
        }
    };
    let crossed: serde_json::Value = serde_json::from_str(&call(asked).unwrap()).unwrap();
    let kernel = teistro::Context::builder()
        .profile("nepali-drik")
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap()
        .verify()
        .claims(&teistro::verify::ClaimsRequest::from_json(asked).unwrap())
        .unwrap();
    assert_eq!(
        crossed,
        serde_json::from_str::<serde_json::Value>(&teistro_core::envelope::canonical_json(&kernel))
            .unwrap()
    );
    assert_eq!(crossed["value"]["claims"][0]["verdict"], "HELD");
    assert_eq!(crossed["value"]["claims"][1]["reason"], "QUESTION");

    let unread = r#"{"text": "x", "at": 2461055.59375, "latitudeDeg": 27.7172,
        "longitudeDeg": 85.324, "utcOffsetSeconds": 20700, "clock": 1}"#;
    assert_eq!(call(unread).unwrap_err(), Status::InvalidArg);
    assert_eq!(ctx.last_error().2.as_deref(), Some("claims.clock"));
}

/// A receipt issued across the boundary is the façade's, and checked
/// across it holds; a receipt of a record this build lacks and a receipt
/// in another format are refused by name
/// (`03-design/receipts-and-datasets.md` §4).
#[test]
fn a_receipt_crosses_and_holds() {
    let ctx =
        Ctx::with_ephemeris(0, TsEphemeris::Builtin, Some("nepali-drik"), None, None).unwrap();
    let call = |entry: JsonEntry, request: &str| -> Result<serde_json::Value, Status> {
        let request = CString::new(request).unwrap();
        let mut json = TsString::empty();
        // SAFETY: a live context, a NUL-terminated request and a valid slot.
        let status = unsafe { entry(ctx.handle, request.as_ptr(), &raw mut json) };
        if status == Status::Ok {
            Ok(serde_json::from_str(&owned(json)).unwrap())
        } else {
            // SAFETY: the empty descriptor a refusal leaves.
            unsafe { ts_string_free(&raw mut json) };
            Err(status)
        }
    };
    let asked = r#"{"record": "almanac.sankalpa", "request": {"at": 2461055.59375,
        "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "utcOffsetSeconds": 20700}}"#;
    let issued = call(teistro_ffi::verify::ts_verify_issue, asked).unwrap();
    let kernel = teistro::Context::builder()
        .profile("nepali-drik")
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap()
        .verify()
        .issue(&teistro::verify::IssueRequest::from_json(asked).unwrap())
        .unwrap();
    assert_eq!(
        issued,
        serde_json::from_str::<serde_json::Value>(&teistro_core::envelope::canonical_json(&kernel))
            .unwrap()
    );
    let receipt = issued["receipt"].to_string();
    let check = call(teistro_ffi::verify::ts_verify_receipt, &receipt).unwrap();
    assert_eq!(check["verdict"], "HELD", "{check}");

    let lacking = r#"{"record": "almanac.nothing", "request": {}}"#;
    assert_eq!(
        call(teistro_ffi::verify::ts_verify_issue, lacking).unwrap_err(),
        Status::Unsupported
    );
    assert_eq!(ctx.last_error().2.as_deref(), Some("issue.record"));
    let other = receipt.replace("teistro.receipt/1", "teistro.receipt/2");
    assert_eq!(
        call(teistro_ffi::verify::ts_verify_receipt, &other).unwrap_err(),
        Status::SchemaVersion
    );
    assert_eq!(ctx.last_error().2.as_deref(), Some("receipt.format"));
}

/// A Tibetan year's names cross as the calendar gives them, written in
/// full, and a year before the first rabjung is refused by name.
#[test]
fn a_tibetan_year_crosses_with_its_names() {
    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    let mut json = TsString::empty();
    // SAFETY: a live context and a valid slot.
    let status =
        unsafe { teistro_ffi::calendar::ts_calendar_tibetan_year(ctx.handle, 2026, &raw mut json) };
    assert_eq!(status, Status::Ok);
    let crossed: serde_json::Value = serde_json::from_str(&owned(json)).unwrap();
    assert_eq!(
        crossed,
        serde_json::json!({"year": 2026, "rabjung": 17, "yearInRabjung": 40,
            "samvatsara": "samvatsara.PARABHAVA", "element": "tibetan_element.FIRE",
            "gender": "gender.MALE", "animal": "tibetan_animal.HORSE"})
    );
    let mut refused = TsString::empty();
    // SAFETY: as above.
    let status = unsafe {
        teistro_ffi::calendar::ts_calendar_tibetan_year(ctx.handle, 1026, &raw mut refused)
    };
    assert_eq!(status, Status::OutOfRange);
    assert_eq!(ctx.last_error().2.as_deref(), Some("year"));
    // SAFETY: the empty descriptor a refusal leaves.
    unsafe { ts_string_free(&raw mut refused) };
}

/// The vector the façade's suite and every binding pin
/// (`crates/sdk/tests/signed_pack.rs`): a set, its publisher's key made
/// from a fixed seed, and that key's signature over the exact bytes.
const SIGNED_SET: &str = r#"{"format":"teistro.published/1","publisher":"a patro printed in Nepal","id":"np-2083","version":3,"entries":[{"action":"SET","rule":"GHATASTHAPANA","day":{"calendar":"GREGORIAN","year":2026,"month":10,"day":11},"source":"p. 41"}]}"#;
const SIGNED_KEY: &str = "ea4a6c63e29c520abef5507b132ec5f9954776aebebe7b92421eea691446d22c";
const SIGNED_SIGNATURE: &str = "cae87f1a99d4869d5ba41086cd6ceba8cdb035fd11225f53e09882e98423e21332fb40c9ad564380fb9abcdf4c21cb2726f80fb692511b9593f0f9e60fbe320e";

fn bytes_of(hex: &str) -> Vec<u8> {
    (0..hex.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap())
        .collect()
}

fn verified(ctx: &Ctx, pack: &[u8], signature: &[u8], at_least: u32) -> Result<String, Status> {
    let key = bytes_of(SIGNED_KEY);
    let mut out = TsString::empty();
    // SAFETY: a live context, readable byte ranges and a writable slot.
    let status = unsafe {
        teistro_ffi::published::ts_published_verify(
            ctx.handle,
            pack.as_ptr(),
            pack.len(),
            signature.as_ptr(),
            signature.len(),
            key.as_ptr(),
            key.len(),
            at_least,
            &raw mut out,
        )
    };
    if status == Status::Ok {
        Ok(owned(out))
    } else {
        // SAFETY: the empty descriptor a refusal leaves.
        unsafe { ts_string_free(&raw mut out) };
        Err(status)
    }
}

/// A signed pack crosses as the set it covers, written as the façade
/// writes it; a tampered byte is refused on `signature`, and a version
/// under the newest applied on `version` (`published-overrides.md` §5).
#[cfg(feature = "signed-packs")]
#[test]
fn a_signed_pack_crosses_as_its_set_and_a_tampered_one_is_refused() {
    let ctx = Ctx::defaults();
    let signature = bytes_of(SIGNED_SIGNATURE);
    let crossed = verified(&ctx, SIGNED_SET.as_bytes(), &signature, 3).unwrap();
    let kernel = teistro::festival::PublishedSet::from_json(SIGNED_SET).unwrap();
    assert_eq!(crossed, teistro_core::envelope::canonical_json(&kernel));
    let tampered = SIGNED_SET.replace(r#""day":11"#, r#""day":12"#);
    assert_eq!(
        verified(&ctx, tampered.as_bytes(), &signature, 0),
        Err(Status::InvalidArg)
    );
    assert_eq!(ctx.last_error().2.as_deref(), Some("signature"));
    assert_eq!(
        verified(&ctx, SIGNED_SET.as_bytes(), &signature, 4),
        Err(Status::InvalidArg)
    );
    assert_eq!(ctx.last_error().2.as_deref(), Some("version"));
}

/// A build without signed packs refuses the call as `CAPABILITY`.
#[cfg(not(feature = "signed-packs"))]
#[test]
fn a_signed_pack_is_refused_without_its_feature() {
    let ctx = Ctx::defaults();
    let signature = bytes_of(SIGNED_SIGNATURE);
    assert_eq!(
        verified(&ctx, SIGNED_SET.as_bytes(), &signature, 0),
        Err(Status::Capability)
    );
}

fn published_reasons_of(
    ctx: &Ctx,
    other: *const TsContext,
    request: &str,
) -> Result<String, Status> {
    let request = CString::new(request).unwrap();
    let mut out = TsString::empty();
    // SAFETY: live contexts (or null), a NUL-terminated request and a
    // valid slot.
    let status = unsafe {
        teistro_ffi::panchanga::ts_almanac_published_reasons(
            ctx.handle,
            other,
            request.as_ptr(),
            &raw mut out,
        )
    };
    if status == Status::Ok {
        Ok(owned(out))
    } else {
        // SAFETY: the empty descriptor a refusal leaves.
        unsafe { ts_string_free(&raw mut out) };
        Err(status)
    }
}

/// Why a published day differs crosses as the façade answers it: with no
/// other sky, with the context itself named as the other (no other sky),
/// and with the committee's sky tried beside the modern one; a request
/// the reader refuses is refused by name.
#[test]
fn why_a_published_day_differs_crosses_as_the_facade_answers_it() {
    // Navaratra's first day of 2026 published a day after the rule's
    // 11 October, which no change tried gives.
    let request = r#"{"first": {"year": 2026, "month": 10, "day": 1},
        "last": {"year": 2026, "month": 10, "day": 20},
        "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1400, "utcOffsetSeconds": 20700,
        "festivals": {"rules": "NEPAL", "published": [{"format": "teistro.published/1",
            "publisher": "a patro printed in Nepal", "id": "np", "version": 1,
            "entries": [{"action": "SET", "rule": "NAVARATRA_ARAMBHA",
                "day": {"calendar": "GREGORIAN", "year": 2026, "month": 10, "day": 12}, "source": "p. 1"}]}]}}"#;
    let modern =
        Ctx::with_ephemeris(0, TsEphemeris::Builtin, Some("nepali-drik"), None, None).unwrap();
    let committee = Ctx::with_ephemeris(
        0,
        TsEphemeris::SuryaSiddhanta,
        Some("nepali-committee"),
        None,
        None,
    )
    .unwrap();
    let asked = teistro::PublishedReasonsRequest::from_json(request).unwrap();
    // SAFETY: both handles are live for the test.
    let (sky, beside_sky) = unsafe { (&*modern.handle, &*committee.handle) };
    let kernel = |skies: &[&teistro::Context]| {
        teistro_core::envelope::canonical_json(
            &sky.sdk()
                .almanac()
                .published_reasons_request(skies, &asked)
                .unwrap(),
        )
    };
    let alone = published_reasons_of(&modern, ptr::null(), request).unwrap();
    assert_eq!(alone, kernel(&[]));
    assert_eq!(
        published_reasons_of(&modern, modern.handle, request).unwrap(),
        alone
    );
    let beside = published_reasons_of(&modern, committee.handle, request).unwrap();
    assert_eq!(beside, kernel(&[beside_sky.sdk()]));
    let reasons = |answer: &str| {
        let answer: serde_json::Value = serde_json::from_str(answer).unwrap();
        answer["value"]["reasons"].as_array().unwrap().clone()
    };
    let [alone] = <[_; 1]>::try_from(reasons(&alone)).unwrap();
    let [beside] = <[_; 1]>::try_from(reasons(&beside)).unwrap();
    assert_eq!(alone["computed"]["day"], 11);
    // The committee's sky is tried first, before each pack's rule.
    let count = |reason: &serde_json::Value| reason["tried"].as_array().map(Vec::len);
    assert_eq!(count(&beside), count(&alone).map(|n| n + 1));
    assert_eq!(beside["tried"][0]["change"]["profile"], "nepali-committee");
    let stray = request.replace("\"latitudeDeg\": 27.7172", "\"latitudeDeg\": 95");
    assert_eq!(
        published_reasons_of(&modern, ptr::null(), &stray),
        Err(Status::InvalidArg)
    );
    assert_eq!(
        modern.last_error().2.as_deref(),
        Some("publishedReasons.latitudeDeg")
    );
}

/// A digest crosses as the façade writes it; a request it cannot keep is
/// refused and names the field.
#[test]
fn a_digest_crosses_byte_for_byte_and_refuses_by_field() {
    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    let call = |request: &str| {
        let request = CString::new(request).unwrap();
        let mut blob = TsBlob::empty();
        // SAFETY: a live context, a NUL-terminated request and a valid slot.
        let status = unsafe {
            teistro_ffi::panchanga::ts_almanac_digest(ctx.handle, request.as_ptr(), &raw mut blob)
        };
        let bytes = if status == Status::Ok {
            // SAFETY: the library wrote `len` bytes.
            unsafe { core::slice::from_raw_parts(blob.data, blob.len) }.to_vec()
        } else {
            Vec::new()
        };
        // SAFETY: a descriptor the library wrote, or the empty one.
        unsafe { ts_blob_free(&raw mut blob) };
        (status, bytes)
    };
    let week = r#"{"first": {"year": 2025, "month": 10, "day": 1}, "days": 7, "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "utcOffsetSeconds": 20700}"#;
    let (status, bytes) = call(week);
    assert_eq!(status, Status::Ok);
    let expected = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap()
        .almanac()
        .digest(&teistro::DigestRequest::from_json(week).unwrap())
        .unwrap();
    assert_eq!(bytes, expected.value);
    let (status, bytes) = call(&week.replace("\"days\": 7", "\"days\": 0"));
    assert_eq!(status, Status::OutOfRange);
    assert_eq!(bytes, [] as [u8; 0]);
    assert_eq!(ctx.last_error().2.as_deref(), Some("days"));
}

fn festival_calendar_text(ctx: &Ctx, request: &str) -> Result<String, Status> {
    let request = CString::new(request).unwrap();
    let mut text = TsString::empty();
    // SAFETY: a live context, a NUL-terminated request and a valid slot.
    let status = unsafe {
        teistro_ffi::panchanga::ts_almanac_festival_calendar(
            ctx.handle,
            request.as_ptr(),
            &raw mut text,
        )
    };
    if status == Status::Ok {
        Ok(owned(text))
    } else {
        // SAFETY: the empty descriptor a refusal leaves.
        unsafe { ts_string_free(&raw mut text) };
        Err(status)
    }
}

/// A feed crosses as the façade writes it, byte for byte; a request
/// without its stamp, or a range beyond a year and a day, is refused by
/// name (`03-design/icalendar.md` §4).
#[test]
fn a_festival_feed_crosses_as_the_facade_writes_it() {
    let season = r#"{"first": {"year": 2025, "month": 9, "day": 20},
        "last": {"year": 2025, "month": 11, "day": 10},
        "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1400,
        "utcOffsetSeconds": 20700, "festivals": {"rules": "NEPAL_PANCHANGA"}, "stampUnixSeconds": 1767225600}"#;
    let official = Ctx::with_ephemeris(
        0,
        TsEphemeris::SuryaSiddhanta,
        Some("nepali-committee"),
        None,
        None,
    )
    .unwrap();
    let crossed = festival_calendar_text(&official, season).unwrap();
    let kernel = teistro::Context::builder()
        .profile("nepali-committee")
        .ephemeris([teistro::Ephemeris::SuryaSiddhanta])
        .build()
        .unwrap()
        .almanac()
        .festival_calendar_request(&teistro::FestivalCalendarRequest::from_json(season).unwrap())
        .unwrap();
    assert_eq!(crossed, kernel.value);
    assert!(crossed.contains("SUMMARY:Vijaya Dashami\r\n"));

    let stampless = season.replace(r#", "stampUnixSeconds": 1767225600"#, "");
    assert_eq!(
        festival_calendar_text(&official, &stampless).unwrap_err(),
        Status::InvalidArg
    );
    assert_eq!(official.last_error().2.as_deref(), Some("festivalCalendar"));
    let years = season.replace(
        r#""year": 2025, "month": 11"#,
        r#""year": 2027, "month": 11"#,
    );
    assert_eq!(
        festival_calendar_text(&official, &years).unwrap_err(),
        Status::OutOfRange
    );
}

fn festival_pack_json(ctx: &Ctx, request: &str) -> Result<String, Status> {
    let request = CString::new(request).unwrap();
    let mut json = TsString::empty();
    // SAFETY: a live context, a NUL-terminated request and a valid slot.
    let status = unsafe {
        teistro_ffi::panchanga::ts_almanac_festival_pack(
            ctx.handle,
            request.as_ptr(),
            &raw mut json,
        )
    };
    if status == Status::Ok {
        Ok(owned(json))
    } else {
        // SAFETY: the empty descriptor a refusal leaves.
        unsafe { ts_string_free(&raw mut json) };
        Err(status)
    }
}

#[test]
fn a_festival_pack_lists_its_rules_and_refuses_an_unknown_name() {
    let ctx = Ctx::defaults();
    let listing = festival_pack_json(&ctx, r#"{"pack": "INDIA_CENTRAL"}"#).unwrap();
    let listing: serde_json::Value = serde_json::from_str(&listing).unwrap();
    assert_eq!(listing["pack"], "INDIA_CENTRAL");
    let rows = listing["rules"].as_array().unwrap();
    let eid = rows.iter().find(|row| row["key"] == "EID_AL_FITR").unwrap();
    assert_eq!(eid["subjectTo"], "MOON_SIGHTING");
    assert_eq!(
        festival_pack_json(&ctx, r#"{"pack": "NO_SUCH_PACK"}"#).unwrap_err(),
        Status::InvalidArg
    );
}

fn ashauch_json(ctx: &Ctx, request: &str) -> Result<String, Status> {
    let request = CString::new(request).unwrap();
    let mut json = TsString::empty();
    // SAFETY: a live context, a NUL-terminated request and a valid slot.
    let status = unsafe {
        teistro_ffi::panchanga::ts_almanac_ashauch(ctx.handle, request.as_ptr(), &raw mut json)
    };
    if status == Status::Ok {
        Ok(owned(json))
    } else {
        // SAFETY: the empty descriptor a refusal leaves.
        unsafe { ts_string_free(&raw mut json) };
        Err(status)
    }
}

fn first_year_json(ctx: &Ctx, request: &str) -> Result<String, Status> {
    let request = CString::new(request).unwrap();
    let mut json = TsString::empty();
    // SAFETY: a live context, a NUL-terminated request and a valid slot.
    let status = unsafe {
        teistro_ffi::panchanga::ts_almanac_first_year(ctx.handle, request.as_ptr(), &raw mut json)
    };
    if status == Status::Ok {
        Ok(owned(json))
    } else {
        // SAFETY: the empty descriptor a refusal leaves.
        unsafe { ts_string_free(&raw mut json) };
        Err(status)
    }
}

/// A death's first year crosses as the façade answers it
/// (`03-design/shraddha.md` §3.3), and an empty key is refused.
#[test]
fn a_first_year_crosses_as_the_facade_answers_it() {
    let death = r#"{"latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1337,
        "utcOffsetSeconds": 20700,
        "request": {"key": "grandfather", "at": 2461333.677083}}"#;
    let ctx =
        Ctx::with_ephemeris(0, TsEphemeris::Builtin, Some("nepali-drik"), None, None).unwrap();
    let crossed: serde_json::Value =
        serde_json::from_str(&first_year_json(&ctx, death).unwrap()).unwrap();
    let kernel = teistro::Context::builder()
        .profile("nepali-drik")
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap()
        .almanac()
        .first_year_query(&teistro::FirstYearQuery::from_json(death).unwrap())
        .unwrap();
    assert_eq!(
        crossed,
        serde_json::from_str::<serde_json::Value>(&teistro_core::envelope::canonical_json(&kernel))
            .unwrap()
    );
    let rites = crossed["value"]["rites"].as_array().unwrap();
    assert_eq!(
        rites
            .iter()
            .filter(|rite| rite.get("place").is_some())
            .count(),
        16
    );
    assert_eq!(
        rites
            .iter()
            .filter(|rite| rite.get("drawnTo").is_some())
            .count(),
        15
    );
    assert_eq!(rites[0]["rite"], "ADYA_MASIKA");
    let empty = r#"{"latitudeDeg": 27.7172, "longitudeDeg": 85.324, "utcOffsetSeconds": 20700,
        "request": {"key": "", "at": 2461333.677083}}"#;
    assert_eq!(
        first_year_json(&ctx, empty).unwrap_err(),
        Status::InvalidArg
    );
}

/// An ashauch crosses as the façade answers it, and a relation the table
/// names no row for is refused as unsupported (`03-design/ashauch.md`).
#[test]
fn an_ashauch_crosses_as_the_facade_answers_it() {
    let death = r#"{"latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1337,
        "utcOffsetSeconds": 20700,
        "request": {"key": "grandfather", "relation": "SAPINDA",
                    "event": {"event": "DEATH", "at": 2461051.677083}}}"#;
    let ctx =
        Ctx::with_ephemeris(0, TsEphemeris::Builtin, Some("nepali-drik"), None, None).unwrap();
    let crossed: serde_json::Value =
        serde_json::from_str(&ashauch_json(&ctx, death).unwrap()).unwrap();
    let kernel = teistro::Context::builder()
        .profile("nepali-drik")
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap()
        .almanac()
        .ashauch_query(&teistro::AshauchQuery::from_json(death).unwrap())
        .unwrap();
    assert_eq!(
        crossed,
        serde_json::from_str::<serde_json::Value>(&teistro_core::envelope::canonical_json(&kernel))
            .unwrap()
    );
    assert_eq!(crossed["value"]["days"], 10);
    assert_eq!(crossed["value"]["clause"]["clause"], "RELATION");
    assert_eq!(crossed["value"]["dayOne"]["day"], 11);

    let married = r#"{"latitudeDeg": 27.7172, "longitudeDeg": 85.324, "utcOffsetSeconds": 20700,
        "request": {"key": "daughter", "relation": "FATHER", "nearness": "OTHER_VILLAGE",
                    "event": {"event": "DEATH", "at": 2461051.677083,
                              "deceased": {"sex": "FEMALE", "married": true}}}}"#;
    assert_eq!(
        ashauch_json(&ctx, married).unwrap_err(),
        Status::Unsupported
    );
    let unread = r#"{"latitudeDeg": 27.7172, "longitudeDeg": 85.324, "utcOffsetSeconds": 20700,
        "request": {"key": "k", "relation": "SAPINDA", "caste": "any",
                    "event": {"event": "DEATH", "at": 2461051.677083}}}"#;
    assert_eq!(ashauch_json(&ctx, unread).unwrap_err(), Status::InvalidArg);
}

fn sky_view_json(ctx: &Ctx, request: &str) -> Result<String, Status> {
    let request = CString::new(request).unwrap();
    let mut json = TsString::empty();
    // SAFETY: a live context, a NUL-terminated request and a valid slot.
    let status = unsafe {
        teistro_ffi::panchanga::ts_almanac_sky_view(ctx.handle, request.as_ptr(), &raw mut json)
    };
    if status == Status::Ok {
        Ok(owned(json))
    } else {
        // SAFETY: the empty descriptor a refusal leaves.
        unsafe { ts_string_free(&raw mut json) };
        Err(status)
    }
}

/// The sky view crosses as the façade answers it, its members in full
/// (`03-design/sky-view.md`); a step below the least and a classical sky
/// are refused.
#[test]
fn a_sky_view_crosses_as_the_facade_answers_it() {
    let asked = r#"{"latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1400,
        "at": 2461345.25, "grahas": ["MOON", "RAHU"], "horizonStepDeg": 45}"#;
    let ctx =
        Ctx::with_ephemeris(0, TsEphemeris::Builtin, Some("nepali-drik"), None, None).unwrap();
    let crossed: serde_json::Value =
        serde_json::from_str(&sky_view_json(&ctx, asked).unwrap()).unwrap();
    let kernel = teistro::Context::builder()
        .profile("nepali-drik")
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap()
        .almanac()
        .sky_view_query(&teistro::SkyViewRequest::from_json(asked).unwrap())
        .unwrap();
    assert_eq!(
        crossed,
        serde_json::from_str::<serde_json::Value>(&teistro_core::envelope::canonical_json(&kernel))
            .unwrap()
    );
    assert_eq!(crossed["value"]["grahas"][1]["graha"], "graha.RAHU");
    assert_eq!(
        crossed["value"]["horizon"].as_array().map(Vec::len),
        Some(8)
    );
    assert_eq!(
        sky_view_json(
            &ctx,
            r#"{"latitudeDeg": 0, "longitudeDeg": 0, "at": 2461345.25, "eclipticStepDeg": 0}"#
        ),
        Err(Status::InvalidArg)
    );
    let classical = Ctx::with_ephemeris(
        0,
        TsEphemeris::SuryaSiddhanta,
        Some("nepali-committee"),
        None,
        None,
    )
    .unwrap();
    assert_eq!(sky_view_json(&classical, asked), Err(Status::Unsupported));
}

/// A sky pose crossed: the façade's answer, its `sky` the sky view's
/// value, and a field of a half-sky refused (`03-design/sky-pose.md`).
#[test]
fn a_sky_pose_crosses_as_the_facade_answers_it() {
    let view = r#""latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1400,
        "at": 2461345.25, "grahas": ["MOON", "RAHU"], "horizonStepDeg": 45"#;
    let asked = format!(
        r#"{{{view}, "pose": {{"azimuthDeg": 90, "altitudeDeg": 30, "rollDeg": 10, "horizontalFovDeg": 70, "aspectRatio": 0.75}}}}"#
    );
    let ctx =
        Ctx::with_ephemeris(0, TsEphemeris::Builtin, Some("nepali-drik"), None, None).unwrap();
    let request = CString::new(asked.as_str()).unwrap();
    let mut json = TsString::empty();
    // SAFETY: a live context, a NUL-terminated request and a valid slot.
    let status = unsafe {
        teistro_ffi::panchanga::ts_almanac_sky_pose(ctx.handle, request.as_ptr(), &raw mut json)
    };
    assert_eq!(status, Status::Ok);
    let crossed: serde_json::Value = serde_json::from_str(&owned(json)).unwrap();
    let kernel = teistro::Context::builder()
        .profile("nepali-drik")
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap()
        .almanac()
        .sky_pose_query(&teistro::SkyPoseRequest::from_json(&asked).unwrap())
        .unwrap();
    assert_eq!(
        crossed,
        serde_json::from_str::<serde_json::Value>(&teistro_core::envelope::canonical_json(&kernel))
            .unwrap()
    );
    let sky: serde_json::Value =
        serde_json::from_str(&sky_view_json(&ctx, &format!("{{{view}}}")).unwrap()).unwrap();
    assert_eq!(crossed["value"]["sky"], sky["value"]);
    assert_eq!(crossed["value"]["sky"]["grahas"][1]["graha"], "graha.RAHU");
    assert_eq!(
        crossed["value"]["screen"]["horizon"]
            .as_array()
            .map(Vec::len),
        Some(8)
    );
    let wide = CString::new(asked.replace("70,", "180,")).unwrap();
    let mut refused = TsString::empty();
    // SAFETY: as above.
    let status = unsafe {
        teistro_ffi::panchanga::ts_almanac_sky_pose(ctx.handle, wide.as_ptr(), &raw mut refused)
    };
    // SAFETY: the empty descriptor a refusal leaves.
    unsafe { ts_string_free(&raw mut refused) };
    assert_eq!(status, Status::InvalidArg);
}

/// The limbs' angles crossed: the façade's answer, and no instant refused
/// by name (`03-design/panchanga-reach.md` §3).
#[test]
fn the_limbs_angles_cross_as_the_facade_answers_them() {
    let asked = r#"{"instants": [2461345.25, 2461360.5], "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1400}"#;
    let ctx =
        Ctx::with_ephemeris(0, TsEphemeris::Builtin, Some("nepali-drik"), None, None).unwrap();
    let request = CString::new(asked).unwrap();
    let mut json = TsString::empty();
    // SAFETY: a live context, a NUL-terminated request and a valid slot.
    let status = unsafe {
        teistro_ffi::panchanga::ts_almanac_limb_angles(ctx.handle, request.as_ptr(), &raw mut json)
    };
    assert_eq!(status, Status::Ok);
    let crossed: serde_json::Value = serde_json::from_str(&owned(json)).unwrap();
    let kernel = teistro::Context::builder()
        .profile("nepali-drik")
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap()
        .almanac()
        .limb_angles_request(&teistro::LimbAnglesRequest::from_json(asked).unwrap())
        .unwrap();
    assert_eq!(
        crossed,
        serde_json::from_str::<serde_json::Value>(&teistro_core::envelope::canonical_json(&kernel))
            .unwrap()
    );
    assert_eq!(crossed["value"].as_array().map(Vec::len), Some(2));
    let none = CString::new(r#"{"instants": [], "latitudeDeg": 0, "longitudeDeg": 0}"#).unwrap();
    let mut refused = TsString::empty();
    // SAFETY: as above.
    let status = unsafe {
        teistro_ffi::panchanga::ts_almanac_limb_angles(ctx.handle, none.as_ptr(), &raw mut refused)
    };
    // SAFETY: the empty descriptor a refusal leaves.
    unsafe { ts_string_free(&raw mut refused) };
    assert_eq!(status, Status::InvalidArg);
}

/// The Sun's crossings crossed: the façade's answer, and an altitude out
/// of the sky refused by name (#547).
#[test]
fn the_suns_crossings_cross_as_the_facade_answers_them() {
    let asked = r#"{"first": {"year": 2026, "month": 12, "day": 13}, "last": {"year": 2026, "month": 12, "day": 14}, "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1400, "zone": {"kind": "IANA", "zone": "Asia/Kathmandu"}, "altitudesDeg": [-18, -6, 6]}"#;
    let ctx =
        Ctx::with_ephemeris(0, TsEphemeris::Builtin, Some("nepali-drik"), None, None).unwrap();
    let request = CString::new(asked).unwrap();
    let mut json = TsString::empty();
    // SAFETY: a live context, a NUL-terminated request and a valid slot.
    let status = unsafe {
        teistro_ffi::panchanga::ts_almanac_sun_crossings(
            ctx.handle,
            request.as_ptr(),
            &raw mut json,
        )
    };
    assert_eq!(status, Status::Ok);
    let crossed: serde_json::Value = serde_json::from_str(&owned(json)).unwrap();
    let kernel = teistro::Context::builder()
        .profile("nepali-drik")
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap()
        .almanac()
        .sun_crossings(&teistro::SunCrossingsRequest::from_json(asked).unwrap())
        .unwrap();
    assert_eq!(
        crossed,
        serde_json::from_str::<serde_json::Value>(&teistro_core::envelope::canonical_json(&kernel))
            .unwrap()
    );
    assert_eq!(crossed["value"].as_array().map(Vec::len), Some(2));
    let high = CString::new(
        r#"{"first": {"year": 2026, "month": 12, "day": 14}, "latitudeDeg": 0, "longitudeDeg": 0, "utcOffsetSeconds": 0, "altitudesDeg": [91]}"#,
    )
    .unwrap();
    let mut refused = TsString::empty();
    // SAFETY: as above.
    let status = unsafe {
        teistro_ffi::panchanga::ts_almanac_sun_crossings(
            ctx.handle,
            high.as_ptr(),
            &raw mut refused,
        )
    };
    // SAFETY: the empty descriptor a refusal leaves.
    unsafe { ts_string_free(&raw mut refused) };
    assert_eq!(status, Status::InvalidArg);
}

/// The limbs explained crossed: the façade's answer, and a record with
/// both clocks refused by name (#557).
#[test]
fn the_limbs_explained_cross_as_the_facade_answers_them() {
    let asked = r#"{"first": {"year": 2026, "month": 12, "day": 13}, "last": {"year": 2026, "month": 12, "day": 14}, "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1400, "zone": {"kind": "IANA", "zone": "Asia/Kathmandu"}}"#;
    let ctx =
        Ctx::with_ephemeris(0, TsEphemeris::Builtin, Some("nepali-drik"), None, None).unwrap();
    let request = CString::new(asked).unwrap();
    let mut json = TsString::empty();
    // SAFETY: a live context, a NUL-terminated request and a valid slot.
    let status = unsafe {
        teistro_ffi::panchanga::ts_almanac_limb_details(ctx.handle, request.as_ptr(), &raw mut json)
    };
    assert_eq!(status, Status::Ok);
    let explained: serde_json::Value = serde_json::from_str(&owned(json)).unwrap();
    let kernel = teistro::Context::builder()
        .profile("nepali-drik")
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap()
        .almanac()
        .limb_details(&teistro::LimbDetailsRequest::from_json(asked).unwrap())
        .unwrap();
    assert_eq!(
        explained,
        serde_json::from_str::<serde_json::Value>(&teistro_core::envelope::canonical_json(&kernel))
            .unwrap()
    );
    assert_eq!(explained["value"].as_array().map(Vec::len), Some(2));
    let both = CString::new(
        r#"{"first": {"year": 2026, "month": 12, "day": 14}, "latitudeDeg": 0, "longitudeDeg": 0, "utcOffsetSeconds": 0, "zone": {"kind": "IANA", "zone": "Asia/Kathmandu"}}"#,
    )
    .unwrap();
    let mut refused = TsString::empty();
    // SAFETY: as above.
    let status = unsafe {
        teistro_ffi::panchanga::ts_almanac_limb_details(ctx.handle, both.as_ptr(), &raw mut refused)
    };
    // SAFETY: the empty descriptor a refusal leaves.
    unsafe { ts_string_free(&raw mut refused) };
    assert_eq!(status, Status::InvalidArg);
}

/// A range's spans crossed: the façade's answer, and a kind the request
/// does not know refused by name (#555).
#[test]
fn a_ranges_spans_cross_as_the_facade_answers_them() {
    let asked = r#"{"first": {"year": 2026, "month": 12, "day": 1}, "last": {"year": 2026, "month": 12, "day": 31}, "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1400, "zone": {"kind": "IANA", "zone": "Asia/Kathmandu"}, "kinds": ["PANCHAKA", "BHADRA", "RIKTA"]}"#;
    let ctx =
        Ctx::with_ephemeris(0, TsEphemeris::Builtin, Some("nepali-drik"), None, None).unwrap();
    let request = CString::new(asked).unwrap();
    let mut json = TsString::empty();
    // SAFETY: a live context, a NUL-terminated request and a valid slot.
    let status = unsafe {
        teistro_ffi::panchanga::ts_almanac_range_spans(ctx.handle, request.as_ptr(), &raw mut json)
    };
    assert_eq!(status, Status::Ok);
    let crossed: serde_json::Value = serde_json::from_str(&owned(json)).unwrap();
    let kernel = teistro::Context::builder()
        .profile("nepali-drik")
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap()
        .almanac()
        .range_spans(&teistro::RangeSpansRequest::from_json(asked).unwrap())
        .unwrap();
    assert_eq!(
        crossed,
        serde_json::from_str::<serde_json::Value>(&teistro_core::envelope::canonical_json(&kernel))
            .unwrap()
    );
    let kinds: Vec<&str> = crossed["value"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|span| span["kind"].as_str())
        .collect();
    assert!(kinds.contains(&"PANCHAKA") && kinds.contains(&"BHADRA") && kinds.contains(&"RIKTA"));
    let unknown = CString::new(
        r#"{"first": {"year": 2026, "month": 12, "day": 1}, "latitudeDeg": 0, "longitudeDeg": 0, "utcOffsetSeconds": 0, "kinds": ["WEDDING_DAYS"]}"#,
    )
    .unwrap();
    let mut refused = TsString::empty();
    // SAFETY: as above.
    let status = unsafe {
        teistro_ffi::panchanga::ts_almanac_range_spans(
            ctx.handle,
            unknown.as_ptr(),
            &raw mut refused,
        )
    };
    // SAFETY: the empty descriptor a refusal leaves.
    unsafe { ts_string_free(&raw mut refused) };
    assert_eq!(status, Status::InvalidArg);
}

/// Positions in any frame crossed as JSON: the façade's answer, the frame
/// asked in the columns, and a record it cannot read refused by name
/// (`03-design/frame-knobs.md` §4).
#[test]
fn positions_cross_as_json_as_the_facade_answers_them() {
    let asked = r#"{"instants": [2461345.25, 2461360.5], "bodies": ["VENUS", "MARS"], "frame": {"centre": "HELIOCENTRIC", "equinox": "J2000"}}"#;
    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    let request = CString::new(asked).unwrap();
    let mut json = TsString::empty();
    // SAFETY: a live context, a NUL-terminated request and a valid slot.
    let status = unsafe {
        teistro_ffi::positions::ts_frame_positions(ctx.handle, request.as_ptr(), &raw mut json)
    };
    assert_eq!(status, Status::Ok);
    let crossed: serde_json::Value = serde_json::from_str(&owned(json)).unwrap();
    let kernel = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap()
        .frame()
        .positions(&teistro::FramePositionsRequest::from_json(asked).unwrap())
        .unwrap();
    assert_eq!(
        crossed,
        serde_json::from_str::<serde_json::Value>(&teistro_core::envelope::canonical_json(&kernel))
            .unwrap()
    );
    assert_eq!(
        crossed["value"]["columns"]["frame"]["centre"],
        "HELIOCENTRIC"
    );
    assert_eq!(
        crossed["value"]["columns"]["lon"].as_array().map(Vec::len),
        Some(4)
    );
    let twice = CString::new(r#"{"instants": [2461345.25], "bodies": ["SUN", "SUN"]}"#).unwrap();
    let mut refused = TsString::empty();
    // SAFETY: as above.
    let status = unsafe {
        teistro_ffi::positions::ts_frame_positions(ctx.handle, twice.as_ptr(), &raw mut refused)
    };
    // SAFETY: the empty descriptor a refusal leaves.
    unsafe { ts_string_free(&raw mut refused) };
    assert_eq!(status, Status::InvalidArg);
}

/// The season's blackouts crossed: the façade's answer with each kind in
/// full, and asta refused (`03-design/panchanga-reach.md` §2).
#[test]
fn the_blackouts_cross_as_the_facade_answers_them() {
    let asked = r#"{"first": {"year": 2026, "month": 1, "day": 1}, "last": {"year": 2026, "month": 12, "day": 31},
        "utcOffsetSeconds": 20700, "kinds": ["CHATURMAS", "ADHIKA_MASA", "KHARMAS"]}"#;
    let ctx =
        Ctx::with_ephemeris(0, TsEphemeris::Builtin, Some("nepali-drik"), None, None).unwrap();
    let request = CString::new(asked).unwrap();
    let mut json = TsString::empty();
    // SAFETY: a live context, a NUL-terminated request and a valid slot.
    let status = unsafe {
        teistro_ffi::panchanga::ts_almanac_blackouts(ctx.handle, request.as_ptr(), &raw mut json)
    };
    assert_eq!(status, Status::Ok);
    let crossed: serde_json::Value = serde_json::from_str(&owned(json)).unwrap();
    let kernel = teistro::Context::builder()
        .profile("nepali-drik")
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap()
        .almanac()
        .blackouts_request(&teistro::BlackoutsRequest::from_json(asked).unwrap())
        .unwrap();
    assert_eq!(
        crossed,
        serde_json::from_str::<serde_json::Value>(&teistro_core::envelope::canonical_json(&kernel))
            .unwrap()
    );
    assert_eq!(crossed["value"][2]["kind"], "blackout_kind.ADHIKA_MASA");
    let asta = CString::new(asked.replace("\"KHARMAS\"", "\"GURU_ASTA\"")).unwrap();
    let mut refused = TsString::empty();
    // SAFETY: as above.
    let status = unsafe {
        teistro_ffi::panchanga::ts_almanac_blackouts(ctx.handle, asta.as_ptr(), &raw mut refused)
    };
    // SAFETY: the empty descriptor a refusal leaves.
    unsafe { ts_string_free(&raw mut refused) };
    assert_eq!(status, Status::InvalidArg);
}

/// The sky state crossed: the façade's answer, each instant on the zone's
/// offset, and more instants than one call reads refused by name (#558).
#[test]
fn the_sky_state_crosses_as_the_facade_answers_it() {
    let asked = r#"{"instants": [2461388.25, 2461388.75], "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1400, "zone": {"kind": "IANA", "zone": "Asia/Kathmandu"}}"#;
    let ctx =
        Ctx::with_ephemeris(0, TsEphemeris::Builtin, Some("nepali-drik"), None, None).unwrap();
    let request = CString::new(asked).unwrap();
    let mut json = TsString::empty();
    // SAFETY: a live context, a NUL-terminated request and a valid slot.
    let status = unsafe {
        teistro_ffi::panchanga::ts_almanac_sky_state(ctx.handle, request.as_ptr(), &raw mut json)
    };
    assert_eq!(status, Status::Ok);
    let crossed: serde_json::Value = serde_json::from_str(&owned(json)).unwrap();
    let kernel = teistro::Context::builder()
        .profile("nepali-drik")
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap()
        .almanac()
        .sky_state(&teistro::SkyStateRequest::from_json(asked).unwrap())
        .unwrap();
    assert_eq!(
        crossed,
        serde_json::from_str::<serde_json::Value>(&teistro_core::envelope::canonical_json(&kernel))
            .unwrap()
    );
    assert_eq!(crossed["value"].as_array().map(Vec::len), Some(2));
    assert_eq!(crossed["value"][1]["utcOffsetSeconds"], 20_700);
    let instants = vec!["2461388.25"; 65].join(", ");
    let many = CString::new(format!(
        r#"{{"instants": [{instants}], "latitudeDeg": 0, "longitudeDeg": 0, "utcOffsetSeconds": 0}}"#
    ))
    .unwrap();
    let mut refused = TsString::empty();
    // SAFETY: as above.
    let status = unsafe {
        teistro_ffi::panchanga::ts_almanac_sky_state(ctx.handle, many.as_ptr(), &raw mut refused)
    };
    // SAFETY: the empty descriptor a refusal leaves.
    unsafe { ts_string_free(&raw mut refused) };
    assert_eq!(status, Status::InvalidArg);
}

/// A day's series crossed: the façade's answer, the day on the zone's
/// offset, and a request with both clocks refused by name (#556).
#[test]
fn the_day_series_crosses_as_the_facade_answers_it() {
    let asked = r#"{"date": {"year": 2026, "month": 12, "day": 14}, "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1400, "zone": {"kind": "IANA", "zone": "Asia/Kathmandu"}}"#;
    let ctx =
        Ctx::with_ephemeris(0, TsEphemeris::Builtin, Some("nepali-drik"), None, None).unwrap();
    let request = CString::new(asked).unwrap();
    let mut json = TsString::empty();
    // SAFETY: a live context, a NUL-terminated request and a valid slot.
    let status = unsafe {
        teistro_ffi::panchanga::ts_almanac_day_series(ctx.handle, request.as_ptr(), &raw mut json)
    };
    assert_eq!(status, Status::Ok);
    let crossed: serde_json::Value = serde_json::from_str(&owned(json)).unwrap();
    let kernel = teistro::Context::builder()
        .profile("nepali-drik")
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap()
        .almanac()
        .day_series(&teistro::DaySeriesRequest::from_json(asked).unwrap())
        .unwrap();
    assert_eq!(
        crossed,
        serde_json::from_str::<serde_json::Value>(&teistro_core::envelope::canonical_json(&kernel))
            .unwrap()
    );
    let windows = crossed["value"]["windows"].as_array().unwrap();
    let count = |kind: &str| windows.iter().filter(|w| w["kind"] == kind).count();
    assert_eq!(
        (count("CHOGHADIYA"), count("MUHURTA"), count("HORA")),
        (16, 30, 24)
    );
    assert_eq!(windows[0]["kind"], "BRAHMA_MUHURTA");
    let both = CString::new(
        r#"{"date": {"year": 2026, "month": 12, "day": 14}, "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "utcOffsetSeconds": 20700, "zone": {"kind": "IANA", "zone": "Asia/Kathmandu"}}"#,
    )
    .unwrap();
    let mut refused = TsString::empty();
    // SAFETY: as above.
    let status = unsafe {
        teistro_ffi::panchanga::ts_almanac_day_series(ctx.handle, both.as_ptr(), &raw mut refused)
    };
    // SAFETY: the empty descriptor a refusal leaves.
    unsafe { ts_string_free(&raw mut refused) };
    assert_eq!(status, Status::InvalidArg);
}

/// A finder's answer crossed: `entry` called on a context (and, for the
/// observance finder, an other), the JSON owned.
fn finder_json(
    ctx: &Ctx,
    other: Option<*const TsContext>,
    request: &str,
    entry: fn(*const TsContext, *const c_char, *mut TsString) -> Status,
) -> Result<String, Status> {
    let request = CString::new(request).unwrap();
    let mut json = TsString::empty();
    let status = match other {
        // SAFETY: a live context, a live or null other, a NUL-terminated
        // request and a valid slot.
        Some(other) => unsafe {
            teistro_ffi::finders::ts_almanac_observance(
                ctx.handle,
                other,
                request.as_ptr(),
                &raw mut json,
            )
        },
        None => entry(ctx.handle, request.as_ptr(), &raw mut json),
    };
    if status == Status::Ok {
        Ok(owned(json))
    } else {
        // SAFETY: the empty descriptor a refusal leaves.
        unsafe { ts_string_free(&raw mut json) };
        Err(status)
    }
}

fn elect_entry(ctx: *const TsContext, request: *const c_char, out: *mut TsString) -> Status {
    // SAFETY: the callers hand a live context, a request and a slot.
    unsafe { teistro_ffi::finders::ts_almanac_elect(ctx, request, out) }
}

fn people_entry(ctx: *const TsContext, request: *const c_char, out: *mut TsString) -> Status {
    // SAFETY: the callers hand a live context, a request and a slot.
    unsafe { teistro_ffi::finders::ts_almanac_people(ctx, request, out) }
}

fn builtin_facade() -> teistro::Context {
    teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap()
}

fn json_of<T: serde::Serialize>(answer: &teistro_core::envelope::Envelope<T>) -> serde_json::Value {
    serde_json::from_str(&teistro_core::envelope::canonical_json(answer)).unwrap()
}

/// An election crosses as the façade ranks it, and a refusal is named
/// under `elect` (`03-design/election-search.md`).
#[test]
fn an_election_crosses_as_the_facade_ranks_it() {
    let asked = r#"{"first": {"year": 2026, "month": 11, "day": 25},
        "last": {"year": 2026, "month": 11, "day": 27},
        "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1400,
        "utcOffsetSeconds": 20700, "muhurta": {"rules": "RAMAN_MARRIAGE", "most": 3}}"#;
    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    let crossed: serde_json::Value =
        serde_json::from_str(&finder_json(&ctx, None, asked, elect_entry).unwrap()).unwrap();
    let kernel = builtin_facade()
        .almanac()
        .elect(&teistro::finders::ElectRequest::from_json(asked).unwrap())
        .unwrap();
    assert_eq!(crossed, json_of(&kernel));
    let windows = crossed["value"]["windows"].as_array().unwrap();
    assert!(windows.len() <= 3);
    for (at, window) in windows.iter().enumerate() {
        assert_eq!(window["rank"], at + 1);
    }

    let nowhere = r#"{"first": {"year": 2026, "month": 11, "day": 25}, "latitudeDeg": 97,
        "longitudeDeg": 85.324, "utcOffsetSeconds": 20700, "muhurta": {"rules": "RAMAN_MARRIAGE"}}"#;
    assert_eq!(
        finder_json(&ctx, None, nowhere, elect_entry).unwrap_err(),
        Status::InvalidArg
    );
    assert_eq!(ctx.last_error().2.as_deref(), Some("elect.latitudeDeg"));
}

/// An observance under two reckonings crosses as the façade pairs it; the
/// context itself as the other is no other, so an `OTHER` tradition is
/// then refused by name (`03-design/observance-finder.md`).
#[test]
fn an_observance_crosses_as_the_facade_pairs_it() {
    let asked = r#"{"first": {"year": 2026, "month": 1, "day": 1},
        "last": {"year": 2026, "month": 3, "day": 31},
        "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1400,
        "utcOffsetSeconds": 20700, "traditions": [
            {"name": "drik", "festivals": {"rules": "DHARMASINDHU"}, "rule": "EKADASHI_SMARTA"},
            {"name": "surya", "festivals": {"rules": "DHARMASINDHU"}, "rule": "EKADASHI_SMARTA", "reckoning": "OTHER"}]}"#;
    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    let other = Ctx::with_ephemeris(0, TsEphemeris::SuryaSiddhanta, None, None, None).unwrap();
    let crossed: serde_json::Value =
        serde_json::from_str(&finder_json(&ctx, Some(other.handle), asked, elect_entry).unwrap())
            .unwrap();
    let surya = teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::SuryaSiddhanta])
        .build()
        .unwrap();
    let kernel = builtin_facade()
        .almanac()
        .observance(
            &teistro::finders::ObservanceRequest::from_json(asked).unwrap(),
            Some(&surya),
        )
        .unwrap();
    assert_eq!(crossed, json_of(&kernel));
    assert_eq!(crossed["value"]["traditions"][1]["reckoning"], "OTHER");
    assert_ne!(
        crossed["value"]["occurrences"].as_array().map(Vec::len),
        Some(0)
    );

    assert_eq!(
        finder_json(&ctx, Some(ctx.handle), asked, elect_entry).unwrap_err(),
        Status::InvalidArg
    );
    assert_eq!(
        ctx.last_error().2.as_deref(),
        Some("observance.traditions[1].reckoning")
    );
    assert_eq!(
        finder_json(&ctx, Some(ptr::null()), asked, elect_entry).unwrap_err(),
        Status::InvalidArg
    );
}

/// A people digest crosses as the façade reads it, and a refusal is named
/// under `people` (`03-design/people-digest.md`).
#[test]
fn a_people_digest_crosses_as_the_facade_reads_it() {
    let asked = r#"{"day": {"year": 2026, "month": 11, "day": 1},
        "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1400,
        "utcOffsetSeconds": 20700, "people": [
            {"name": "Asha", "instant": 2447000.25, "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "utcOffsetSeconds": 20700},
            {"name": "Ravi", "instant": 2451545.0, "latitudeDeg": 19.076, "longitudeDeg": 72.8777, "utcOffsetSeconds": 19800}]}"#;
    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    let crossed: serde_json::Value =
        serde_json::from_str(&finder_json(&ctx, None, asked, people_entry).unwrap()).unwrap();
    let kernel = builtin_facade()
        .almanac()
        .people(&teistro::finders::PeopleRequest::from_json(asked).unwrap())
        .unwrap();
    assert_eq!(crossed, json_of(&kernel));
    assert_eq!(crossed["value"]["people"][1]["name"], "Ravi");

    let twice = r#"{"day": {"year": 2026, "month": 11, "day": 1}, "latitudeDeg": 27.7172,
        "longitudeDeg": 85.324, "utcOffsetSeconds": 20700, "people": [
            {"name": "Asha", "instant": 2447000.25, "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "utcOffsetSeconds": 20700},
            {"name": "Asha", "instant": 2447000.25, "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "utcOffsetSeconds": 20700}]}"#;
    assert_eq!(
        finder_json(&ctx, None, twice, people_entry).unwrap_err(),
        Status::InvalidArg
    );
    assert_eq!(ctx.last_error().2.as_deref(), Some("people.people[1].name"));
}

/// The settings explained across the boundary: owned JSON, or the status.
fn settings_json(
    ctx: &Ctx,
    other: Option<*const TsContext>,
    request: &str,
) -> Result<String, Status> {
    let request = CString::new(request).unwrap();
    let mut json = TsString::empty();
    let status = match other {
        // SAFETY: two live contexts or a null other, a NUL-terminated
        // request and a valid slot.
        Some(other) => unsafe {
            teistro_ffi::context::ts_context_diff_settings(
                ctx.handle,
                other,
                request.as_ptr(),
                &raw mut json,
            )
        },
        // SAFETY: a live context, a NUL-terminated request and a valid slot.
        None => unsafe {
            teistro_ffi::context::ts_context_explain_settings(
                ctx.handle,
                request.as_ptr(),
                &raw mut json,
            )
        },
    };
    if status == Status::Ok {
        Ok(owned(json))
    } else {
        // SAFETY: the empty descriptor a refusal leaves.
        unsafe { ts_string_free(&raw mut json) };
        Err(status)
    }
}

/// Every shipped profile explained across the boundary cites every knob,
/// as the façade explains it; the context's patch is its layer; the
/// committee's profile and `nepali-drik` part on the knobs SR-110 names;
/// and a null other and an unknown knob are refused by name
/// (`03-design/settings-and-profiles.md` §3.5).
#[test]
fn the_settings_explain_and_compare_as_the_facade_answers() {
    for profile in teistro_core::settings::SHIPPED_PROFILES {
        let ctx = Ctx::new(0, Some(profile), None, None).unwrap();
        let crossed: serde_json::Value =
            serde_json::from_str(&settings_json(&ctx, None, "{}").unwrap()).unwrap();
        let knobs = crossed["knobs"].as_array().unwrap();
        assert_eq!(
            knobs.len(),
            teistro_core::settings::Settings::knobs().len(),
            "{profile}"
        );
        assert!(
            knobs
                .iter()
                .all(|knob| knob["citation"]["reference"].is_string()),
            "{profile} leaves a knob uncited"
        );
        let facade = teistro::Context::builder()
            .profile(profile)
            .build()
            .unwrap()
            .explain_settings(&teistro_core::settings::SettingsQuery::default())
            .unwrap();
        // Through the boundary's own writer, which prints a whole float as
        // an integer (`day.horizon.altitude_deg` is `0`, not `0.0`).
        let facade: serde_json::Value =
            serde_json::from_str(&teistro_core::envelope::canonical_json(&facade)).unwrap();
        assert_eq!(crossed, facade, "{profile}");
    }

    let patched = Ctx::new(
        0,
        Some("nepali-drik"),
        Some(r#"{"frame": {"node": "TRUE"}}"#),
        None,
    )
    .unwrap();
    let node: serde_json::Value = serde_json::from_str(
        &settings_json(&patched, None, r#"{"knobs": ["frame.node"]}"#).unwrap(),
    )
    .unwrap();
    assert_eq!(node["knobs"][0]["layer"], "CONTEXT");
    assert_eq!(node["knobs"][0]["citation"], serde_json::Value::Null);

    let committee = Ctx::new(0, Some("nepali-committee"), None, None).unwrap();
    let drik = Ctx::new(0, Some("nepali-drik"), None, None).unwrap();
    let diff: serde_json::Value =
        serde_json::from_str(&settings_json(&committee, Some(drik.handle), "{}").unwrap()).unwrap();
    let parted: Vec<&str> = diff["knobs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|knob| knob["knob"].as_str().unwrap())
        .collect();
    assert_eq!(
        parted,
        [
            "frame.ayanamsha",
            "frame.centre",
            "frame.siddhanta",
            "panchanga.lagna_table"
        ]
    );

    assert_eq!(
        settings_json(&committee, Some(ptr::null()), "{}").unwrap_err(),
        Status::InvalidArg
    );
    assert_eq!(committee.last_error().2.as_deref(), Some("other"));
    assert_eq!(
        settings_json(&committee, None, r#"{"knobs": ["frame.nod"]}"#).unwrap_err(),
        Status::InvalidArg
    );
    assert_eq!(committee.last_error().2.as_deref(), Some("knobs[0]"));
}
