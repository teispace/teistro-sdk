//! The C ABI of the Teistro SDK: the one audited boundary every binding is
//! generated against (`docs/03-design/ffi-abi-and-api-description.md`,
//! ADR-0001, ADR-0007, ADR-0023).
//!
//! The conventions (`docs/02-architecture/06-api-conventions.md`): no
//! global state, a context handle first in every call that has one; every
//! boundary struct begins with `struct_size`, set by the caller, and a
//! size this build does not know is refused as `SCHEMA_VERSION`; a status
//! code on every call with the error's message, field and hint kept on the
//! context for `ts_context_last_error`; no panic escapes, a caught one is
//! `INTERNAL`; tree- and grid-shaped results cross as a result blob
//! ([`teistro_idl::blob`]) the library owns until `ts_blob_free`; strings
//! the library allocates are freed by `ts_string_free`, strings it lends
//! are valid until the next call on the same context.
//!
//! An entry point is exported by `#[cfg_attr(not(test), unsafe(no_mangle))]`:
//! llvm-cov keeps one record of a symbol name across every binary it reads,
//! so an unmangled `ts_*` in this crate's unit-test build, which calls few of
//! them, read the whole boundary as unrun whenever its directory hash sorted
//! first. `tests/description.rs` holds every entry point to the spelling.
//!
//! - [`context`]: the handle, its options, the last error;
//! - [`key`]: catalogue keys and ids;
//! - [`calendar`]: dates in every shipped calendar, the fixed day;
//! - [`frame`]: the frame a position request asks for, by field;
//! - [`time`]: civil times to instants with the zone metadata, the scales;
//! - [`intl`]: the locale engine over the embedded bundles and loaded packs;
//! - [`positions`]: positions over the ephemeris port, completed;
//! - [`record`]: any record entry point by name, brief, full or masked;
//! - [`string`] and [`blob`]: the owned and borrowed result carriers;
//! - [`schemas`]: the result blob schemas, read by the generators.
//!
//! The API description is extracted from this crate's source, the port's
//! vtable and the core's status by `cargo xtask gen ffi`, which writes
//! `idl/api.json` and `bindings/c/include/teistro.h`.
//!
//! ```
//! use core::ptr;
//! use teistro_core::Status;
//! use teistro_ffi::context::{TsContext, ts_context_free, ts_context_new};
//!
//! let mut context: *mut TsContext = ptr::null_mut();
//! // SAFETY: a null options pointer selects every default; the slot is valid.
//! let status = unsafe { ts_context_new(ptr::null(), ptr::null(), ptr::null_mut(), &raw mut context, ptr::null_mut()) };
//! assert_eq!(status, Status::Ok);
//! // SAFETY: the handle came from `ts_context_new` and is not used again.
//! unsafe { ts_context_free(context) };
//! ```

#![cfg_attr(coverage_nightly, feature(coverage_attribute))]
#![cfg_attr(
    test,
    allow(
        clippy::must_use_candidate,
        reason = "an entry point is unexported only in the unit-test build"
    )
)]

pub mod aayadi;
pub mod blob;
pub mod calendar;
#[cfg(feature = "chart")]
pub mod chart;
pub mod chart_request;
// The chart area's entry points in a build without it, each refusing.
#[cfg(not(feature = "chart"))]
pub use family::chart;
pub mod context;
pub mod day;
pub mod ephemeris;
mod family;
pub mod finders;
pub mod frame;
pub mod geo;
pub mod intl;
pub mod key;
#[cfg(feature = "chart")]
pub mod naam;
#[cfg(not(feature = "chart"))]
pub use family::chart as naam;
pub mod mapping;
pub mod mundane;
pub mod naming;
pub mod navatara;
pub mod numerology;
pub mod packs;
pub mod pakshi;
pub mod panchanga;
pub mod positions;
pub mod provider;
pub mod published;
pub mod rashifal;
pub mod record;
pub mod recorded;
pub mod research;
pub mod schemas;
pub mod string;
mod support;
pub mod time;
pub mod verify;

use core::ffi::c_char;

use teistro_core::Status;

