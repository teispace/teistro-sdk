//! The change pack and the sunrise pack at the C boundary
//! (`03-design/change-packs.md` §4, `03-design/sunrise-packs.md` §4): the
//! almanac's own work done once by a publisher and read by an app.
//!
//! A pack crosses only signed. It changes no value, only how soon a day is
//! answered, so nothing else here names one; the two reads say which packs
//! a context holds.
#![allow(
    unsafe_code,
    reason = "the C boundary: every block carries a SAFETY comment"
)]

use teistro_core::error::{Error, Status};

use crate::context::TsContext;
use crate::family::in_family;
use crate::string::TsString;
use crate::support::{bytes, with_context, write_plain};

/// Answers what `held` reads off the almanac, as canonical JSON.
///
/// # Safety
///
/// As the entry point calling it: `context` a live handle, `out_json`
/// valid for a write.
unsafe fn answered<A: serde::Serialize>(
    context: *const TsContext,
    out_json: *mut TsString,
    held: impl FnOnce(teistro::AlmanacArea<'_>) -> Result<A, Error>,
) -> Status {
    with_context(context, |ctx| {
        let answer = held(ctx.sdk().almanac())?;
        let json = TsString::from_string(teistro_core::envelope::canonical_json(&answer));
        // SAFETY: this function's contract, the entry point's.
        unsafe { write_plain(out_json, "out_json", json) }
    })
}

/// Answers what `door` holds after it reads a signed pack: `ranges` are the
/// pack, its signature and the publisher's key, each a pointer and length.
///
/// # Safety
///
/// As [`answered`]; each range valid for its length's reads.
unsafe fn loaded<A: serde::Serialize>(
    context: *const TsContext,
    ranges: [(*const u8, usize); 3],
    out_json: *mut TsString,
    door: impl FnOnce(teistro::AlmanacArea<'_>, &[u8], &[u8], &[u8]) -> Result<A, Error>,
) -> Status {
    let [pack, signature, key] = ranges;
    let load = |almanac: teistro::AlmanacArea<'_>| {
        // SAFETY: this function's contract, the entry point's.
        let pack = unsafe { bytes(pack.0, pack.1, "pack") }?;
        // SAFETY: as above.
        let signature = unsafe { bytes(signature.0, signature.1, "signature") }?;
        // SAFETY: as above.
        let key = unsafe { bytes(key.0, key.1, "key") }?;
        door(almanac, pack, signature, key)
    };
    // SAFETY: this function's contract, the entry point's.
    unsafe { answered(context, out_json, load) }
}

/// The change pack this context's almanac reads, as canonical JSON
/// `{run: {from, to}, sky, hash}`, or `null` when it holds none. `run` is
/// the UTC Julian days the pack holds (a day outside it is computed), `sky`
/// the hash of the sky it was written over and `hash` the SHA-256 of its
/// bytes.
///
/// ```
/// # use teistro_ffi::context::{OptionTexts, TsContext};
/// #
/// # let ctx = TsContext::build(&OptionTexts::default(), teistro::Ephemeris::None)?;
/// use teistro_core::Status;
/// use teistro_ffi::packs::ts_almanac_change_pack;
/// use teistro_ffi::string::{TsString, ts_string_free};
///
/// let mut out = TsString::empty();
/// // SAFETY: a live context and a writable slot.
/// assert_eq!(unsafe { ts_almanac_change_pack(&raw const ctx, &raw mut out) }, Status::Ok);
/// assert_eq!(out.len, "null".len());
/// // SAFETY: a descriptor the library wrote, freed once.
/// unsafe { ts_string_free(&raw mut out) };
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Safety
///
/// `context` must be a live handle; `out_json` valid for a write.
#[cfg_attr(not(test), unsafe(no_mangle))]
pub unsafe extern "C" fn ts_almanac_change_pack(
    context: *const TsContext,
    out_json: *mut TsString,
) -> Status {
    // SAFETY: the entry point's contract.
    unsafe { answered(context, out_json, |almanac| Ok(almanac.change_pack())) }
}

/// The sunrise pack this context's days read, as canonical JSON
/// `{run: {from, to}, places, sky, hash}`, or `null` when it holds none.
/// `run` is as `ts_almanac_change_pack`'s, at the prime meridian, and
/// `places` how many places the pack holds: another place's sunrises are
/// computed.
///
/// ```
/// # use teistro_ffi::context::{OptionTexts, TsContext};
/// #
/// # let ctx = TsContext::build(&OptionTexts::default(), teistro::Ephemeris::None)?;
/// use teistro_core::Status;
/// use teistro_ffi::packs::ts_almanac_sunrise_pack;
/// use teistro_ffi::string::{TsString, ts_string_free};
///
/// let mut out = TsString::empty();
/// // SAFETY: a live context and a writable slot.
/// assert_eq!(unsafe { ts_almanac_sunrise_pack(&raw const ctx, &raw mut out) }, Status::Ok);
/// assert_eq!(out.len, "null".len());
/// // SAFETY: a descriptor the library wrote, freed once.
/// unsafe { ts_string_free(&raw mut out) };
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Safety
///
/// `context` must be a live handle; `out_json` valid for a write.
#[cfg_attr(not(test), unsafe(no_mangle))]
pub unsafe extern "C" fn ts_almanac_sunrise_pack(
    context: *const TsContext,
    out_json: *mut TsString,
) -> Status {
    // SAFETY: the entry point's contract.
    unsafe { answered(context, out_json, |almanac| Ok(almanac.sunrise_pack())) }
}

/// Verifies a signed change pack and puts it under this context's almanac,
/// in place of any it had, answering what `ts_almanac_change_pack` then
/// does. `pack` is the file's exact bytes, `signature` the publisher's
/// detached Ed25519 signature over them (64 bytes) and `key` the
/// publisher's public key (32 bytes), which the caller fixes at its own
/// build: the library embeds none. A refused pack leaves the context as it
/// was.
///
/// A key that is no curve point is `INVALID_ARG` on `key`; a signature
/// that is not 64 bytes or does not verify, `INVALID_ARG` on `signature`;
/// bytes that are not a pack, `INVALID_ARG` on the part that is wrong
/// (`format`, `hash`); a pack of another sky than this context's,
/// `INVALID_ARG` on `sky`; a context with no ephemeris, or a build without
/// `signed-packs`, `CAPABILITY`.
///
/// ```
/// # use teistro_ffi::context::{OptionTexts, TsContext};
/// #
/// # let ctx = TsContext::build(&OptionTexts::default(), teistro::Ephemeris::None)?;
/// use teistro_core::Status;
/// use teistro_ffi::packs::ts_almanac_load_change_pack;
/// use teistro_ffi::string::TsString;
///
/// // A key with no curve point is refused, and nothing is read; a build
/// // without `signed-packs` refuses the call itself.
/// let (pack, signature) = (b"", [0_u8; 64]);
/// let mut key = [0_u8; 32];
/// key[0] = 2;
/// let mut out = TsString::empty();
/// // SAFETY: a live context, readable bytes and a writable slot.
/// let status = unsafe {
///     ts_almanac_load_change_pack(
///         &raw const ctx,
///         pack.as_ptr(), pack.len(),
///         signature.as_ptr(), signature.len(),
///         key.as_ptr(), key.len(),
///         &raw mut out,
///     )
/// };
/// assert!(matches!(status, Status::InvalidArg | Status::Capability));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Safety
///
/// `context` must be a live handle; `pack`, `signature` and `key` valid
/// for their lengths' reads; `out_json` valid for a write.
#[cfg_attr(not(test), unsafe(no_mangle))]
#[allow(
    clippy::too_many_arguments,
    reason = "three byte ranges cross the C boundary as pointer and length each"
)]
pub unsafe extern "C" fn ts_almanac_load_change_pack(
    context: *const TsContext,
    pack: *const u8,
    pack_len: usize,
    signature: *const u8,
    signature_len: usize,
    key: *const u8,
    key_len: usize,
    out_json: *mut TsString,
) -> Status {
    let ranges = [(pack, pack_len), (signature, signature_len), (key, key_len)];
    let door = |almanac: teistro::AlmanacArea<'_>, pack: &[u8], signature: &[u8], key: &[u8]| {
        let held: Result<teistro::ChangePackInfo, Error> =
            in_family!("signed-packs", [almanac, pack, signature, key], {
                almanac.load_change_pack(pack, signature, key)
            });
        held
    };
    // SAFETY: the entry point's contract.
    unsafe { loaded(context, ranges, out_json, door) }
}

