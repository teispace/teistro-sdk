//! The description agrees with the library it describes: every boundary
//! struct's C layout is the Rust layout, the ABI version is the constant,
//! the status enum is the core's, and every entry point of this crate is
//! in the description.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "tests fail by panicking"
)]

use std::path::Path;

use teistro_core::Status;
use teistro_ffi::{SDK_VERSION, TS_ABI_VERSION, schemas};
use teistro_idl::layout::{Target, struct_layout};
use teistro_idl::model::Api;
use teistro_idl::sdk::describe;

fn api() -> Api {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    describe(&root, schemas::schemas(), SDK_VERSION).unwrap_or_else(|e| panic!("{e}"))
}

/// The Rust sizes and alignments of every boundary struct, by name.
macro_rules! rust_layouts {
    ($($name:ident => $ty:ty),* $(,)?) => {
        [$((stringify!($name), size_of::<$ty>(), align_of::<$ty>())),*]
    };
}

#[test]
fn every_struct_has_the_layout_the_description_computes() {
    use teistro_ffi::calendar::{TsCalendarDate, TsDateSpan};
    use teistro_ffi::chart::TsChartRequest;
    use teistro_ffi::context::{TsContextOptions, TsError};
    use teistro_ffi::frame::TsFrame;
    use teistro_ffi::intl::TsIntlLoaded;
    use teistro_ffi::panchanga::TsPanchangaRequest;
    use teistro_ffi::string::{TsHash, TsStr, TsString};
    use teistro_ffi::time::{
        TsCivilDateTime, TsCivilTime, TsDeltaT, TsTimeConversion, TsZoneResolution, TsZoneSpec,
    };
    use teistro_port_ephemeris::vtable::{
        CapabilitiesC, ConventionsC, CrossingEventC, CrossingRequestC, DataHashC, DeltaTEstimateC,
        HorizonRequestC, ObliquityC, ObserverC, PositionColumnsC, PositionRequestC, ProviderVtable,
    };

    let api = api();
    let expected = rust_layouts!(
        ConventionsC => ConventionsC,
        DeltaTEstimateC => DeltaTEstimateC,
        ObserverC => ObserverC,
        PositionRequestC => PositionRequestC,
        PositionColumnsC => PositionColumnsC,
        ObliquityC => ObliquityC,
        HorizonRequestC => HorizonRequestC,
        CrossingRequestC => CrossingRequestC,
        CrossingEventC => CrossingEventC,
        DataHashC => DataHashC,
        CapabilitiesC => CapabilitiesC,
        ProviderVtable => ProviderVtable,
        TsString => TsString,
        TsStr => TsStr,
        TsHash => TsHash,
        TsBlob => teistro_ffi::blob::TsBlob,
        TsContextOptions => TsContextOptions,
        TsError => TsError,
        TsFrame => TsFrame,
        TsCalendarDate => TsCalendarDate,
        TsDateSpan => TsDateSpan,
        TsChartRequest => TsChartRequest,
        TsCivilTime => TsCivilTime,
        TsCivilDateTime => TsCivilDateTime,
        TsZoneSpec => TsZoneSpec,
        TsZoneResolution => TsZoneResolution,
        TsTimeConversion => TsTimeConversion,
        TsDeltaT => TsDeltaT,
        TsIntlLoaded => TsIntlLoaded,
        TsPanchangaRequest => TsPanchangaRequest,
    );
    assert_eq!(
        api.structs.len(),
        expected.len(),
        "structs in the description: {:?}",
        api.structs
            .iter()
            .map(|s| s.name.as_str())
            .collect::<Vec<_>>()
    );
    for (name, size, align) in expected {
        let def = api
            .struct_named(name)
            .unwrap_or_else(|| panic!("{name} is not described"));
        let layout =
            struct_layout(&api, def, Target::host()).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!((layout.size, layout.align), (size, align), "{name}");
    }
}

