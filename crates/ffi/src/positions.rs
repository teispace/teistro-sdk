//! Positions over the ephemeris port at the boundary: the port's own C
//! request, completed into the requested frame by the astronomy layer,
//! returned as a result blob with the steps that produced it and the
//! provenance envelope (`docs/03-design/ephemeris-port-and-adapters.md`).

#![allow(
    unsafe_code,
    reason = "the C boundary: every block carries a SAFETY comment"
)]

use teistro_astro::completion::{Completed, CompletionError};
use teistro_core::Status;
use teistro_core::envelope::{Provenance, canonical_json};
use teistro_core::error::Error;
use teistro_idl::blob::{ColumnData, Writer};
use teistro_port_ephemeris::{DecodedRequest, PositionRequestC, ProviderError};

use core::ffi::c_char;

use crate::blob::TsBlob;
use crate::context::TsContext;
use crate::schemas;
use crate::string::TsString;
use crate::support::{with_context, write_plain};

/// Positions over a grid of instants and bodies in the requested frame:
/// the provider answers in the frame it can, the SDK completes the rest
/// under the profile's override policy, and every step is stamped. A
/// context without an ephemeris is `CAPABILITY`; a provider failure is
/// `PROVIDER` with the provider's own code in the last error.
///
/// `api: blob=positions`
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
/// use teistro_ffi::positions::ts_positions;
/// use teistro_idl::blob::Reader;
/// use teistro_port_ephemeris::vtable::{ConventionsC, ObserverC};
/// use teistro_port_ephemeris::{Body, Frame, PositionRequestC, TimeScale};
///
/// // The Sun at J2000.0, apparent and tropical.
/// let (jds, bodies) = ([2_451_545.0], [Body::Sun.id()]);
/// let request = PositionRequestC {
///     struct_size: u32::try_from(size_of::<PositionRequestC>())?,
///     scale: TimeScale::Tt.id(), frame_bits: Frame::CANONICAL.to_bits(),
///     speeds: 1, has_observer: 0, sweep: 0, reserved: [0; 1],
///     observer: ObserverC::default(),
///     jds: jds.as_ptr(), jd_count: jds.len(), bodies: bodies.as_ptr(), body_count: bodies.len(),
///     conventions: ConventionsC::default(),
/// };
/// let mut blob = TsBlob::empty();
/// // SAFETY: a live context, a sized request and a writable slot.
/// assert_eq!(unsafe { ts_positions(&raw const ctx, &raw const request, &raw mut blob) }, Status::Ok);
/// let bytes = bytes(blob);
/// let schema = teistro_ffi::schemas::positions();
/// let reader = Reader::parse(&bytes, &schema)?;
/// let sun = reader.column("cells", "lon")?[0].as_f64();
/// assert!((280.0..281.0).contains(&sun), "{sun}");
/// # }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Safety
///
/// `context` must be a live handle; `request` valid for a read, with its
/// instants and body ids valid for the counts it states; `out_blob` valid
/// for a write.
#[cfg_attr(not(test), unsafe(no_mangle))]
pub unsafe extern "C" fn ts_positions(
    context: *const TsContext,
    request: *const PositionRequestC,
    out_blob: *mut TsBlob,
) -> Status {
    with_context(context, |ctx| {
        if request.is_null() {
            return Err(crate::support::null("request"));
        }
        // SAFETY: non-null; the caller promises a readable request whose
        // arrays hold the counts it states.
        let decoded = unsafe { (*request).decode() }?;
        let completion = ctx.sdk().completion()?;
        let completed = match completion.positions(&decoded.request()) {
            Ok(completed) => completed,
            Err(error) => {
                if let CompletionError::Provider {
                    error: ProviderError::Provider { code, .. },
                } = &error
                {
                    ctx.set_provider_code(*code);
                }
                return Err(error.into());
            }
        };
        let provenance = ctx
            .sdk()
            .positions_provenance(&decoded.request(), &completed);
        let encoded = encode(&decoded, &completed, &provenance)?;
        // SAFETY: the entry point's contract.
        unsafe { write_plain(out_blob, "out_blob", TsBlob::from_vec(encoded)) }
    })
}