/// Verifies a signed sunrise pack and puts it under this context's days,
/// beside a change pack and in place of any sunrise pack it had, answering
/// what `ts_almanac_sunrise_pack` then does. The bytes, the signature, the
/// key and every refusal are `ts_almanac_load_change_pack`'s, `sky` naming
/// a pack of another sky, sunrise convention or horizon than this
/// context's.
///
/// ```
/// # use teistro_ffi::context::{OptionTexts, TsContext};
/// #
/// # let ctx = TsContext::build(&OptionTexts::default(), teistro::Ephemeris::None)?;
/// use teistro_core::Status;
/// use teistro_ffi::packs::ts_almanac_load_sunrise_pack;
/// use teistro_ffi::string::TsString;
///
/// // As a change pack, a key with no curve point is refused.
/// let (pack, signature) = (b"", [0_u8; 64]);
/// let mut key = [0_u8; 32];
/// key[0] = 2;
/// let mut out = TsString::empty();
/// // SAFETY: a live context, readable bytes and a writable slot.
/// let status = unsafe {
///     ts_almanac_load_sunrise_pack(
///         &raw const ctx,
///         pack.as_ptr(), pack.len(),
///         signature.as_ptr(), signature.len(),
///         key.as_ptr(), key.len(),
///         &raw mut out,
///     )
/// };
/// assert!(matches!(status, Status::InvalidArg | Status::Capability));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Safety
///
/// `context` must be a live handle; `pack`, `signature` and `key` valid
/// for their lengths' reads; `out_json` valid for a write.
#[cfg_attr(not(test), unsafe(no_mangle))]
#[allow(
    clippy::too_many_arguments,
    reason = "three byte ranges cross the C boundary as pointer and length each"
)]
pub unsafe extern "C" fn ts_almanac_load_sunrise_pack(
    context: *const TsContext,
    pack: *const u8,
    pack_len: usize,
    signature: *const u8,
    signature_len: usize,
    key: *const u8,
    key_len: usize,
    out_json: *mut TsString,
) -> Status {
    let ranges = [(pack, pack_len), (signature, signature_len), (key, key_len)];
    let door = |almanac: teistro::AlmanacArea<'_>, pack: &[u8], signature: &[u8], key: &[u8]| {
        let held: Result<teistro::SunrisePackInfo, Error> =
            in_family!("signed-packs", [almanac, pack, signature, key], {
                almanac.load_sunrise_pack(pack, signature, key)
            });
        held
    };
    // SAFETY: the entry point's contract.
    unsafe { loaded(context, ranges, out_json, door) }
}