#[test]
fn the_versions_the_status_and_the_entry_points_are_described() {
    let api = api();
    assert_eq!(api.abi_version, TS_ABI_VERSION);
    assert_eq!(api.sdk_version, SDK_VERSION);
    let status = api.enum_named("Status").expect("the status enum");
    for value in &status.values {
        let code = i32::try_from(value.value).unwrap();
        assert_eq!(
            Status::from_code(code).map(|s| s.name().replace('_', "")),
            Some(value.name.to_ascii_uppercase()),
            "{}",
            value.name
        );
    }
    assert_eq!(api.blobs.len(), schemas::schemas().len());
    let kinds: Vec<&str> = api.enums.iter().filter_map(|e| e.kind.as_deref()).collect();
    assert!(
        kinds.contains(&"graha") && kinds.contains(&"calendar"),
        "{kinds:?}"
    );
    let symbols: Vec<&str> = api.functions.iter().map(|f| f.name.as_str()).collect();
    for expected in [
        "ts_abi_version",
        "ts_frame_canonical",
        "ts_frame_pack",
        "ts_frame_unpack",
        "ts_context_new",
        "ts_context_free",
        "ts_context_last_error",
        "ts_error_free",
        "ts_positions",
        "ts_intl_render",
        "ts_time_resolve",
        "ts_calendar_convert",
        "ts_key_parse",
        "ts_blob_free",
        "ts_string_free",
    ] {
        assert!(
            symbols.contains(&expected),
            "{expected} is not described; the description has {symbols:?}"
        );
    }
    let positions = api.function_named("ts_positions").unwrap();
    assert_eq!(positions.meta.blob.as_deref(), Some("positions"));
    let constants: Vec<&str> = api.constants.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(
        constants,
        [
            "VTABLE_ABI_VERSION",
            "AYANAMSHA_BASIS_MEAN",
            "AYANAMSHA_BASIS_TRUE",
            "TS_ABI_VERSION",
            "TS_CONTEXT_TEST_PROVIDER",
            "TS_ERROR_OWNED",
            // The request bits, which the header names so a C caller
            // writes a name and every binding generates it.
            "TS_CHART_PANCHANGA",
            "TS_CHART_STATE",
            "TS_CHART_ASPECTS",
            "TS_CHART_POINTS",
            "TS_CHART_HOUSES",
            "TS_CHART_ASHTAKAVARGA",
            "TS_CHART_VIMSHOPAKA",
            "TS_CHART_SHADBALA",
            "TS_CHART_BHAVA_BALA",
            "TS_CHART_VAISESHIKAMSA",
            "TS_CHART_DASHA_PHALA",
            "TS_CHART_JAIMINI",
            "TS_CHART_OUTER",
            "TS_CHART_AVAKAHADA",
            "TS_CHART_MOMENT",
            "TS_PANCHANGA_YEARS",
            "TS_PANCHANGA_ECLIPSES",
            "TS_PANCHANGA_NEPAL_SAMBAT",
            "TS_PANCHANGA_WITHOUT_DAYS",
            "TS_PANCHANGA_LAGNAS",
            "TS_PANCHANGA_HOMA_AHUTI",
            "TS_PANCHANGA_SKY",
            "TS_PANCHANGA_MARKERS",
            "TS_PANCHANGA_GOWRI",
            "TS_PANCHANGA_UNCERTAINTY",
            "TS_PANCHANGA_VELAS",
        ]
    );
}

/// The profile ids the boundary documents are the shipped ones, both
/// ways: the list is prose every binding's documentation copies, and a
/// profile added to the core without it is one no consumer outside Rust
/// is told exists.
#[test]
fn the_documented_profiles_are_the_shipped_ones() {
    use std::collections::BTreeSet;

    let api = api();
    let options = api
        .structs
        .iter()
        .find(|s| s.name == "TsContextOptions")
        .expect("the options record is described");
    let profile = options
        .fields
        .iter()
        .find(|f| f.name == "profile")
        .expect("the options record has a profile");
    let documented: BTreeSet<&str> = profile
        .doc
        .split('`')
        .skip(1)
        .step_by(2)
        // A profile id: lower-case words joined by hyphens (`ketaki` has
        // none).
        .filter(|word| word.chars().all(|c| c.is_ascii_lowercase() || c == '-'))
        .collect();
    let shipped: BTreeSet<&str> = teistro_core::settings::SHIPPED_PROFILES
        .iter()
        .copied()
        .collect();
    assert_eq!(
        documented, shipped,
        "TsContextOptions.profile's documentation"
    );
}

/// **No entry point is exported in the unit-test build**, or its record
/// shadows the real build's and coverage turns on a directory hash
/// (`src/lib.rs`).
#[test]
fn every_entry_point_is_mangled_in_the_unit_test_build() {
    fn sources(dir: &Path, found: &mut Vec<std::path::PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                sources(&path, found);
            } else if path.extension().is_some_and(|e| e == "rs") {
                found.push(path);
            }
        }
    }
    let mut found = Vec::new();
    sources(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut found,
    );
    for path in found {
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(
            !text
                .lines()
                .any(|line| line.trim() == "#[unsafe(no_mangle)]"),
            "{} exports an entry point in the unit-test build",
            path.display()
        );
    }
}