/// Positions in any frame as JSON (SR-111 step 4,
/// `03-design/frame-knobs.md` §4): the record twin of [`ts_positions`]
/// for a caller that speaks JSON, answered with `{value, provenance}` as
/// canonical JSON, `value` the completed columns and the steps applied.
///
/// `request_json` is `{"instants", "scale", "bodies", "frame",
/// "latitudeDeg", "longitudeDeg", "altitudeM", "speeds"}`: Julian days on
/// `scale` (`UT1` when left out, or `TT`), body keys each named once, the
/// frame's `centre`, `equinox`, `coordinates`, `zodiac` and `corrections`
/// (each the profile's when left out, the zodiac tropical), the place a
/// topocentric centre reads, and whether speeds are wanted (yes when left
/// out). A record it cannot read is `INVALID_ARG`, named under
/// `positions`; a context without an ephemeris is `CAPABILITY`.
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
/// use teistro_ffi::positions::ts_frame_positions;
/// use teistro_ffi::string::TsString;
///
/// // The Sun at J2000.0 in right ascension, on the mean equator of J2000.
/// let request = c"{\"instants\": [2451545.0], \"scale\": \"TT\", \"bodies\": [\"SUN\"], \"frame\": {\"equinox\": \"J2000\", \"coordinates\": \"EQUATORIAL\"}}";
/// let mut out = TsString::empty();
/// // SAFETY: a live context, a NUL-terminated request and a writable slot.
/// let status = unsafe { ts_frame_positions(&raw const ctx, request.as_ptr(), &raw mut out) };
/// assert_eq!(status, Status::Ok);
/// let answer: serde_json::Value = serde_json::from_str(&owned(out))?;
/// let ra = answer["value"]["columns"]["lon"][0].as_f64().ok_or("a right ascension")?;
/// assert!((281.0..282.0).contains(&ra), "{ra}");
/// # }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Safety
///
/// `context` must be a live handle; `request_json` NUL-terminated;
/// `out_json` valid for a write.
#[cfg_attr(not(test), unsafe(no_mangle))]
pub unsafe extern "C" fn ts_frame_positions(
    context: *const TsContext,
    request_json: *const c_char,
    out_json: *mut TsString,
) -> Status {
    with_context(context, |ctx| {
        // SAFETY: the entry point's contract.
        let asked = teistro::FramePositionsRequest::from_json(unsafe {
            crate::support::text(request_json, "request_json")
        }?)?;
        let answer = ctx.sdk().frame().positions(&asked)?;
        let json = TsString::from_string(canonical_json(&answer));
        // SAFETY: the entry point's contract.
        unsafe { write_plain(out_json, "out_json", json) }
    })
}

fn encode(
    decoded: &DecodedRequest<'_>,
    completed: &Completed,
    provenance: &Provenance,
) -> Result<Vec<u8>, Error> {
    let columns = &completed.columns;
    let schema = schemas::positions();
    let mut writer = Writer::new(&schema);
    let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
    let bodies: Vec<u16> = decoded.bodies.iter().map(|b| b.id()).collect();
    let status: Vec<i32> = columns.status.iter().map(|s| s.code()).collect();
    let source: Vec<u32> = columns.source.iter().map(|s| s.to_bits()).collect();
    let steps = serde_json::to_string(&completed.steps).unwrap_or_else(|_| String::from("[]"));
    (|| {
        writer.fixed(
            "summary",
            &[
                columns.frame.to_bits().into(),
                count(columns.jd_count).into(),
                count(columns.body_count).into(),
                decoded.scale.id().into(),
            ],
        )?;
        writer.columns(
            "instants",
            decoded.jds.len(),
            &[ColumnData::F64(decoded.jds)],
        )?;
        writer.columns("bodies", bodies.len(), &[ColumnData::U16(&bodies)])?;
        writer.columns(
            "cells",
            columns.len(),
            &[
                ColumnData::F64(&columns.lon),
                ColumnData::F64(&columns.lat),
                ColumnData::F64(&columns.dist),
                ColumnData::F64(&columns.lon_speed),
                ColumnData::F64(&columns.lat_speed),
                ColumnData::F64(&columns.dist_speed),
                ColumnData::I32(&status),
                ColumnData::U32(&source),
            ],
        )?;
        writer.bytes("steps", steps.as_bytes())?;
        writer.bytes("provenance_json", canonical_json(provenance).as_bytes())?;
        writer.finish()
    })()
    .map_err(|e| Error::internal(format!("the positions blob did not encode: {e}")))
}