/// The ABI version `ts_abi_version` returns; a binding refuses to load a
/// library whose version it was not generated for.
///
/// 2: the provider vtable's ayanamsha override takes the basis asked
/// (vtable version 5, SR-100).
///
/// 3: every question to a provider states its conventions (vtable
/// version 6, the boundary audit): the Delta T model and the models of
/// the precession, the nutation, the frame bias and the sidereal time on
/// each request and on the obliquity, Delta T and ayanamsha overrides; the
/// horizon model on a rise or set; Delta T answered with its uncertainty
/// and band.
///
/// 4: the `panchanga` blob's per-day `counts` section gains the
/// `maha_punya_kala` column (SR-160), so a reader built for 3 reads every
/// later day's rows from the wrong place.
///
/// 5: `ts_context_options` gains `profiles_json`, the consumer's own
/// profiles (SR-109), so the record a caller built for 4 is the wrong
/// size.
///
/// 6: the `panchanga` blob's per-day `counts` section gains the `velas`
/// column (#533), so a reader built for 5 reads every later day's rows
/// from the wrong place.
///
/// `api: constant`
///
/// ```
/// assert_eq!(teistro_ffi::TS_ABI_VERSION, 6);
/// ```
pub const TS_ABI_VERSION: u32 = 6;

/// The SDK version this crate was built as, the one `ts_sdk_version`
/// returns and the description records.
///
/// ```
/// // Three numbers, as Cargo wrote them, before any pre-release label.
/// let release = teistro_ffi::SDK_VERSION.split('-').next().unwrap();
/// assert_eq!(release.split('.').count(), 3);
/// ```
pub const SDK_VERSION: &str = env!("CARGO_PKG_VERSION");

/// A context flag: use the SDK's analytic test provider when no provider
/// vtable is given. For tests and examples only; its positions are not
/// astronomy.
///
/// `api: constant`
///
/// ```
/// use teistro_ffi::TS_CONTEXT_TEST_PROVIDER;
///
/// // A bit of a context's `flags`.
/// assert_eq!(TS_CONTEXT_TEST_PROVIDER.count_ones(), 1);
/// ```
pub const TS_CONTEXT_TEST_PROVIDER: u32 = 1 << 0;

/// A `TsError` flag: the record owns its strings, because the call that
/// wrote it had no context to lend them from, and `ts_error_free`
/// releases them.
///
/// `api: constant`
///
/// ```
/// use teistro_ffi::TS_ERROR_OWNED;
///
/// // A bit of a `TsError`'s `flags`.
/// assert_eq!(TS_ERROR_OWNED, 1);
/// ```
pub const TS_ERROR_OWNED: u32 = 1 << 0;

/// The ABI version this library implements.
///
/// ```
/// // What a binding checks before anything else.
/// assert_eq!(teistro_ffi::ts_abi_version(), teistro_ffi::TS_ABI_VERSION);
/// ```
#[cfg_attr(not(test), unsafe(no_mangle))]
#[allow(
    unsafe_code,
    reason = "the exported-symbol attribute is unsafe in edition 2024"
)]
pub extern "C" fn ts_abi_version() -> u32 {
    TS_ABI_VERSION
}

/// The SDK version as a static NUL-terminated string (`0.0.0`).
///
/// ```
/// // SAFETY: a static NUL-terminated string.
/// let version = unsafe { core::ffi::CStr::from_ptr(teistro_ffi::ts_sdk_version()) };
/// assert_eq!(version.to_str()?, teistro_ffi::SDK_VERSION);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[cfg_attr(not(test), unsafe(no_mangle))]
#[allow(
    unsafe_code,
    reason = "the exported-symbol attribute is unsafe in edition 2024"
)]
pub extern "C" fn ts_sdk_version() -> *const c_char {
    concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr().cast()
}

/// The catalogue schema version every result's provenance stamps.
///
/// ```
/// assert_eq!(teistro_ffi::ts_catalogue_version(), teistro_core::catalogue::SCHEMA_VERSION);
/// ```
#[cfg_attr(not(test), unsafe(no_mangle))]
#[allow(
    unsafe_code,
    reason = "the exported-symbol attribute is unsafe in edition 2024"
)]
pub extern "C" fn ts_catalogue_version() -> u32 {
    teistro_core::catalogue::SCHEMA_VERSION
}

/// The profile a context uses when its options name none, as a static
/// NUL-terminated string.
///
/// ```
/// // SAFETY: a static NUL-terminated string.
/// let profile = unsafe { core::ffi::CStr::from_ptr(teistro_ffi::ts_default_profile()) };
/// assert_eq!(profile.to_str()?, teistro_core::settings::DEFAULT_PROFILE);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[cfg_attr(not(test), unsafe(no_mangle))]
#[allow(
    unsafe_code,
    reason = "the exported-symbol attribute is unsafe in edition 2024"
)]
pub extern "C" fn ts_default_profile() -> *const c_char {
    concat!("parashari-classical", "\0").as_ptr().cast()
}

