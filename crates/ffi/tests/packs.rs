//! The change pack and the sunrise pack at the C ABI
//! (`03-design/change-packs.md`, `03-design/sunrise-packs.md`): a signed
//! pack of the context's own sky is loaded and named, and a refused one
//! leaves the context as it was. The packs are written here, and signed
//! with a key made from a fixed seed, since a pack is of one library's sky.

#![cfg(all(feature = "signed-packs", feature = "builtin-ephemeris"))]
#![allow(
    unsafe_code,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "tests cross the boundary and fail by panicking"
)]

use ed25519_dalek::{Signer as _, SigningKey};
use teistro::CalendarDate;
use teistro::catalogue::Calendar;
use teistro::quantity::{Altitude, Latitude, Longitude, Place};
use teistro_core::Status;
use teistro_ffi::context::{TsContext, TsEphemeris};
use teistro_ffi::packs::{
    ts_almanac_change_pack, ts_almanac_load_change_pack, ts_almanac_load_sunrise_pack,
    ts_almanac_sunrise_pack,
};
use teistro_ffi::string::TsString;

mod common;

use common::{Ctx, owned};

type Read = unsafe extern "C" fn(*const TsContext, *mut TsString) -> Status;
type Load = unsafe extern "C" fn(
    *const TsContext,
    *const u8,
    usize,
    *const u8,
    usize,
    *const u8,
    usize,
    *mut TsString,
) -> Status;

fn held(ctx: &Ctx, read: Read) -> String {
    let mut out = TsString::empty();
    // SAFETY: a live context and a writable slot.
    assert_eq!(unsafe { read(ctx.handle, &raw mut out) }, Status::Ok);
    owned(out)
}

fn load(
    ctx: &Ctx,
    door: Load,
    pack: &[u8],
    signature: &[u8],
    key: &[u8],
) -> Result<String, String> {
    let mut out = TsString::empty();
    // SAFETY: a live context, readable ranges and a writable slot.
    let status = unsafe {
        door(
            ctx.handle,
            pack.as_ptr(),
            pack.len(),
            signature.as_ptr(),
            signature.len(),
            key.as_ptr(),
            key.len(),
            &raw mut out,
        )
    };
    if status == Status::Ok {
        return Ok(owned(out));
    }
    assert_eq!(status, Status::InvalidArg);
    Err(ctx.last_error().2.unwrap())
}

/// One door's whole contract over a pack of the default sky.
fn holds(read: Read, door: Load, pack: &[u8]) -> serde_json::Value {
    let signer = SigningKey::from_bytes(&[7; 32]);
    let key = signer.verifying_key().to_bytes();
    let signature = signer.sign(pack).to_bytes();
    let ctx = Ctx::with_ephemeris(0, TsEphemeris::Builtin, None, None, None).unwrap();
    assert_eq!(held(&ctx, read), "null");

    let mut altered = pack.to_vec();
    *altered.last_mut().unwrap() ^= 1;
    let refused = load(&ctx, door, &altered, &signature, &key);
    assert_eq!(refused, Err("signature".to_owned()));
    let unsigned = signer.sign(b"no pack").to_bytes();
    let refused = load(&ctx, door, b"no pack", &unsigned, &key);
    assert_eq!(refused, Err("format".to_owned()));
    assert_eq!(held(&ctx, read), "null", "a refused pack changes nothing");

    let answered = load(&ctx, door, pack, &signature, &key).unwrap();
    assert_eq!(held(&ctx, read), answered);
    serde_json::from_str(&answered).unwrap()
}

fn publisher() -> teistro::Context {
    teistro::Context::builder()
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .unwrap()
}

#[test]
fn a_signed_change_pack_is_loaded_and_named() {
    let run = teistro::Interval::literal(2_460_310.5, 2_460_314.5);
    let pack = publisher().almanac().write_change_pack(run).unwrap();
    let info = holds(
        ts_almanac_change_pack,
        ts_almanac_load_change_pack,
        &pack.to_bytes(),
    );
    assert_eq!(info["hash"], pack.hash().to_string());
    assert_eq!(info["run"]["from"], 2_460_310.5);
    assert_eq!(info["run"]["to"], 2_460_314.5);
}

#[test]
fn a_signed_sunrise_pack_is_loaded_and_named() {
    let day = |day| CalendarDate::defined(Calendar::Gregorian, 2024, 1, day);
    let place = Place::new(
        Latitude::literal(27.7172),
        Longitude::literal(85.324),
        Altitude::literal(1_300.0),
    );
    let pack = publisher()
        .almanac()
        .write_sunrise_pack(&[place], &day(1), &day(3))
        .unwrap();
    let info = holds(
        ts_almanac_sunrise_pack,
        ts_almanac_load_sunrise_pack,
        &pack.to_bytes(),
    );
    assert_eq!(info["hash"], pack.hash().to_string());
    assert_eq!(info["places"], 1);
}