/// What this build is, as a static NUL-terminated JSON object: the SDK
/// version, the ABI and catalogue versions, the commit and whether its
/// tree was clean, the profile, the target, whether debug assertions and
/// optimisation are on, the sanitizer if any, and the compiler.
///
/// A binding reads it when it loads the library and refuses one that is
/// not the build its own half was generated for
/// (`02-architecture/07-binding-architecture.md`, "Loading and
/// identity"). The document is written when the library is compiled, so
/// it costs nothing to ask and cannot disagree with the library it
/// describes.
///
/// ```
/// // SAFETY: a static NUL-terminated string.
/// let info = unsafe { core::ffi::CStr::from_ptr(teistro_ffi::ts_build_info()) };
/// let info: serde_json::Value = serde_json::from_str(info.to_str()?)?;
/// assert!(info.is_object());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[cfg_attr(not(test), unsafe(no_mangle))]
#[allow(
    unsafe_code,
    reason = "the exported-symbol attribute is unsafe in edition 2024"
)]
pub extern "C" fn ts_build_info() -> *const c_char {
    concat!(
        include_str!(concat!(env!("OUT_DIR"), "/buildinfo.json")),
        "\0"
    )
    .as_ptr()
    .cast()
}

/// A static NUL-terminated English phrase for a status code; `unknown
/// status` for a code this build does not know.
///
/// `api: status: enum=Status`
///
/// ```
/// use teistro_core::Status;
///
/// // SAFETY: static NUL-terminated strings.
/// let said = |code| unsafe { core::ffi::CStr::from_ptr(teistro_ffi::ts_status_message(code)) };
/// assert_eq!(said(Status::OutOfRange.code()).to_str()?, "out of range");
/// assert_eq!(said(-999).to_str()?, "unknown status");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[cfg_attr(not(test), unsafe(no_mangle))]
#[allow(
    unsafe_code,
    reason = "the exported-symbol attribute is unsafe in edition 2024"
)]
pub extern "C" fn ts_status_message(status: i32) -> *const c_char {
    let phrase: &'static str = match Status::from_code(status) {
        Some(Status::Ok) => "ok\0",
        Some(Status::InvalidArg) => "invalid argument\0",
        Some(Status::OutOfRange) => "out of range\0",
        Some(Status::Capability) => "capability missing\0",
        Some(Status::Provider) => "provider failed\0",
        Some(Status::NotConverged) => "did not converge\0",
        Some(Status::Unsupported) => "unsupported\0",
        Some(Status::Pack) => "pack rejected\0",
        Some(Status::Limit) => "limit exceeded\0",
        Some(Status::SchemaVersion) => "schema version mismatch\0",
        Some(Status::Internal) => "internal error\0",
        _ => "unknown status\0",
    };
    phrase.as_ptr().cast()
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    #![allow(
        unsafe_code,
        clippy::unwrap_used,
        clippy::panic,
        clippy::indexing_slicing,
        reason = "tests cross the boundary and fail by panicking"
    )]

    use core::ffi::CStr;

    use super::*;

    #[test]
    fn the_build_describes_itself() {
        // SAFETY: the entry point returns a static NUL-terminated string.
        let text = unsafe { CStr::from_ptr(ts_build_info()) }
            .to_str()
            .unwrap_or_else(|e| panic!("{e}"));
        let info: serde_json::Value = serde_json::from_str(text).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(info["abi"], TS_ABI_VERSION);
        assert_eq!(info["sdk"], SDK_VERSION);
        assert_eq!(info["catalogue"], 1);
        assert!(info["target"].as_str().is_some_and(|t| t.contains('-')));
        assert!(matches!(info["dirty"], serde_json::Value::Bool(_)));
        assert!(
            info["rustc"]
                .as_str()
                .is_some_and(|r| r.starts_with("rustc"))
        );
    }

    #[test]
    fn the_static_answers_read_back() {
        assert_eq!(ts_abi_version(), TS_ABI_VERSION);
        // SAFETY: static NUL-terminated strings.
        let (version, profile, message, unknown) = unsafe {
            (
                CStr::from_ptr(ts_sdk_version()),
                CStr::from_ptr(ts_default_profile()),
                CStr::from_ptr(ts_status_message(Status::Provider.code())),
                CStr::from_ptr(ts_status_message(7)),
            )
        };
        assert_eq!(version.to_str().unwrap(), env!("CARGO_PKG_VERSION"));
        assert_eq!(
            profile.to_str().unwrap(),
            teistro_core::settings::DEFAULT_PROFILE
        );
        assert_eq!(message.to_str().unwrap(), Status::Provider.phrase());
        assert_eq!(unknown.to_str().unwrap(), "unknown status");
        assert_eq!(ts_catalogue_version(), 1);
        for status in [Status::Ok, Status::InvalidArg, Status::Internal] {
            // SAFETY: a static string.
            let phrase = unsafe { CStr::from_ptr(ts_status_message(status.code())) };
            assert_eq!(phrase.to_str().unwrap(), status.phrase());
        }
    }
}
