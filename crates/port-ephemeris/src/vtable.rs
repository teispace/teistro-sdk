//! The port as a C vtable, so a native engine, a licensed library's shim
//! and a binding's host object are one shape to the SDK
//! (`docs/03-design/ephemeris-port-and-adapters.md`, §6). Two directions:
//! [`VtableProvider`] drives any vtable through the Rust trait, and
//! [`Exported`] presents any Rust provider as a vtable. The crate's only
//! unsafe code lives here, one SAFETY comment per block.
//!
//! Every struct that crosses carries `struct_size` so that either side can
//! be older; columns are caller-allocated, so a provider writes into the
//! SDK's vectors and never allocates for it.

#![allow(unsafe_code, reason = "the C boundary of the port")]

use core::any::Any;
use core::ffi::{CStr, c_char, c_void};
use core::ptr;
use std::ffi::CString;
use std::sync::Arc;

use teistro_core::catalogue::Ayanamsha;
use teistro_core::quantity::{JulianDay, Place, Ut1};
use teistro_core::settings::{
    Atmosphere, AyanamshaBasis, Dip, DiscSize, HorizonModel, Radii, RefractionFormula,
    RisingLatitude,
};

use crate::angles::{Angles, AnglesRequest};
use crate::body::{Body, TimeScale};
use crate::capabilities::{
    Astronomy, Capabilities, DataHash, DistanceUnit, Identity, Obliquity, Overrides, SpeedModel,
};
use crate::columns::{CellStatus, PositionColumns, Source, tier_bits, tier_from_bits};
use crate::conventions::{Conventions, DeltaTBand, DeltaTEstimate, DeltaTModel, Models, index_of};
use crate::crossing::{CrossingRequest, Direction, Event, Lattice, Quantity};
use crate::error::ProviderError;
use crate::frame::Frame;
use crate::horizon::{DiscPoint, Horizon, HorizonEventKind, HorizonRequest, Refraction};
use crate::provider::{EphemerisProvider, PositionRequest};

/// The ABI version of the vtable layout.
///
/// 5: the ayanamsha override takes the basis asked (SR-100).
/// 6: every question states its conventions (the Delta T model and the
/// precession, nutation, frame bias and sidereal time, [`ConventionsC`]),
/// Delta T answers with its uncertainty ([`DeltaTEstimateC`]), and a
/// horizon request carries its model in full (boundary audit, ranks 2 to
/// 4).
///
/// `api: constant`
pub const VTABLE_ABI_VERSION: u32 = 6;

/// The ayanamsha override's `basis`: the mean value, without the nutation
/// in longitude.
///
/// `api: constant`
pub const AYANAMSHA_BASIS_MEAN: u32 = 0;

/// The ayanamsha override's `basis`: the true value, with the provider's
/// own nutation in longitude added.
///
/// `api: constant`
pub const AYANAMSHA_BASIS_TRUE: u32 = 1;

/// A basis as the vtable carries it, `None` for one this vtable version
/// has no number for (the knob is non-exhaustive).
const fn basis_id(basis: AyanamshaBasis) -> Option<u32> {
    match basis {
        AyanamshaBasis::Mean => Some(AYANAMSHA_BASIS_MEAN),
        AyanamshaBasis::True => Some(AYANAMSHA_BASIS_TRUE),
        _ => None,
    }
}

/// The basis a vtable call names, `None` for a number that names none.
const fn basis_from_id(id: u32) -> Option<AyanamshaBasis> {
    match id {
        AYANAMSHA_BASIS_MEAN => Some(AyanamshaBasis::Mean),
        AYANAMSHA_BASIS_TRUE => Some(AyanamshaBasis::True),
        _ => None,
    }
}

/// The conventions a question is asked under, as they cross: the Delta T
/// model by id ([`DeltaTModel::id`]) with a custom model's seconds, and the
/// four models packed one byte each ([`Models::to_bits`]: precession,
/// nutation, frame bias, sidereal time, each its index among the knob's
/// members).
///
/// ```
/// use teistro_port_ephemeris::vtable::ConventionsC;
/// use teistro_port_ephemeris::{Conventions, DeltaTModel};
///
/// let stated = Conventions::STANDARD.with_delta_t(DeltaTModel::Custom { seconds: 69.2 });
/// let c = ConventionsC::of(stated);
/// assert_eq!((c.delta_t_model, c.models, c.delta_t_seconds), (3, 0, 69.2));
/// assert_eq!(c.conventions(), Some(stated));
/// // Zeroed is the standard conventions.
/// assert_eq!(ConventionsC::default().conventions(), Some(Conventions::STANDARD));
/// ```
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ConventionsC {
    /// The Delta T model: 0 the SDK's table then Morrison and Stephenson,
    /// 1 Espenak and Meeus 2006, 2 Stephenson, Morrison and Hohenkerk
    /// 2016, 3 a custom value.
    /// `api: example=0`
    pub delta_t_model: u8,
    /// Reserved, zero.
    pub reserved: [u8; 3],
    /// The precession, nutation, frame bias and sidereal time, one byte
    /// each from the low byte.
    /// `api: example=0`
    pub models: u32,
    /// A custom model's Delta T, seconds; else zero.
    /// `api: unit=s range=[-1000000,1000000] example=69.2`
    pub delta_t_seconds: f64,
}

impl ConventionsC {
    /// The C form of the conventions.
    ///
    /// ```
    /// use teistro_port_ephemeris::Conventions;
    /// use teistro_port_ephemeris::vtable::ConventionsC;
    ///
    /// let c = ConventionsC::of(Conventions::STANDARD);
    /// assert_eq!(c.conventions(), Some(Conventions::STANDARD));
    /// ```
    #[must_use]
    pub fn of(conventions: Conventions) -> ConventionsC {
        ConventionsC {
            delta_t_model: conventions.delta_t.id(),
            reserved: [0; 3],
            models: conventions.models.to_bits(),
            delta_t_seconds: conventions.delta_t.custom_seconds(),
        }
    }

    /// The conventions a C form names, `None` for an id that names none.
    ///
    /// ```
    /// use teistro_port_ephemeris::vtable::ConventionsC;
    ///
    /// // Models that name nothing are no conventions.
    /// let unnamed = ConventionsC { models: u32::MAX, ..ConventionsC::default() };
    /// assert_eq!(unnamed.conventions(), None);
    /// ```
    #[must_use]
    pub fn conventions(&self) -> Option<Conventions> {
        Some(Conventions {
            delta_t: DeltaTModel::from_id(self.delta_t_model, self.delta_t_seconds)?,
            models: Models::from_bits(self.models)?,
        })
    }
}

/// Delta T as it crosses: the value, its one-sigma uncertainty when the
/// model states one, and the band it comes from ([`DeltaTBand::id`]).
///
/// ```
/// use teistro_port_ephemeris::vtable::DeltaTEstimateC;
/// use teistro_port_ephemeris::{DeltaTBand, DeltaTEstimate};
///
/// let estimate = DeltaTEstimate { seconds: 69.2, sigma_seconds: Some(0.1), band: DeltaTBand::Measured };
/// assert_eq!(DeltaTEstimateC::of(estimate).estimate(), Some(estimate));
/// ```
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DeltaTEstimateC {
    /// TT less UT1, seconds.
    /// `api: unit=s range=[-1000000,1000000] example=69.2`
    pub seconds: f64,
    /// The one-sigma uncertainty, seconds; read when `has_sigma` is set.
    /// `api: unit=s range=[0,1000000] example=0.1 present_if=has_sigma`
    pub sigma_seconds: f64,
    /// Whether `sigma_seconds` is stated.
    /// `api: flag`
    pub has_sigma: u8,
    /// The band: 0 unstated, 1 measured, 2 Morrison and Stephenson 2004,
    /// 3 Stephenson, Morrison and Hohenkerk 2016.
    /// `api: example=1`
    pub band: u8,
    /// Reserved, zero.
    pub reserved: [u8; 6],
}

impl DeltaTEstimateC {
    /// The C form of an estimate.
    ///
    /// ```
    /// use teistro_port_ephemeris::{DeltaTBand, DeltaTEstimate};
    /// use teistro_port_ephemeris::vtable::DeltaTEstimateC;
    ///
    /// let estimate = DeltaTEstimate { seconds: 69.2, sigma_seconds: None, band: DeltaTBand::Unstated };
    /// let c = DeltaTEstimateC::of(estimate);
    /// assert_eq!((c.seconds, c.has_sigma), (69.2, 0));
    /// assert_eq!(c.estimate(), Some(estimate));
    /// ```
    #[must_use]
    pub fn of(estimate: DeltaTEstimate) -> DeltaTEstimateC {
        DeltaTEstimateC {
            seconds: estimate.seconds,
            sigma_seconds: estimate.sigma_seconds.unwrap_or(0.0),
            has_sigma: u8::from(estimate.sigma_seconds.is_some()),
            band: estimate.band.id(),
            reserved: [0; 6],
        }
    }

    /// The estimate a C form names, `None` for a band that names none.
    ///
    /// ```
    /// use teistro_port_ephemeris::vtable::DeltaTEstimateC;
    ///
    /// // A band id that names none is no estimate.
    /// assert_eq!(DeltaTEstimateC { band: 9, ..DeltaTEstimateC::default() }.estimate(), None);
    /// ```
    #[must_use]
    pub fn estimate(&self) -> Option<DeltaTEstimate> {
        Some(DeltaTEstimate {
            seconds: self.seconds,
            sigma_seconds: (self.has_sigma != 0).then_some(self.sigma_seconds),
            band: DeltaTBand::from_id(self.band)?,
        })
    }
}

/// What a vtable function returns: `0` for success, and one of these for
/// a failure the port names. A provider's own code stays outside them
/// ([`ProviderError::RESERVED_CODES`]), so a binding that implements a
/// provider need never write a number.
///
/// ```
/// use teistro_port_ephemeris::{ProviderCode, ProviderError};
///
/// assert_eq!(ProviderCode::Unsupported as i32, -1);
/// assert_eq!(ProviderError::unsupported("positions").code(), ProviderCode::Unsupported as i32);
/// ```
#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ProviderCode {
    /// The call succeeded.
    Ok = 0,
    /// The operation, the frame or the option is not implemented by this
    /// provider. A provider that cannot answer in the frame asked for
    /// says so with this, and the SDK asks again in the provider's own
    /// frame and completes the rest itself.
    Unsupported = -1,
    /// The instant is outside the provider's coverage.
    OutOfRange = -2,
    /// A data file the provider needs is missing.
    DataMissing = -3,
    /// The provider refused rather than answer with something else.
    Refused = -4,
    /// The request is malformed.
    Invalid = -5,
}

/// A C observer: degrees and metres, validated into a [`Place`] on the
/// way in.
///
/// ```
/// use teistro_port_ephemeris::vtable::{ConventionsC, ObserverC, PositionColumnsC, PositionRequestC};
/// use teistro_port_ephemeris::{Body, CellStatus, Exported, Frame, TestProvider, TimeScale};
///
/// let exported = Exported::new(TestProvider::new());
/// let vtable = Exported::<TestProvider>::vtable();
/// let (jds, bodies) = ([2_451_545.0, 1.0e9], [Body::Sun.id()]);
/// let request = PositionRequestC {
///     struct_size: u32::try_from(size_of::<PositionRequestC>()).unwrap(),
///     scale: TimeScale::Ut1.id(),
///     frame_bits: Frame::CANONICAL.to_bits(),
///     speeds: 1,
///     has_observer: 0,
///     sweep: 0,
///     reserved: [0; 1],
///     observer: ObserverC { longitude_deg: 0.0, latitude_deg: 0.0, altitude_m: 0.0 },
///     jds: jds.as_ptr(),
///     jd_count: jds.len(),
///     bodies: bodies.as_ptr(),
///     body_count: bodies.len(),
///     conventions: ConventionsC::default(),
/// };
/// // Caller-owned columns, one cell per instant and body.
/// let (mut lon, mut lat, mut dist) = ([0.0; 2], [0.0; 2], [0.0; 2]);
/// let (mut lon_speed, mut lat_speed, mut dist_speed) = ([0.0; 2], [0.0; 2], [0.0; 2]);
/// let (mut status, mut source) = ([0i32; 2], [0u32; 2]);
/// let mut columns = PositionColumnsC {
///     struct_size: u32::try_from(size_of::<PositionColumnsC>()).unwrap(),
///     frame_bits: 0,
///     lon: lon.as_mut_ptr(),
///     lat: lat.as_mut_ptr(),
///     dist: dist.as_mut_ptr(),
///     lon_speed: lon_speed.as_mut_ptr(),
///     lat_speed: lat_speed.as_mut_ptr(),
///     dist_speed: dist_speed.as_mut_ptr(),
///     status: status.as_mut_ptr(),
///     source: source.as_mut_ptr(),
///     capacity: 2,
/// };
/// let positions = vtable.positions.unwrap();
/// // SAFETY: `user_data` is the live box this vtable was made for, and every
/// // pointer is valid for the lengths the structs give.
/// let code = unsafe { positions(exported.user_data(), &request, &mut columns) };
/// assert_eq!(code, 0);
/// assert_eq!(status, [CellStatus::Ok.code(), CellStatus::OutOfRange.code()]);
/// assert!((0.0..360.0).contains(&lon[0]));
///
/// ```
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct ObserverC {
    /// Degrees, east positive.
    /// `api: unit=deg range=[-180,180] brand=longitude example=85.3240`
    pub longitude_deg: f64,
    /// Degrees, north positive.
    /// `api: unit=deg range=[-90,90] brand=latitude example=27.7172`
    pub latitude_deg: f64,
    /// Metres above sea level.
    /// `api: unit=m range=[-500,12000] brand=altitude example=1400`
    pub altitude_m: f64,
}

impl ObserverC {
    fn of(place: Place) -> ObserverC {
        ObserverC {
            longitude_deg: place.longitude.get(),
            latitude_deg: place.latitude.get(),
            altitude_m: place.altitude.get(),
        }
    }

    fn place(self) -> Result<Place, ProviderError> {
        Place::try_from_degrees(self.latitude_deg, self.longitude_deg, self.altitude_m)
            .map_err(|error| ProviderError::invalid(error.to_string()))
    }
}

/// A C position request over a grid.
///
/// ```
/// use teistro_port_ephemeris::vtable::{ConventionsC, ObserverC, PositionColumnsC, PositionRequestC};
/// use teistro_port_ephemeris::{Body, CellStatus, Exported, Frame, TestProvider, TimeScale};
///
/// let exported = Exported::new(TestProvider::new());
/// let vtable = Exported::<TestProvider>::vtable();
/// let (jds, bodies) = ([2_451_545.0, 1.0e9], [Body::Sun.id()]);
/// let request = PositionRequestC {
///     struct_size: u32::try_from(size_of::<PositionRequestC>()).unwrap(),
///     scale: TimeScale::Ut1.id(),
///     frame_bits: Frame::CANONICAL.to_bits(),
///     speeds: 1,
///     has_observer: 0,
///     sweep: 0,
///     reserved: [0; 1],
///     observer: ObserverC { longitude_deg: 0.0, latitude_deg: 0.0, altitude_m: 0.0 },
///     jds: jds.as_ptr(),
///     jd_count: jds.len(),
///     bodies: bodies.as_ptr(),
///     body_count: bodies.len(),
///     conventions: ConventionsC::default(),
/// };
/// // Caller-owned columns, one cell per instant and body.
/// let (mut lon, mut lat, mut dist) = ([0.0; 2], [0.0; 2], [0.0; 2]);
/// let (mut lon_speed, mut lat_speed, mut dist_speed) = ([0.0; 2], [0.0; 2], [0.0; 2]);
/// let (mut status, mut source) = ([0i32; 2], [0u32; 2]);
/// let mut columns = PositionColumnsC {
///     struct_size: u32::try_from(size_of::<PositionColumnsC>()).unwrap(),
///     frame_bits: 0,
///     lon: lon.as_mut_ptr(),
///     lat: lat.as_mut_ptr(),
///     dist: dist.as_mut_ptr(),
///     lon_speed: lon_speed.as_mut_ptr(),
///     lat_speed: lat_speed.as_mut_ptr(),
///     dist_speed: dist_speed.as_mut_ptr(),
///     status: status.as_mut_ptr(),
///     source: source.as_mut_ptr(),
///     capacity: 2,
/// };
/// let positions = vtable.positions.unwrap();
/// // SAFETY: `user_data` is the live box this vtable was made for, and every
/// // pointer is valid for the lengths the structs give.
/// let code = unsafe { positions(exported.user_data(), &request, &mut columns) };
/// assert_eq!(code, 0);
/// assert_eq!(status, [CellStatus::Ok.code(), CellStatus::OutOfRange.code()]);
/// // The out-of-range cell's values are left at zero.
/// assert_eq!(lon[1], 0.0);
///
/// ```
#[repr(C)]
#[derive(Debug)]
pub struct PositionRequestC {
    /// `sizeof(PositionRequestC)` as the caller compiled it.
    pub struct_size: u32,
    /// The scale the instants are on.
    /// `api: enum=TimeScale example=0`
    pub scale: u32,
    /// The frame the positions are wanted in, packed; `ts_frame_pack`
    /// builds it from a frame's fields and `ts_frame_unpack` reads it back.
    /// `api: example=0`
    pub frame_bits: u32,
    /// Whether speeds are wanted.
    /// `api: flag example=1`
    pub speeds: u8,
    /// Whether `observer` is set.
    /// `api: flag`
    pub has_observer: u8,
    /// Whether the caller is sweeping: it will ask again at nearby
    /// instants, and a provider may answer from a fit it reuses
    /// (`PositionRequest::sweep`). Taken from the reserved bytes in ABI 6,
    /// so the struct keeps its size; a provider may ignore it.
    /// `api: flag`
    pub sweep: u8,
    /// Reserved, zero.
    pub reserved: [u8; 1],
    /// The observer, which a topocentric frame needs.
    /// `api: present_if=has_observer`
    pub observer: ObserverC,
    /// The instants, on the request's scale.
    /// `api: len=jd_count unit=jd`
    pub jds: *const f64,
    /// How many instants.
    pub jd_count: usize,
    /// The bodies.
    /// `api: len=body_count enum=Body`
    pub bodies: *const u16,
    /// How many bodies.
    pub body_count: usize,
    /// The conventions the positions are computed under. Appended in
    /// ABI 6.
    pub conventions: ConventionsC,
}

/// A C request read into Rust: the instants borrowed from the caller, the
/// bodies decoded from their ids, and the typed fields.
///
/// ```
/// use teistro_port_ephemeris::vtable::{ConventionsC, ObserverC, PositionRequestC};
/// use teistro_port_ephemeris::{Body, Centre, Frame, TimeScale};
///
/// let (jds, bodies) = ([2_451_545.0], [Body::Moon.id()]);
/// let request = PositionRequestC {
///     struct_size: u32::try_from(size_of::<PositionRequestC>()).unwrap(),
///     scale: TimeScale::Tt.id(),
///     frame_bits: Frame::CANONICAL.with_centre(Centre::Topocentric).to_bits(),
///     speeds: 0,
///     has_observer: 1,
///     sweep: 0,
///     reserved: [0; 1],
///     observer: ObserverC { longitude_deg: 85.324, latitude_deg: 27.7172, altitude_m: 1400.0 },
///     jds: jds.as_ptr(),
///     jd_count: jds.len(),
///     bodies: bodies.as_ptr(),
///     body_count: bodies.len(),
///     conventions: ConventionsC::default(),
/// };
/// // SAFETY: both arrays are valid for their counts while `decoded` is used.
/// let decoded = unsafe { request.decode() }?;
/// assert_eq!((decoded.bodies.as_slice(), decoded.scale, decoded.speeds), ([Body::Moon].as_slice(), TimeScale::Tt, false));
/// assert_eq!(decoded.observer.map(|place| place.latitude.get()), Some(27.7172));
/// # Ok::<(), teistro_port_ephemeris::ProviderError>(())
/// ```
#[derive(Debug)]
pub struct DecodedRequest<'a> {
    /// The instants.
    pub jds: &'a [f64],
    /// The bodies.
    pub bodies: Vec<Body>,
    /// The scale.
    pub scale: TimeScale,
    /// The frame.
    pub frame: Frame,
    /// The observer.
    pub observer: Option<Place>,
    /// Whether speeds are wanted.
    pub speeds: bool,
    /// The conventions.
    pub conventions: Conventions,
    /// Whether the caller is sweeping.
    pub sweep: bool,
}

impl DecodedRequest<'_> {
    /// The request as the trait takes it.
    ///
    /// ```
    /// use teistro_port_ephemeris::vtable::{ConventionsC, ObserverC, PositionRequestC};
    /// use teistro_port_ephemeris::{Body, Frame, TimeScale};
    ///
    /// let (jds, bodies) = ([2_451_545.0, 2_451_546.0], [Body::Sun.id(), Body::Moon.id()]);
    /// let request = PositionRequestC {
    ///     struct_size: u32::try_from(size_of::<PositionRequestC>()).unwrap(),
    ///     scale: TimeScale::Ut1.id(),
    ///     frame_bits: Frame::CANONICAL.to_bits(),
    ///     speeds: 1,
    ///     has_observer: 0,
    ///     sweep: 0,
    ///     reserved: [0; 1],
    ///     observer: ObserverC { longitude_deg: 0.0, latitude_deg: 0.0, altitude_m: 0.0 },
    ///     jds: jds.as_ptr(),
    ///     jd_count: jds.len(),
    ///     bodies: bodies.as_ptr(),
    ///     body_count: bodies.len(),
    ///     conventions: ConventionsC::default(),
    /// };
    /// // SAFETY: both arrays outlive `decoded`.
    /// let decoded = unsafe { request.decode() }?;
    /// assert_eq!(decoded.request().cell_count(), 4);
    /// # Ok::<(), teistro_port_ephemeris::ProviderError>(())
    /// ```
    #[must_use]
    pub fn request(&self) -> PositionRequest<'_> {
        PositionRequest {
            jds: self.jds,
            scale: self.scale,
            bodies: &self.bodies,
            frame: self.frame,
            observer: self.observer,
            speeds: self.speeds,
            conventions: self.conventions,
            sweep: self.sweep,
        }
    }
}

impl PositionRequestC {
    /// Reads a C request: the size handshake, the scale and frame ids, the
    /// observer, the instants and the body ids.
    ///
    /// ```
    /// use teistro_port_ephemeris::vtable::{ConventionsC, ObserverC, PositionRequestC};
    /// use teistro_port_ephemeris::{Frame, ProviderError, TimeScale};
    ///
    /// let jds = [2_451_545.0];
    /// // A body id past the port's catalogue.
    /// let bodies = [999u16];
    /// let request = PositionRequestC {
    ///     struct_size: u32::try_from(size_of::<PositionRequestC>()).unwrap(),
    ///     scale: TimeScale::Ut1.id(),
    ///     frame_bits: Frame::CANONICAL.to_bits(),
    ///     speeds: 1,
    ///     has_observer: 0,
    ///     sweep: 0,
    ///     reserved: [0; 1],
    ///     observer: ObserverC { longitude_deg: 0.0, latitude_deg: 0.0, altitude_m: 0.0 },
    ///     jds: jds.as_ptr(),
    ///     jd_count: jds.len(),
    ///     bodies: bodies.as_ptr(),
    ///     body_count: bodies.len(),
    ///     conventions: ConventionsC::default(),
    /// };
    /// // SAFETY: both arrays are valid for their counts.
    /// assert!(matches!(unsafe { request.decode() }, Err(ProviderError::Unsupported { .. })));
    /// // The size handshake: a struct from another header is refused.
    /// let older = PositionRequestC { struct_size: 8, ..request };
    /// // SAFETY: as above.
    /// assert!(matches!(unsafe { older.decode() }, Err(ProviderError::Invalid { .. })));
    /// ```
    ///
    /// # Safety
    ///
    /// `jds` must be null or valid for `jd_count` reads and `bodies` null or
    /// valid for `body_count` reads, for as long as the result is used.
    ///
    /// # Errors
    ///
    /// [`ProviderError::Invalid`] for a wrong size, scale or observer, an
    /// unknown frame, or [`ProviderError::Unsupported`] for a body id the
    /// port does not know.
    pub unsafe fn decode(&self) -> Result<DecodedRequest<'_>, ProviderError> {
        if self.struct_size != size_of_u32::<PositionRequestC>() {
            return Err(ProviderError::invalid(format!(
                "request size {}; this port's is {}",
                self.struct_size,
                size_of_u32::<PositionRequestC>()
            )));
        }
        let scale = TimeScale::from_id(self.scale)
            .ok_or_else(|| ProviderError::invalid(format!("time scale id {}", self.scale)))?;
        let frame = Frame::try_from_bits(self.frame_bits)?;
        let observer = if self.has_observer == 0 {
            None
        } else {
            Some(self.observer.place()?)
        };
        // SAFETY: the caller promises `jd_count` instants and `body_count` ids.
        let (jds, ids) = unsafe {
            (
                slice_or_empty(self.jds, self.jd_count),
                slice_or_empty(self.bodies, self.body_count),
            )
        };
        let bodies: Vec<Body> = ids.iter().filter_map(|id| Body::from_id(*id)).collect();
        if bodies.len() != ids.len() {
            return Err(ProviderError::unsupported("body id"));
        }
        let conventions = self
            .conventions
            .conventions()
            .ok_or_else(|| ProviderError::invalid("conventions id"))?;
        Ok(DecodedRequest {
            jds,
            bodies,
            scale,
            frame,
            observer,
            speeds: self.speeds != 0,
            conventions,
            sweep: self.sweep != 0,
        })
    }
}

/// C columns the provider fills: caller-owned arrays of `capacity` cells,
/// instants outermost.
///
/// `api: role=columns`
///
/// ```
/// use teistro_port_ephemeris::vtable::{ConventionsC, ObserverC, PositionColumnsC, PositionRequestC};
/// use teistro_port_ephemeris::{Body, CellStatus, Exported, Frame, TestProvider, TimeScale};
///
/// let exported = Exported::new(TestProvider::new());
/// let vtable = Exported::<TestProvider>::vtable();
/// let (jds, bodies) = ([2_451_545.0, 1.0e9], [Body::Sun.id()]);
/// let request = PositionRequestC {
///     struct_size: u32::try_from(size_of::<PositionRequestC>()).unwrap(),
///     scale: TimeScale::Ut1.id(),
///     frame_bits: Frame::CANONICAL.to_bits(),
///     speeds: 1,
///     has_observer: 0,
///     sweep: 0,
///     reserved: [0; 1],
///     observer: ObserverC { longitude_deg: 0.0, latitude_deg: 0.0, altitude_m: 0.0 },
///     jds: jds.as_ptr(),
///     jd_count: jds.len(),
///     bodies: bodies.as_ptr(),
///     body_count: bodies.len(),
///     conventions: ConventionsC::default(),
/// };
/// // Caller-owned columns, one cell per instant and body.
/// let (mut lon, mut lat, mut dist) = ([0.0; 2], [0.0; 2], [0.0; 2]);
/// let (mut lon_speed, mut lat_speed, mut dist_speed) = ([0.0; 2], [0.0; 2], [0.0; 2]);
/// let (mut status, mut source) = ([0i32; 2], [0u32; 2]);
/// let mut columns = PositionColumnsC {
///     struct_size: u32::try_from(size_of::<PositionColumnsC>()).unwrap(),
///     frame_bits: 0,
///     lon: lon.as_mut_ptr(),
///     lat: lat.as_mut_ptr(),
///     dist: dist.as_mut_ptr(),
///     lon_speed: lon_speed.as_mut_ptr(),
///     lat_speed: lat_speed.as_mut_ptr(),
///     dist_speed: dist_speed.as_mut_ptr(),
///     status: status.as_mut_ptr(),
///     source: source.as_mut_ptr(),
///     capacity: 2,
/// };
/// let positions = vtable.positions.unwrap();
/// // SAFETY: `user_data` is the live box this vtable was made for, and every
/// // pointer is valid for the lengths the structs give.
/// let code = unsafe { positions(exported.user_data(), &request, &mut columns) };
/// assert_eq!(code, 0);
/// assert_eq!(status, [CellStatus::Ok.code(), CellStatus::OutOfRange.code()]);
/// // The provider says which frame the values are in.
/// assert_eq!(columns.frame_bits, Frame::CANONICAL.to_bits());
///
/// ```
#[repr(C)]
#[derive(Debug)]
pub struct PositionColumnsC {
    /// `sizeof(PositionColumnsC)` as the caller compiled it.
    pub struct_size: u32,
    /// Written by the provider: [`Frame::to_bits`] of the values.
    pub frame_bits: u32,
    /// Longitudes.
    /// `api: len=capacity unit=deg`
    pub lon: *mut f64,
    /// Latitudes.
    /// `api: len=capacity unit=deg`
    pub lat: *mut f64,
    /// Distances.
    /// `api: len=capacity`
    pub dist: *mut f64,
    /// Longitude speeds.
    /// `api: len=capacity unit=deg/day`
    pub lon_speed: *mut f64,
    /// Latitude speeds.
    /// `api: len=capacity unit=deg/day`
    pub lat_speed: *mut f64,
    /// Distance speeds.
    /// `api: len=capacity`
    pub dist_speed: *mut f64,
    /// Per-cell status codes ([`CellStatus::code`]).
    /// `api: len=capacity`
    pub status: *mut i32,
    /// Per-cell sources ([`Source::to_bits`]).
    /// `api: len=capacity`
    pub source: *mut u32,
    /// The number of cells each array holds.
    pub capacity: usize,
}

/// A C obliquity.
///
/// ```
/// use teistro_port_ephemeris::vtable::{ConventionsC, ObliquityC};
/// use teistro_port_ephemeris::{Exported, ProviderCode, TestProvider, TimeScale};
///
/// let exported = Exported::new(TestProvider::new());
/// let obliquity = Exported::<TestProvider>::vtable().obliquity.unwrap();
/// let mut out = ObliquityC { mean_deg: 0.0, true_deg: 0.0, nutation_lon_deg: 0.0, nutation_obl_deg: 0.0 };
/// // SAFETY: the box is live and `out` is writable.
/// let stated = ConventionsC::default();
/// let code = unsafe { obliquity(exported.user_data(), 2_451_545.0, TimeScale::Tt.id(), &stated, &mut out) };
/// // The test provider declares no obliquity, and says so with a code.
/// assert_eq!(code, ProviderCode::Unsupported as i32);
/// ```
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct ObliquityC {
    /// Mean obliquity, degrees.
    /// `api: unit=deg range=[22,25] example=23.4392911`
    pub mean_deg: f64,
    /// True obliquity, degrees.
    /// `api: unit=deg range=[22,25] example=23.4397911`
    pub true_deg: f64,
    /// Nutation in longitude, degrees.
    /// `api: unit=deg range=[-0.006,0.006] example=-0.0038957`
    pub nutation_lon_deg: f64,
    /// Nutation in obliquity, degrees.
    /// `api: unit=deg range=[-0.003,0.003] example=-0.0026876`
    pub nutation_obl_deg: f64,
}

/// A C horizon-event request.
///
/// ```
/// use teistro_core::quantity::{Altitude, JulianDay, Latitude, Longitude, Place};
/// use teistro_port_ephemeris::vtable::HorizonRequestC;
/// use teistro_port_ephemeris::{Body, Conventions, DiscPoint, Horizon, HorizonEventKind, HorizonRequest};
///
/// let request = HorizonRequest {
///     body: Body::Sun,
///     kind: HorizonEventKind::Set,
///     place: Place::new(Latitude::literal(27.7172), Longitude::literal(85.324), Altitude::literal(1400.0)),
///     from: JulianDay::literal(2_460_310.5),
///     window_days: 1.0,
///     horizon: Horizon::UPPER_LIMB_REFRACTION,
///     conventions: Conventions::STANDARD,
/// };
/// let c = HorizonRequestC::of(&request);
/// assert_eq!((c.body, c.kind, c.disc), (Body::Sun.id(), HorizonEventKind::Set.id(), DiscPoint::UpperLimb.id()));
/// assert_eq!(c.observer.latitude_deg, 27.7172);
/// ```
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct HorizonRequestC {
    /// `sizeof(HorizonRequestC)` as the caller compiled it.
    pub struct_size: u32,
    /// [`Body::id`].
    pub body: u16,
    /// [`HorizonEventKind::id`].
    pub kind: u8,
    /// [`DiscPoint::id`].
    pub disc: u8,
    /// [`Refraction::id`].
    pub refraction: u8,
    /// The formula a named air refracts through: 0 Bennett, 1
    /// Saemundsson, 2 Sinclair. ABI 6, from the reserved bytes.
    /// `api: example=0`
    pub refraction_formula: u8,
    /// The disc's size: 0 actual, 1 at the mean distance, 2 fixed at
    /// `semidiameter_arcmin`. ABI 6.
    /// `api: example=0`
    pub disc_size: u8,
    /// The radii: 0 IAU 2015, 1 `sun_radius_km` and `moon_radius_km`.
    /// ABI 6.
    /// `api: example=0`
    pub radii: u8,
    /// The rising body's latitude: 0 its own, 1 zero. ABI 6.
    /// `api: example=0`
    pub latitude: u8,
    /// The dip: 0 none, 1 geometric, 2 refracted. ABI 6.
    /// `api: example=0`
    pub dip: u8,
    /// Reserved, zero.
    pub reserved: [u8; 2],
    /// The place.
    pub observer: ObserverC,
    /// The search begins here, UT1.
    /// `api: unit=jd example=2451545.0`
    pub from_jd_ut1: f64,
    /// The search ends this many days later.
    /// `api: unit=d range=(0,366] example=1`
    pub window_days: f64,
    /// The altitude of the disc point at the event, degrees.
    /// `api: unit=deg range=[-90,90] example=-0.8333`
    pub altitude_deg: f64,
    /// The air's pressure at the observer, hectopascals, resolved at the
    /// observer's height when the refraction is an atmosphere; else zero.
    /// Appended in ABI 4.
    /// `api: unit=hPa range=[0,1100] example=1013.25`
    pub pressure_hpa: f64,
    /// The air's temperature at the observer, degrees Celsius, resolved
    /// when the refraction is an atmosphere; else zero. Appended in ABI 4.
    /// `api: unit=degC range=[-90,60] example=15`
    pub temperature_c: f64,
    /// A fixed disc's semidiameter, arcminutes; else zero. ABI 6.
    /// `api: unit=arcmin range=[0,60] example=16`
    pub semidiameter_arcmin: f64,
    /// The Sun's radius under custom radii, kilometres; else zero. ABI 6.
    /// `api: unit=km range=[0,1000000] example=695700`
    pub sun_radius_km: f64,
    /// The Moon's radius under custom radii, kilometres; else zero. ABI 6.
    /// `api: unit=km range=[0,10000] example=1737.4`
    pub moon_radius_km: f64,
    /// The apparent altitude of the horizon itself, degrees: raised
    /// above the ideal one when positive. ABI 6.
    /// `api: unit=deg range=[-4,20] example=0`
    pub horizon_altitude_deg: f64,
    /// The conventions the body's place is computed under. ABI 6.
    pub conventions: ConventionsC,
}

/// A horizon model's disc size as it crosses: its id and a fixed
/// semidiameter.
const fn disc_size_parts(size: DiscSize) -> (u8, f64) {
    match size {
        DiscSize::Actual => (0, 0.0),
        DiscSize::MeanDistance => (1, 0.0),
        DiscSize::Fixed {
            semidiameter_arcmin,
        } => (2, semidiameter_arcmin),
    }
}

/// A horizon model's radii as they cross: the id and the two radii.
const fn radii_parts(radii: Radii) -> (u8, f64, f64) {
    match radii {
        Radii::Iau2015 => (0, 0.0, 0.0),
        Radii::Custom { sun_km, moon_km } => (1, sun_km, moon_km),
    }
}

impl HorizonRequestC {
    /// The horizon model a C request names, `None` for an id that names
    /// none.
    ///
    /// ```
    /// use teistro_core::quantity::{Altitude, JulianDay, Latitude, Longitude, Place};
    /// use teistro_core::settings::{Dip, DiscSize, HorizonModel};
    /// use teistro_port_ephemeris::vtable::HorizonRequestC;
    /// use teistro_port_ephemeris::{Body, Conventions, Horizon, HorizonEventKind, HorizonRequest};
    ///
    /// let model = HorizonModel { dip: Dip::Refracted, disc_size: DiscSize::Fixed { semidiameter_arcmin: 16.0 }, ..HorizonModel::STANDARD };
    /// let request = HorizonRequest {
    ///     body: Body::Sun,
    ///     kind: HorizonEventKind::Rise,
    ///     place: Place::new(Latitude::literal(27.7172), Longitude::literal(85.324), Altitude::literal(1400.0)),
    ///     from: JulianDay::literal(2_460_310.5),
    ///     window_days: 1.0,
    ///     horizon: Horizon::UPPER_LIMB_REFRACTION.with_model(model),
    ///     conventions: Conventions::STANDARD,
    /// };
    /// assert_eq!(HorizonRequestC::of(&request).model(), Some(model));
    /// ```
    #[must_use]
    pub fn model(&self) -> Option<HorizonModel> {
        let disc_size = match self.disc_size {
            0 => DiscSize::Actual,
            1 => DiscSize::MeanDistance,
            2 => DiscSize::Fixed {
                semidiameter_arcmin: self.semidiameter_arcmin,
            },
            _ => return None,
        };
        let radii = match self.radii {
            0 => Radii::Iau2015,
            1 => Radii::Custom {
                sun_km: self.sun_radius_km,
                moon_km: self.moon_radius_km,
            },
            _ => return None,
        };
        Some(HorizonModel {
            refraction: *RefractionFormula::ALL.get(usize::from(self.refraction_formula))?,
            disc_size,
            radii,
            latitude: *RisingLatitude::ALL.get(usize::from(self.latitude))?,
            dip: *Dip::ALL.get(usize::from(self.dip))?,
            altitude_deg: self.horizon_altitude_deg,
        })
    }
}

impl HorizonRequestC {
    /// The C form of a request: an atmosphere's air crosses resolved at
    /// the request's place, so an engine is given exactly the air the
    /// SDK's own solver would refract by.
    ///
    /// ```
    /// use teistro_core::quantity::{Altitude, JulianDay, Latitude, Longitude, Place};
    /// use teistro_core::settings::Atmosphere;
    /// use teistro_port_ephemeris::vtable::HorizonRequestC;
    /// use teistro_port_ephemeris::{Body, Conventions, Horizon, HorizonEventKind, HorizonRequest, Refraction};
    ///
    /// // A named air crosses resolved: the given pressure and temperature.
    /// let air = Horizon { refraction: Refraction::Atmosphere(Atmosphere::given(860.0, 12.0)), ..Horizon::UPPER_LIMB_REFRACTION };
    /// let request = HorizonRequest {
    ///     body: Body::Sun,
    ///     kind: HorizonEventKind::Rise,
    ///     place: Place::new(Latitude::literal(27.7172), Longitude::literal(85.324), Altitude::literal(1400.0)),
    ///     from: JulianDay::literal(2_460_310.5),
    ///     window_days: 1.0,
    ///     horizon: air,
    ///     conventions: Conventions::STANDARD,
    /// };
    /// let c = HorizonRequestC::of(&request);
    /// assert_eq!((c.pressure_hpa, c.temperature_c), (860.0, 12.0));
    /// // No atmosphere, no air.
    /// let plain = HorizonRequestC::of(&HorizonRequest { horizon: Horizon::UPPER_LIMB_REFRACTION, ..request });
    /// assert_eq!((plain.pressure_hpa, plain.temperature_c), (0.0, 0.0));
    /// ```
    #[must_use]
    pub fn of(request: &HorizonRequest) -> HorizonRequestC {
        let air = match request.horizon.refraction {
            Refraction::Atmosphere(air) => Some(air.at(request.place.altitude)),
            Refraction::None | Refraction::Standard => None,
        };
        let model = request.horizon.model;
        let (disc_size, semidiameter_arcmin) = disc_size_parts(model.disc_size);
        let (radii, sun_radius_km, moon_radius_km) = radii_parts(model.radii);
        HorizonRequestC {
            struct_size: size_of_u32::<HorizonRequestC>(),
            body: request.body.id(),
            kind: request.kind.id(),
            disc: request.horizon.disc.id(),
            refraction: request.horizon.refraction.id(),
            refraction_formula: index_of(RefractionFormula::ALL, &model.refraction),
            disc_size,
            radii,
            latitude: index_of(RisingLatitude::ALL, &model.latitude),
            dip: index_of(Dip::ALL, &model.dip),
            reserved: [0; 2],
            observer: ObserverC::of(request.place),
            from_jd_ut1: request.from.get(),
            window_days: request.window_days,
            altitude_deg: request.horizon.altitude_deg,
            pressure_hpa: air.map_or(0.0, |air| air.pressure_hpa),
            temperature_c: air.map_or(0.0, |air| air.temperature_c),
            semidiameter_arcmin,
            sun_radius_km,
            moon_radius_km,
            horizon_altitude_deg: model.altitude_deg,
            conventions: ConventionsC::of(request.conventions),
        }
    }
}

/// A C crossings request.
///
/// ```
/// use teistro_port_ephemeris::vtable::{ConventionsC, CrossingEventC, CrossingRequestC, ObserverC};
/// use teistro_port_ephemeris::{Body, Exported, Frame, Lattice, ProviderCode, Quantity, TestProvider};
///
/// // The tithi boundaries of January 2024, asked of a provider that has no search of its own.
/// let request = CrossingRequestC {
///     struct_size: u32::try_from(size_of::<CrossingRequestC>()).unwrap(),
///     frame_bits: Frame::CANONICAL.to_bits(),
///     quantity_kind: Quantity::ELONGATION.kind_id(),
///     has_observer: 0,
///     reserved: [0; 2],
///     first_body: Body::Moon.id(),
///     second_body: Body::Sun.id(),
///     coefficient_a: 1.0,
///     coefficient_b: -1.0,
///     origin_deg: Lattice::TITHIS.origin_deg,
///     step_deg: Lattice::TITHIS.step_deg,
///     from_jd_ut1: 2_460_310.5,
///     to_jd_ut1: 2_460_341.5,
///     tolerance_days: 1e-6,
///     observer: ObserverC { longitude_deg: 0.0, latitude_deg: 0.0, altitude_m: 0.0 },
///     conventions: ConventionsC::default(),
/// };
/// let exported = Exported::new(TestProvider::new());
/// let crossings = Exported::<TestProvider>::vtable().crossings.unwrap();
/// let mut count = 0u32;
/// // SAFETY: the box is live; a capacity of nought writes no events.
/// let code = unsafe { crossings(exported.user_data(), &request, core::ptr::null_mut::<CrossingEventC>(), 0, &mut count) };
/// assert_eq!(code, ProviderCode::Unsupported as i32);
/// ```
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct CrossingRequestC {
    /// `sizeof(CrossingRequestC)` as the caller compiled it.
    pub struct_size: u32,
    /// [`Frame::to_bits`].
    pub frame_bits: u32,
    /// [`Quantity::kind_id`]: 0 a longitude, 1 a speed, 2 a composite.
    pub quantity_kind: u8,
    /// Whether `observer` is set.
    pub has_observer: u8,
    /// Reserved, zero.
    pub reserved: [u8; 2],
    /// [`Body::id`] of the first body.
    pub first_body: u16,
    /// [`Body::id`] of the second body of a composite; else zero.
    pub second_body: u16,
    /// The first body's coefficient in a composite.
    /// `api: unit=1 example=1`
    pub coefficient_a: f64,
    /// The second body's coefficient in a composite.
    /// `api: unit=1 example=-1`
    pub coefficient_b: f64,
    /// The lattice's first line, degrees.
    /// `api: unit=deg range=[0,360) example=0`
    pub origin_deg: f64,
    /// The lattice's spacing, degrees; zero for a single target.
    /// `api: unit=deg range=[0,360) example=30`
    pub step_deg: f64,
    /// The window's start, UT1.
    /// `api: unit=jd example=2451545.0`
    pub from_jd_ut1: f64,
    /// The window's end, UT1.
    /// `api: unit=jd example=2451910.0`
    pub to_jd_ut1: f64,
    /// How closely each instant is placed, days.
    /// `api: unit=d range=(0,1] example=0.0000115740741`
    pub tolerance_days: f64,
    /// The observer, read when `has_observer` is set.
    pub observer: ObserverC,
    /// The conventions the quantity is computed under. Appended in ABI 6.
    pub conventions: ConventionsC,
}

/// A C crossing event.
///
/// ```
/// use teistro_port_ephemeris::Direction;
/// use teistro_port_ephemeris::vtable::CrossingEventC;
///
/// // The Sun entering Makara, as an engine's search writes it.
/// let event = CrossingEventC { jd_ut1: 2_460_324.6, boundary_deg: 270.0, direction: Direction::Rising.id(), reserved: [0; 7] };
/// assert_eq!(Direction::from_id(event.direction), Some(Direction::Rising));
/// ```
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct CrossingEventC {
    /// The instant, UT1.
    /// `api: unit=jd example=2451545.0`
    pub jd_ut1: f64,
    /// The boundary reached, degrees.
    /// `api: unit=deg range=[0,360) example=30`
    pub boundary_deg: f64,
    /// [`Direction::id`].
    pub direction: u8,
    /// Reserved, zero.
    pub reserved: [u8; 7],
}

impl CrossingEventC {
    fn of(event: &Event) -> CrossingEventC {
        CrossingEventC {
            jd_ut1: event.instant.get(),
            boundary_deg: event.boundary_deg,
            direction: event.direction.id(),
            reserved: [0; 7],
        }
    }

    fn event(self) -> Result<Event, ProviderError> {
        let direction = Direction::from_id(self.direction)
            .ok_or_else(|| ProviderError::invalid(format!("direction {}", self.direction)))?;
        if !self.boundary_deg.is_finite() {
            return Err(ProviderError::invalid(
                "a crossing's boundary is not finite",
            ));
        }
        Ok(Event {
            instant: JulianDay::try_new(self.jd_ut1)
                .map_err(|error| ProviderError::invalid(error.to_string()))?,
            boundary_deg: self.boundary_deg,
            direction,
            evaluations: 0,
        })
    }
}

/// A C data hash.
///
/// ```
/// use core::ffi::CStr;
/// use teistro_port_ephemeris::vtable::DataHashC;
///
/// let (file, sha) = (c"sepl_18.se1", c"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
/// let hash = DataHashC { file: file.as_ptr(), sha256: sha.as_ptr(), bytes: 0 };
/// // SAFETY: both pointers are NUL-terminated literals.
/// assert_eq!(unsafe { CStr::from_ptr(hash.file) }.to_str(), Ok("sepl_18.se1"));
/// ```
#[repr(C)]
#[derive(Debug)]
pub struct DataHashC {
    /// The file name, NUL-terminated.
    pub file: *const c_char,
    /// SHA-256 as hex, NUL-terminated.
    pub sha256: *const c_char,
    /// The size in bytes.
    pub bytes: u64,
}

/// C capabilities; every pointer is owned by the provider and valid for
/// its lifetime.
///
/// ```
/// use teistro_port_ephemeris::{EphemerisProvider, Exported, TestProvider};
///
/// // Read through the vtable, the capabilities are the provider's own.
/// let exported = Exported::new(TestProvider::new());
/// let through_c = exported.bound()?.capabilities();
/// assert_eq!(through_c.describe(), TestProvider::new().capabilities().describe());
/// # Ok::<(), teistro_port_ephemeris::ProviderError>(())
/// ```
#[repr(C)]
#[derive(Debug)]
pub struct CapabilitiesC {
    /// `sizeof(CapabilitiesC)` as the caller compiled it.
    pub struct_size: u32,
    /// Whether speeds are returned.
    /// `api: flag`
    pub speeds: u8,
    /// Whether identical requests give identical bits.
    /// `api: flag`
    pub deterministic: u8,
    /// The tier plus one, zero for none ([`Source::to_bits`] encoding).
    pub tier: u8,
    /// [`DistanceUnit::id`].
    pub distance_unit: u8,
    /// [`SpeedModel::id`].
    pub speed_model: u8,
    /// [`Astronomy::id`].
    pub astronomy: u8,
    /// Whether the engine describes its own operations, so a consumer
    /// can reach what this port does not name. One of the two bytes
    /// this struct reserved, spent rather than a new field appended, so
    /// that its size and every offset in it are unchanged and an adapter
    /// built against the old header still binds.
    /// `api: flag`
    pub native: u8,
    /// Reserved, zero.
    pub reserved: [u8; 1],
    /// The name, NUL-terminated.
    pub name: *const c_char,
    /// The version, NUL-terminated.
    pub version: *const c_char,
    /// The data version, NUL-terminated.
    pub data_version: *const c_char,
    /// Coverage start, UT1.
    /// `api: unit=jd example=1721057.5`
    pub jd_min: f64,
    /// Coverage end, UT1.
    /// `api: unit=jd example=2816787.5`
    pub jd_max: f64,
    /// The bodies as ids.
    /// `api: len=body_count enum=Body`
    pub bodies: *const u16,
    /// How many.
    pub body_count: usize,
    /// [`Frame::to_bits`] of the native frame.
    pub native_frame_bits: u32,
    /// [`Overrides::bits`].
    pub overrides: u32,
    /// The ayanamshas the override knows, as catalogue ids.
    /// `api: len=ayanamsha_count enum=Ayanamsha`
    pub ayanamshas: *const u16,
    /// How many.
    pub ayanamsha_count: usize,
    /// The data hashes.
    /// `api: len=hash_count`
    pub hashes: *const DataHashC,
    /// How many.
    pub hash_count: usize,
}

/// Fills the capabilities; returns `0` or a [`ProviderError::code`].
pub type CapabilitiesFn =
    unsafe extern "C" fn(user_data: *mut c_void, out: *mut CapabilitiesC) -> i32;

/// Fills the columns for a request; returns `0` or a [`ProviderError::code`].
pub type PositionsFn = unsafe extern "C" fn(
    user_data: *mut c_void,
    request: *const PositionRequestC,
    out: *mut PositionColumnsC,
) -> i32;

/// The obliquity override: the mean and true obliquity and the nutation
/// at an instant on a time scale ([`TimeScale::id`]) under the conventions
/// asked; a nutation model the provider does not implement is
/// `UNSUPPORTED`.
pub type ObliquityFn = unsafe extern "C" fn(
    user_data: *mut c_void,
    jd: f64,
    scale: u32,
    conventions: *const ConventionsC,
    out: *mut ObliquityC,
) -> i32;

/// The Delta T override: TT less UT1 at a UT1 instant under the model the
/// conventions name (their models are not read), with its uncertainty; a
/// model the provider does not implement is `UNSUPPORTED`, never its own
/// default's value.
pub type DeltaTFn = unsafe extern "C" fn(
    user_data: *mut c_void,
    jd_ut1: f64,
    conventions: *const ConventionsC,
    out: *mut DeltaTEstimateC,
) -> i32;

/// The ayanamsha override: an ayanamsha in degrees at an instant, by
/// catalogue id, on the basis asked (`AYANAMSHA_BASIS_MEAN` or
/// `AYANAMSHA_BASIS_TRUE`); a basis the provider cannot answer is
/// `UNSUPPORTED`, never another basis's value.
pub type AyanamshaFn = unsafe extern "C" fn(
    user_data: *mut c_void,
    jd: f64,
    scale: u32,
    ayanamsha: u16,
    basis: u32,
    conventions: *const ConventionsC,
    out_deg: *mut f64,
) -> i32;

/// The DUT1 override: UT1 less UTC in seconds at a UTC instant.
pub type Dut1Fn =
    unsafe extern "C" fn(user_data: *mut c_void, jd_utc: f64, out_seconds: *mut f64) -> i32;

/// The rise and set override: writes the instant and whether the event
/// was found inside the window.
pub type HorizonEventFn = unsafe extern "C" fn(
    user_data: *mut c_void,
    request: *const HorizonRequestC,
    out_jd_ut1: *mut f64,
    out_found: *mut u8,
) -> i32;

/// The crossings override: writes up to `capacity` events into the
/// caller's buffer and the number found into `out_count`, which may exceed
/// the capacity, in which case the caller calls again with a larger buffer.
pub type CrossingsFn = unsafe extern "C" fn(
    user_data: *mut c_void,
    request: *const CrossingRequestC,
    out_events: *mut CrossingEventC,
    capacity: u32,
    out_count: *mut u32,
) -> i32;

/// The engine's own manifest, as JSON.
///
/// Writes up to `capacity` bytes into the caller's buffer and the length
/// it wanted into `out_len`, which may exceed the capacity — in which
/// case the caller calls again with a larger one. The same size-then-fill
/// protocol the crossings use, and for the same reason: nothing allocated
/// on one side of this boundary is freed on the other.
pub type NativeManifestFn = unsafe extern "C" fn(
    user_data: *mut c_void,
    out_json: *mut c_char,
    capacity: usize,
    out_len: *mut usize,
) -> i32;

/// One of the engine's own operations, called by the name its manifest
/// gives, with arguments as a JSON object.
///
/// Answers as [`NativeManifestFn`] does.
pub type NativeCallFn = unsafe extern "C" fn(
    user_data: *mut c_void,
    function: *const c_char,
    arguments_json: *const c_char,
    out_json: *mut c_char,
    capacity: usize,
    out_len: *mut usize,
) -> i32;

/// The vtable: `user_data` is whatever the provider registered and is
/// passed back to every function; a null function is an undeclared
/// operation.
///
/// ```
/// use teistro_port_ephemeris::{Exported, ProviderVtable, TestProvider, VTABLE_ABI_VERSION};
///
/// let vtable = Exported::<TestProvider>::vtable();
/// assert_eq!(vtable.abi_version, VTABLE_ABI_VERSION);
/// // What a loader hands an adapter to fill: zeroed, so it binds only once written.
/// assert_eq!(ProviderVtable::EMPTY.struct_size, 0);
/// assert!(ProviderVtable::EMPTY.positions.is_none());
/// ```
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ProviderVtable {
    /// `sizeof(ProviderVtable)` as the caller compiled it.
    pub struct_size: u32,
    /// [`VTABLE_ABI_VERSION`].
    pub abi_version: u32,
    /// The capabilities; must not be null.
    pub capabilities: Option<CapabilitiesFn>,
    /// The positions; must not be null.
    pub positions: Option<PositionsFn>,
    /// The obliquity override.
    pub obliquity: Option<ObliquityFn>,
    /// The Delta T override, seconds.
    pub delta_t: Option<DeltaTFn>,
    /// The ayanamsha override, degrees, by catalogue id.
    pub ayanamsha: Option<AyanamshaFn>,
    /// The DUT1 override, seconds.
    pub dut1: Option<Dut1Fn>,
    /// The rise and set override.
    pub horizon_event: Option<HorizonEventFn>,
    /// The crossings override.
    pub crossings: Option<CrossingsFn>,
    /// The engine's own manifest, when it offers one.
    ///
    /// Null where the provider offers no operations of its own — which
    /// is what `Capabilities::native` already says, and this is the
    /// function that makes the saying true across the boundary. Added at
    /// ABI 3: a loaded adapter could declare the route and had no way to
    /// answer it.
    pub native_manifest: Option<NativeManifestFn>,
    /// One of the engine's own operations.
    pub native_call: Option<NativeCallFn>,
}

impl ProviderVtable {
    /// A vtable with nothing in it: zero size, zero version, every
    /// function null.
    ///
    /// What a loader hands an adapter's `open` to fill. Zeroed rather
    /// than plausible, so an adapter that answers success without writing
    /// is refused by [`VtableProvider::bind`] for its size and version
    /// rather than reached through a null pointer.
    pub const EMPTY: ProviderVtable = ProviderVtable {
        struct_size: 0,
        abi_version: 0,
        capabilities: None,
        positions: None,
        obliquity: None,
        delta_t: None,
        ayanamsha: None,
        dut1: None,
        horizon_event: None,
        crossings: None,
        native_manifest: None,
        native_call: None,
    };
}

#[allow(
    clippy::cast_possible_truncation,
    reason = "guarded by the comparison above it"
)]
const fn size_of_u32<T>() -> u32 {
    let size = core::mem::size_of::<T>();
    if size > u32::MAX as usize {
        u32::MAX
    } else {
        size as u32
    }
}

fn status(result: Result<(), ProviderError>) -> i32 {
    match result {
        Ok(()) => 0,
        Err(error) => error.code(),
    }
}

fn check(code: i32, context: &str) -> Result<(), ProviderError> {
    if code == 0 {
        Ok(())
    } else {
        Err(ProviderError::from_code(code, context))
    }
}

/// The code a trampoline answers a malformed call with.
fn invalid_call() -> i32 {
    ProviderError::invalid("").code()
}

// ── Driving a vtable through the trait ─────────────────────────────────────

/// Any vtable as an [`EphemerisProvider`]. The capabilities are read once
/// at construction and owned in Rust; every call after that goes through
/// the function pointers.
///
/// ```
/// use teistro_port_ephemeris::{EphemerisProvider, Exported, ProviderVtable, TestProvider, VtableProvider};
///
/// let exported = Exported::new(TestProvider::new());
/// // SAFETY: the vtable is the box's own, and the box outlives the provider.
/// let provider = unsafe { VtableProvider::bind(Exported::<TestProvider>::vtable(), exported.user_data()) }?;
/// assert_eq!(provider.capabilities().identity.name, "test-provider");
/// // An empty table is refused for its size and version.
/// // SAFETY: nothing is called through a refused table.
/// assert!(unsafe { VtableProvider::bind(ProviderVtable::EMPTY, exported.user_data()) }.is_err());
/// # Ok::<(), teistro_port_ephemeris::ProviderError>(())
/// ```
pub struct VtableProvider {
    vtable: ProviderVtable,
    user_data: *mut c_void,
    capabilities: Capabilities,
    /// Whatever keeps the code behind `vtable` alive, such as a loaded
    /// library (the `load` module's `Adapter`). Never read: holding it is the
    /// point, and it is the last field so it outlives the rest.
    keep: Option<Arc<dyn Any + Send + Sync>>,
}

// SAFETY: the vtable's functions are required by `bind`'s contract to be
// callable from any thread with `user_data`, as a C provider that serves
// a threaded host must be; the pointer is opaque and never dereferenced
// here.
unsafe impl Send for VtableProvider {}
// SAFETY: as above; the provider serialises its own state.
unsafe impl Sync for VtableProvider {}

impl core::fmt::Debug for VtableProvider {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("VtableProvider")
            .field("abi_version", &self.vtable.abi_version)
            .field("identity", &self.capabilities.identity.name)
            .finish_non_exhaustive()
    }
}

impl VtableProvider {
    /// Binds a vtable.
    ///
    /// ```
    /// use teistro_port_ephemeris::{Body, EphemerisProvider, Exported, Frame, PositionRequest, TestProvider, TimeScale, VtableProvider};
    ///
    /// let exported = Exported::new(TestProvider::new());
    /// // SAFETY: the vtable is the box's own, and the box outlives the provider.
    /// let through_c = unsafe { VtableProvider::bind(Exported::<TestProvider>::vtable(), exported.user_data()) }?;
    /// let request = PositionRequest::new(&[2_451_545.0], TimeScale::Ut1, &[Body::Moon], Frame::CANONICAL);
    /// // Every bit survives the boundary.
    /// assert!(through_c.positions(&request)?.bit_identical(&TestProvider::new().positions(&request)?));
    /// # Ok::<(), teistro_port_ephemeris::ProviderError>(())
    /// ```
    ///
    /// # Safety
    ///
    /// `vtable` and `user_data` must come from a provider that stays alive
    /// and valid for as long as the returned value is used, whose functions
    /// honour the layout and ownership rules of the C structs above and
    /// may be called from any thread.
    ///
    /// # Errors
    ///
    /// A wrong ABI version or size, a missing `positions` or
    /// `capabilities` function, or a failing capabilities call.
    pub unsafe fn bind(
        vtable: ProviderVtable,
        user_data: *mut c_void,
    ) -> Result<VtableProvider, ProviderError> {
        if vtable.struct_size != size_of_u32::<ProviderVtable>()
            || vtable.abi_version != VTABLE_ABI_VERSION
        {
            return Err(ProviderError::invalid(format!(
                "vtable size {} version {}; this port is version {VTABLE_ABI_VERSION}",
                vtable.struct_size, vtable.abi_version
            )));
        }
        let (Some(capabilities_fn), Some(_)) = (vtable.capabilities, vtable.positions) else {
            return Err(ProviderError::invalid(
                "a vtable needs capabilities and positions",
            ));
        };
        let mut raw = CapabilitiesC {
            struct_size: size_of_u32::<CapabilitiesC>(),
            speeds: 0,
            deterministic: 0,
            tier: 0,
            distance_unit: 0,
            speed_model: 0,
            astronomy: 0,
            native: 0,
            reserved: [0; 1],
            name: ptr::null(),
            version: ptr::null(),
            data_version: ptr::null(),
            jd_min: 0.0,
            jd_max: 0.0,
            bodies: ptr::null(),
            body_count: 0,
            native_frame_bits: 0,
            overrides: 0,
            ayanamshas: ptr::null(),
            ayanamsha_count: 0,
            hashes: ptr::null(),
            hash_count: 0,
        };
        // SAFETY: the caller guarantees the vtable and user_data; `raw` is a
        // valid, writable struct with its size set.
        check(
            unsafe { capabilities_fn(user_data, &raw mut raw) },
            "capabilities",
        )?;
        // SAFETY: the provider promises every pointer it wrote is owned by
        // it, NUL-terminated where a string, and sized as it says.
        let capabilities = unsafe { capabilities_from_c(&raw) }?;
        Ok(VtableProvider {
            vtable,
            user_data,
            capabilities,
            keep: None,
        })
    }

    /// The same provider, holding `owner` for as long as it lives: what
    /// keeps the vtable's code and `user_data` valid, carried with the
    /// provider rather than beside it, so no holder can drop one before
    /// the other.
    ///
    /// ```
    /// use std::sync::Arc;
    /// use teistro_port_ephemeris::{EphemerisProvider, Exported, TestProvider, VtableProvider};
    ///
    /// let exported: Arc<Box<Exported<TestProvider>>> = Arc::new(Exported::new(TestProvider::new()));
    /// let user_data = exported.user_data();
    /// // SAFETY: `keeping` holds the box for as long as the provider lives.
    /// let provider = unsafe { VtableProvider::bind(Exported::<TestProvider>::vtable(), user_data) }?.keeping(exported);
    /// assert!(provider.capabilities().deterministic);
    /// # Ok::<(), teistro_port_ephemeris::ProviderError>(())
    /// ```
    #[must_use]
    pub fn keeping(mut self, owner: Arc<dyn Any + Send + Sync>) -> VtableProvider {
        self.keep = Some(owner);
        self
    }
}

/// # Safety
///
/// Every pointer in `raw` must be valid as the struct documents.
unsafe fn capabilities_from_c(raw: &CapabilitiesC) -> Result<Capabilities, ProviderError> {
    let text = |p: *const c_char| {
        if p.is_null() {
            String::new()
        } else {
            // SAFETY: the provider promises a NUL-terminated string.
            unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()
        }
    };
    // SAFETY: the provider promises `body_count` readable ids.
    let bodies = unsafe { slice_or_empty(raw.bodies, raw.body_count) }
        .iter()
        .filter_map(|id| Body::from_id(*id))
        .collect();
    // SAFETY: the provider promises `ayanamsha_count` readable ids.
    let ayanamshas = unsafe { slice_or_empty(raw.ayanamshas, raw.ayanamsha_count) }
        .iter()
        .filter_map(|id| Ayanamsha::from_id(*id))
        .collect();
    // SAFETY: the provider promises `hash_count` readable entries.
    let data_hashes = unsafe { slice_or_empty(raw.hashes, raw.hash_count) }
        .iter()
        .map(|h| DataHash {
            file: text(h.file),
            sha256: text(h.sha256),
            bytes: h.bytes,
        })
        .collect();
    let distance_unit = DistanceUnit::from_id(raw.distance_unit)
        .ok_or_else(|| ProviderError::invalid(format!("distance unit id {}", raw.distance_unit)))?;
    let speed_model = SpeedModel::from_id(raw.speed_model)
        .ok_or_else(|| ProviderError::invalid(format!("speed model id {}", raw.speed_model)))?;
    let astronomy = Astronomy::from_id(raw.astronomy)
        .ok_or_else(|| ProviderError::invalid(format!("astronomy id {}", raw.astronomy)))?;
    let overrides = Overrides::from_bits(raw.overrides);
    // The table has no slot for the angles, so a plugin declaring them
    // would declare what nothing can ask it for.
    if overrides.contains(Overrides::ANGLES) {
        return Err(ProviderError::invalid(
            "the angles override: the vtable has no angles slot, so a plugin cannot declare it",
        ));
    }
    Ok(Capabilities {
        identity: Identity {
            name: text(raw.name),
            version: text(raw.version),
            data_version: text(raw.data_version),
            tier: tier_from_bits(u32::from(raw.tier)),
            data_hashes,
        },
        jd_range: (raw.jd_min, raw.jd_max),
        bodies,
        native_frame: Frame::try_from_bits(raw.native_frame_bits)?,
        astronomy,
        speeds: raw.speeds != 0,
        speed_model,
        distance_unit,
        overrides,
        ayanamshas,
        deterministic: raw.deterministic != 0,
        native: raw.native != 0,
    })
}

impl VtableProvider {
    /// A string from the vtable under the size-then-fill protocol: ask
    /// for the length, allocate exactly that, ask again.
    ///
    /// Two calls rather than a guess and a retry loop, because the answer
    /// is JSON and a guess that is short costs a second call anyway.
    /// Written once and used by both native routes, so the protocol
    /// cannot be implemented two ways.
    fn text(
        mut call: impl FnMut(*mut c_char, usize, *mut usize) -> i32,
    ) -> Result<String, ProviderError> {
        let mut needed: usize = 0;
        check(call(ptr::null_mut(), 0, &raw mut needed), "native")?;
        if needed == 0 {
            return Ok(String::new());
        }
        let mut buffer = vec![0_u8; needed];
        let mut written: usize = 0;
        check(
            call(
                buffer.as_mut_ptr().cast::<c_char>(),
                needed,
                &raw mut written,
            ),
            "native",
        )?;
        if written > needed {
            // It grew between the two calls, which a provider may do and
            // a caller must not paper over.
            return Err(ProviderError::Refused {
                detail: format!(
                    "the provider wanted {needed} bytes and then {written}; its answer changed \
                     between the size and the fill"
                ),
            });
        }
        buffer.truncate(written);
        String::from_utf8(buffer).map_err(|_| ProviderError::Refused {
            detail: String::from("the provider's answer is not UTF-8"),
        })
    }
}

impl EphemerisProvider for VtableProvider {
    fn capabilities(&self) -> Capabilities {
        self.capabilities.clone()
    }

    fn positions(&self, request: &PositionRequest<'_>) -> Result<PositionColumns, ProviderError> {
        let Some(positions_fn) = self.vtable.positions else {
            return Err(ProviderError::unsupported("positions"));
        };
        // No check of the request here: the port validates it and reckons
        // its coverage on this side of the boundary before any provider is
        // asked (`crate::ask_positions`), so the sentence that names a
        // missing body survives into every binding, where a refusal raised
        // out there would arrive as a number.
        let ids: Vec<u16> = request.bodies.iter().map(|b| b.id()).collect();
        let raw_request = PositionRequestC {
            struct_size: size_of_u32::<PositionRequestC>(),
            scale: request.scale.id(),
            frame_bits: request.frame.to_bits(),
            speeds: u8::from(request.speeds),
            has_observer: u8::from(request.observer.is_some()),
            sweep: u8::from(request.sweep),
            reserved: [0; 1],
            observer: request.observer.map_or(ObserverC::default(), ObserverC::of),
            jds: request.jds.as_ptr(),
            jd_count: request.jds.len(),
            bodies: ids.as_ptr(),
            body_count: ids.len(),
            conventions: ConventionsC::of(request.conventions),
        };
        let mut columns =
            PositionColumns::new(request.jds.len(), request.bodies.len(), request.frame);
        let mut status_codes = vec![CellStatus::NotComputed.code(); columns.len()];
        let mut sources = vec![0u32; columns.len()];
        let mut out = PositionColumnsC {
            struct_size: size_of_u32::<PositionColumnsC>(),
            frame_bits: request.frame.to_bits(),
            lon: columns.lon.as_mut_ptr(),
            lat: columns.lat.as_mut_ptr(),
            dist: columns.dist.as_mut_ptr(),
            lon_speed: columns.lon_speed.as_mut_ptr(),
            lat_speed: columns.lat_speed.as_mut_ptr(),
            dist_speed: columns.dist_speed.as_mut_ptr(),
            status: status_codes.as_mut_ptr(),
            source: sources.as_mut_ptr(),
            capacity: columns.len(),
        };
        // SAFETY: the request's slices outlive the call; every out array
        // holds exactly `capacity` cells and outlives the call.
        check(
            unsafe { positions_fn(self.user_data, &raw const raw_request, &raw mut out) },
            "positions",
        )?;
        columns.frame = Frame::try_from_bits(out.frame_bits)?;
        for (slot, code) in columns.status.iter_mut().zip(&status_codes) {
            *slot = CellStatus::from_code(*code);
        }
        for (slot, bits) in columns.source.iter_mut().zip(&sources) {
            *slot = Source::from_bits(*bits);
        }
        Ok(columns)
    }

    fn obliquity(
        &self,
        jd: f64,
        scale: TimeScale,
        conventions: Conventions,
    ) -> Result<Obliquity, ProviderError> {
        let Some(f) = self.vtable.obliquity else {
            return Err(ProviderError::unsupported("obliquity"));
        };
        let stated = ConventionsC::of(conventions);
        let mut out = ObliquityC::default();
        // SAFETY: `stated` outlives the call; `out` is a valid, writable
        // struct for it.
        check(
            unsafe {
                f(
                    self.user_data,
                    jd,
                    scale.id(),
                    &raw const stated,
                    &raw mut out,
                )
            },
            "obliquity",
        )?;
        Ok(Obliquity {
            mean_deg: out.mean_deg,
            true_deg: out.true_deg,
            nutation_lon_deg: out.nutation_lon_deg,
            nutation_obl_deg: out.nutation_obl_deg,
        })
    }

    fn delta_t(&self, jd_ut1: f64, model: DeltaTModel) -> Result<DeltaTEstimate, ProviderError> {
        let Some(f) = self.vtable.delta_t else {
            return Err(ProviderError::unsupported("delta_t"));
        };
        let stated = ConventionsC::of(Conventions::STANDARD.with_delta_t(model));
        let mut out = DeltaTEstimateC::default();
        // SAFETY: `stated` outlives the call; `out` is a valid, writable
        // struct for it.
        check(
            unsafe { f(self.user_data, jd_ut1, &raw const stated, &raw mut out) },
            "delta_t",
        )?;
        out.estimate()
            .filter(DeltaTEstimate::is_valid)
            .ok_or_else(|| ProviderError::invalid("a Delta T estimate out of its bounds"))
    }

    fn ayanamsha_deg(
        &self,
        jd: f64,
        scale: TimeScale,
        ayanamsha: Ayanamsha,
        basis: AyanamshaBasis,
        conventions: Conventions,
    ) -> Result<f64, ProviderError> {
        let Some(f) = self.vtable.ayanamsha else {
            return Err(ProviderError::unsupported("ayanamsha"));
        };
        let Some(basis) = basis_id(basis) else {
            return Err(ProviderError::unsupported("ayanamsha basis"));
        };
        let stated = ConventionsC::of(conventions);
        let mut out = 0.0f64;
        // SAFETY: `stated` outlives the call; `out` is a valid, writable
        // f64 for it.
        check(
            unsafe {
                f(
                    self.user_data,
                    jd,
                    scale.id(),
                    ayanamsha.id(),
                    basis,
                    &raw const stated,
                    &raw mut out,
                )
            },
            "ayanamsha",
        )?;
        Ok(out)
    }

    fn dut1_seconds(&self, jd_utc: f64) -> Result<f64, ProviderError> {
        let Some(f) = self.vtable.dut1 else {
            return Err(ProviderError::unsupported("dut1"));
        };
        let mut out = 0.0f64;
        // SAFETY: `out` is a valid, writable f64 for the call.
        check(unsafe { f(self.user_data, jd_utc, &raw mut out) }, "dut1")?;
        Ok(out)
    }

    fn horizon_event(
        &self,
        request: &HorizonRequest,
    ) -> Result<Option<JulianDay<Ut1>>, ProviderError> {
        let Some(f) = self.vtable.horizon_event else {
            return Err(ProviderError::unsupported("rise_set"));
        };
        let raw = HorizonRequestC::of(request);
        let mut jd = 0.0f64;
        let mut found = 0u8;
        // SAFETY: `raw` outlives the call; the two outs are valid and
        // writable.
        check(
            unsafe { f(self.user_data, &raw const raw, &raw mut jd, &raw mut found) },
            "rise_set",
        )?;
        if found == 0 {
            return Ok(None);
        }
        JulianDay::try_new(jd)
            .map(Some)
            .map_err(|error| ProviderError::invalid(error.to_string()))
    }

    fn native_manifest(&self) -> Result<String, ProviderError> {
        let Some(f) = self.vtable.native_manifest else {
            return Err(ProviderError::unsupported("native_manifest"));
        };
        // SAFETY: the vtable's contract; `f` came from the provider bound
        // to this `user_data`.
        VtableProvider::text(|out, capacity, len| unsafe { f(self.user_data, out, capacity, len) })
    }

    fn native_call(&self, function: &str, arguments_json: &str) -> Result<String, ProviderError> {
        let Some(f) = self.vtable.native_call else {
            return Err(ProviderError::unsupported("native_call"));
        };
        let (Ok(name), Ok(arguments)) = (CString::new(function), CString::new(arguments_json))
        else {
            return Err(ProviderError::invalid(
                "a function name and its arguments cannot contain a NUL",
            ));
        };
        // SAFETY: as above; both strings are live for the call.
        VtableProvider::text(|out, capacity, len| unsafe {
            f(
                self.user_data,
                name.as_ptr(),
                arguments.as_ptr(),
                out,
                capacity,
                len,
            )
        })
    }

    fn crossings(&self, request: &CrossingRequest) -> Result<Vec<Event>, ProviderError> {
        let Some(f) = self.vtable.crossings else {
            return Err(ProviderError::unsupported("crossings"));
        };
        let (first, second) = request.quantity.bodies();
        let (coefficient_a, coefficient_b) = match request.quantity {
            Quantity::Composite { a, b, .. } => (a, b),
            Quantity::Longitude(_) | Quantity::Speed(_) => (0.0, 0.0),
        };
        let raw = CrossingRequestC {
            struct_size: size_of_u32::<CrossingRequestC>(),
            frame_bits: request.frame.to_bits(),
            quantity_kind: request.quantity.kind_id(),
            has_observer: u8::from(request.observer.is_some()),
            reserved: [0; 2],
            first_body: first.id(),
            second_body: second.map_or(0, Body::id),
            coefficient_a,
            coefficient_b,
            origin_deg: request.lattice.origin_deg,
            step_deg: request.lattice.step_deg,
            from_jd_ut1: request.from.get(),
            to_jd_ut1: request.to.get(),
            tolerance_days: request.tolerance_days,
            observer: request
                .observer
                .map_or_else(ObserverC::default, ObserverC::of),
            conventions: ConventionsC::of(request.conventions),
        };
        // A buffer that grows to what the provider reports: two rounds at
        // most for any window.
        let mut capacity = 64u32;
        loop {
            let mut buffer = vec![CrossingEventC::default(); capacity as usize];
            let mut count = 0u32;
            // SAFETY: `raw` outlives the call; the buffer holds `capacity`
            // writable events and `count` is a valid out.
            check(
                unsafe {
                    f(
                        self.user_data,
                        &raw const raw,
                        buffer.as_mut_ptr(),
                        capacity,
                        &raw mut count,
                    )
                },
                "crossings",
            )?;
            if count <= capacity {
                buffer.truncate(count as usize);
                return buffer.into_iter().map(CrossingEventC::event).collect();
            }
            capacity = count;
        }
    }
}

// ── Presenting a Rust provider as a vtable ─────────────────────────────────

/// A Rust provider behind a vtable: owns the provider and the C-side
/// copies of its capabilities, so a binding or a native caller can drive
/// it through [`ProviderVtable`].
///
/// ```
/// use teistro_port_ephemeris::{EphemerisProvider, Exported, TestProvider};
///
/// let exported = Exported::new(TestProvider::new());
/// // The safe way to drive a provider through its own C path.
/// assert_eq!(exported.bound()?.capabilities().identity.name, "test-provider");
/// # Ok::<(), teistro_port_ephemeris::ProviderError>(())
/// ```
pub struct Exported<P: EphemerisProvider> {
    provider: P,
    name: CString,
    version: CString,
    data_version: CString,
    bodies: Vec<u16>,
    ayanamshas: Vec<u16>,
    hash_strings: Vec<(CString, CString)>,
    hashes: Vec<DataHashC>,
    capabilities: Capabilities,
}

// SAFETY: the raw pointers inside point into the box's own vectors and
// strings, which never move while the box lives; the provider is `Sync`.
unsafe impl<P: EphemerisProvider> Send for Exported<P> {}
// SAFETY: as above.
unsafe impl<P: EphemerisProvider> Sync for Exported<P> {}

impl<P: EphemerisProvider> core::fmt::Debug for Exported<P> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Exported")
            .field("identity", &self.capabilities.identity.name)
            .finish_non_exhaustive()
    }
}

impl<P: EphemerisProvider> Exported<P> {
    /// Wraps a provider; the box keeps its address stable for `user_data`.
    ///
    /// ```
    /// use teistro_port_ephemeris::{EphemerisProvider, Exported, TestProvider};
    ///
    /// let exported = Exported::new(TestProvider::new());
    /// assert_eq!(exported.provider().capabilities().bodies.len(), 11);
    /// ```
    #[must_use]
    pub fn new(provider: P) -> Box<Exported<P>> {
        let capabilities = provider.capabilities();
        let c = |s: &str| CString::new(s.replace('\0', " ")).unwrap_or_default();
        let hash_strings: Vec<(CString, CString)> = capabilities
            .identity
            .data_hashes
            .iter()
            .map(|h| (c(&h.file), c(&h.sha256)))
            .collect();
        let mut exported = Box::new(Exported {
            name: c(&capabilities.identity.name),
            version: c(&capabilities.identity.version),
            data_version: c(&capabilities.identity.data_version),
            bodies: capabilities.bodies.iter().map(|b| b.id()).collect(),
            ayanamshas: capabilities.ayanamshas.iter().map(|a| a.id()).collect(),
            hash_strings,
            hashes: Vec::new(),
            capabilities,
            provider,
        });
        exported.hashes = exported
            .hash_strings
            .iter()
            .zip(&exported.capabilities.identity.data_hashes)
            .map(|((file, sha), h)| DataHashC {
                file: file.as_ptr(),
                sha256: sha.as_ptr(),
                bytes: h.bytes,
            })
            .collect();
        exported
    }

    /// The vtable for this provider type.
    ///
    /// ```
    /// use teistro_port_ephemeris::{Exported, TestProvider};
    ///
    /// // Every operation is wired; an undeclared one answers `Unsupported`.
    /// let vtable = Exported::<TestProvider>::vtable();
    /// assert!(vtable.obliquity.is_some() && vtable.native_call.is_some());
    /// ```
    #[must_use]
    pub fn vtable() -> ProviderVtable {
        ProviderVtable {
            struct_size: size_of_u32::<ProviderVtable>(),
            abi_version: VTABLE_ABI_VERSION,
            capabilities: Some(capabilities_trampoline::<P>),
            positions: Some(positions_trampoline::<P>),
            obliquity: Some(obliquity_trampoline::<P>),
            delta_t: Some(delta_t_trampoline::<P>),
            ayanamsha: Some(ayanamsha_trampoline::<P>),
            dut1: Some(dut1_trampoline::<P>),
            horizon_event: Some(horizon_event_trampoline::<P>),
            crossings: Some(crossings_trampoline::<P>),
            native_manifest: Some(native_manifest_trampoline::<P>),
            native_call: Some(native_call_trampoline::<P>),
        }
    }

    /// The `user_data` to pass with [`Exported::vtable`]: this box.
    ///
    /// ```
    /// use teistro_port_ephemeris::{EphemerisProvider, Exported, TestProvider};
    ///
    /// let exported = Exported::new(TestProvider::new());
    /// // The box itself, stable for as long as it lives.
    /// assert_eq!(exported.user_data(), exported.user_data());
    /// assert!(!exported.user_data().is_null());
    /// ```
    #[must_use]
    pub fn user_data(&self) -> *mut c_void {
        ptr::from_ref::<Exported<P>>(self).cast_mut().cast()
    }

    /// This provider driven through its own vtable, borrowed for as long
    /// as the box lives: the safe way to measure or test the C path.
    ///
    /// ```
    /// use teistro_port_ephemeris::{Body, EphemerisProvider, Exported, Frame, PositionRequest, TestProvider, TimeScale};
    ///
    /// let exported = Exported::new(TestProvider::new());
    /// let bound = exported.bound()?;
    /// let request = PositionRequest::new(&[2_451_545.0, 2_451_546.0], TimeScale::Ut1, &[Body::Sun, Body::Moon], Frame::CANONICAL);
    /// assert!(bound.positions(&request)?.bit_identical(&TestProvider::new().positions(&request)?));
    /// # Ok::<(), teistro_port_ephemeris::ProviderError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// When the vtable does not bind, which cannot happen for a vtable this
    /// type produced.
    pub fn bound(&self) -> Result<ExportedVtable<'_>, ProviderError> {
        // SAFETY: the vtable is this type's own and `user_data` is this box,
        // which the returned lifetime keeps alive.
        let provider = unsafe { VtableProvider::bind(Exported::<P>::vtable(), self.user_data()) }?;
        Ok(ExportedVtable {
            provider,
            owner: core::marker::PhantomData,
        })
    }

    /// The provider inside.
    ///
    /// ```
    /// use teistro_port_ephemeris::{EphemerisProvider, Exported, TestProvider};
    ///
    /// let exported = Exported::new(TestProvider::new());
    /// assert!(exported.provider().native().is_some());
    /// ```
    pub fn provider(&self) -> &P {
        &self.provider
    }
}

unsafe extern "C" fn capabilities_trampoline<P: EphemerisProvider>(
    user_data: *mut c_void,
    out: *mut CapabilitiesC,
) -> i32 {
    if user_data.is_null() || out.is_null() {
        return invalid_call();
    }
    // SAFETY: `user_data` is the `Exported` box registered with this vtable.
    let this = unsafe { &*user_data.cast::<Exported<P>>() };
    // SAFETY: the caller promises a writable struct with its size set.
    if unsafe { (*out).struct_size } != size_of_u32::<CapabilitiesC>() {
        return invalid_call();
    }
    let caps = &this.capabilities;
    let filled = CapabilitiesC {
        struct_size: size_of_u32::<CapabilitiesC>(),
        speeds: u8::from(caps.speeds),
        deterministic: u8::from(caps.deterministic),
        tier: u8::try_from(tier_bits(caps.identity.tier)).unwrap_or(0),
        distance_unit: caps.distance_unit.id(),
        speed_model: caps.speed_model.id(),
        astronomy: caps.astronomy.id(),
        native: u8::from(caps.native),
        reserved: [0; 1],
        name: this.name.as_ptr(),
        version: this.version.as_ptr(),
        data_version: this.data_version.as_ptr(),
        jd_min: caps.jd_range.0,
        jd_max: caps.jd_range.1,
        bodies: this.bodies.as_ptr(),
        body_count: this.bodies.len(),
        native_frame_bits: caps.native_frame.to_bits(),
        // The table has no angles slot, so what crosses cannot declare
        // them; the chart builds the angles itself on the far side.
        overrides: caps.overrides.without(Overrides::ANGLES).bits(),
        ayanamshas: this.ayanamshas.as_ptr(),
        ayanamsha_count: this.ayanamshas.len(),
        hashes: this.hashes.as_ptr(),
        hash_count: this.hashes.len(),
    };
    // SAFETY: as above.
    unsafe { out.write(filled) };
    0
}

unsafe extern "C" fn positions_trampoline<P: EphemerisProvider>(
    user_data: *mut c_void,
    request: *const PositionRequestC,
    out: *mut PositionColumnsC,
) -> i32 {
    if user_data.is_null() || request.is_null() || out.is_null() {
        return invalid_call();
    }
    // SAFETY: `user_data` is the `Exported` box registered with this vtable;
    // the caller promises readable request and writable columns structs.
    let (this, req, columns) = unsafe { (&*user_data.cast::<Exported<P>>(), &*request, &mut *out) };
    if columns.struct_size != size_of_u32::<PositionColumnsC>() {
        return invalid_call();
    }
    // SAFETY: the caller promises the instants and ids the request counts.
    let decoded = match unsafe { req.decode() } {
        Ok(decoded) => decoded,
        Err(error) => return error.code(),
    };
    let needed = decoded.jds.len().saturating_mul(decoded.bodies.len());
    if columns.capacity < needed {
        return invalid_call();
    }
    let request = decoded.request();
    let result = match this.provider.positions(&request) {
        Ok(result) => result,
        Err(error) => return error.code(),
    };
    columns.frame_bits = result.frame.to_bits();
    // SAFETY: the caller promises every out array holds `capacity` cells,
    // and `needed <= capacity` was checked.
    unsafe {
        copy_column(columns.lon, &result.lon);
        copy_column(columns.lat, &result.lat);
        copy_column(columns.dist, &result.dist);
        copy_column(columns.lon_speed, &result.lon_speed);
        copy_column(columns.lat_speed, &result.lat_speed);
        copy_column(columns.dist_speed, &result.dist_speed);
        for (i, cell) in result.cells().enumerate() {
            columns.status.add(i).write(cell.status.code());
            columns.source.add(i).write(cell.source.to_bits());
        }
    }
    0
}

/// # Safety
///
/// `ptr` must be null or valid for `len` reads.
unsafe fn slice_or_empty<'a, T>(ptr: *const T, len: usize) -> &'a [T] {
    if ptr.is_null() || len == 0 {
        &[]
    } else {
        // SAFETY: as documented.
        unsafe { core::slice::from_raw_parts(ptr, len) }
    }
}

/// # Safety
///
/// `dst` must be valid for `src.len()` writes.
unsafe fn copy_column(dst: *mut f64, src: &[f64]) {
    if !dst.is_null() {
        // SAFETY: as documented.
        unsafe { ptr::copy_nonoverlapping(src.as_ptr(), dst, src.len()) };
    }
}

/// The conventions a trampoline is handed, `None` for a null pointer or an
/// id that names none.
///
/// # Safety
///
/// `conventions` must be null or readable.
unsafe fn read_conventions(conventions: *const ConventionsC) -> Option<Conventions> {
    if conventions.is_null() {
        return None;
    }
    // SAFETY: the caller promises a readable struct.
    unsafe { &*conventions }.conventions()
}

unsafe extern "C" fn obliquity_trampoline<P: EphemerisProvider>(
    user_data: *mut c_void,
    jd: f64,
    scale: u32,
    conventions: *const ConventionsC,
    out: *mut ObliquityC,
) -> i32 {
    if user_data.is_null() || out.is_null() {
        return invalid_call();
    }
    // SAFETY: the caller promises a readable struct or null.
    let (Some(scale), Some(conventions)) = (TimeScale::from_id(scale), unsafe {
        read_conventions(conventions)
    }) else {
        return invalid_call();
    };
    // SAFETY: `user_data` is the `Exported` box registered with this vtable.
    let this = unsafe { &*user_data.cast::<Exported<P>>() };
    status(this.provider.obliquity(jd, scale, conventions).map(|o| {
        // SAFETY: the caller promises a writable struct.
        unsafe {
            out.write(ObliquityC {
                mean_deg: o.mean_deg,
                true_deg: o.true_deg,
                nutation_lon_deg: o.nutation_lon_deg,
                nutation_obl_deg: o.nutation_obl_deg,
            });
        }
    }))
}

unsafe extern "C" fn delta_t_trampoline<P: EphemerisProvider>(
    user_data: *mut c_void,
    jd_ut1: f64,
    conventions: *const ConventionsC,
    out: *mut DeltaTEstimateC,
) -> i32 {
    if user_data.is_null() || out.is_null() {
        return invalid_call();
    }
    // SAFETY: the caller promises a readable struct or null.
    let Some(conventions) = (unsafe { read_conventions(conventions) }) else {
        return invalid_call();
    };
    // SAFETY: `user_data` is the `Exported` box registered with this vtable.
    let this = unsafe { &*user_data.cast::<Exported<P>>() };
    // SAFETY: the caller promises a writable struct.
    status(
        this.provider
            .delta_t(jd_ut1, conventions.delta_t)
            .map(|v| unsafe { out.write(DeltaTEstimateC::of(v)) }),
    )
}

unsafe extern "C" fn dut1_trampoline<P: EphemerisProvider>(
    user_data: *mut c_void,
    jd_utc: f64,
    out: *mut f64,
) -> i32 {
    if user_data.is_null() || out.is_null() {
        return invalid_call();
    }
    // SAFETY: `user_data` is the `Exported` box registered with this vtable.
    let this = unsafe { &*user_data.cast::<Exported<P>>() };
    // SAFETY: the caller promises a writable f64.
    status(
        this.provider
            .dut1_seconds(jd_utc)
            .map(|v| unsafe { out.write(v) }),
    )
}

unsafe extern "C" fn ayanamsha_trampoline<P: EphemerisProvider>(
    user_data: *mut c_void,
    jd: f64,
    scale: u32,
    ayanamsha: u16,
    basis: u32,
    conventions: *const ConventionsC,
    out: *mut f64,
) -> i32 {
    if user_data.is_null() || out.is_null() {
        return invalid_call();
    }
    let (Some(scale), Some(ayanamsha), Some(basis), Some(conventions)) = (
        TimeScale::from_id(scale),
        Ayanamsha::from_id(ayanamsha),
        basis_from_id(basis),
        // SAFETY: the caller promises a readable struct or null.
        unsafe { read_conventions(conventions) },
    ) else {
        return invalid_call();
    };
    // SAFETY: `user_data` is the `Exported` box registered with this vtable.
    let this = unsafe { &*user_data.cast::<Exported<P>>() };
    // SAFETY: the caller promises a writable f64.
    status(
        this.provider
            .ayanamsha_deg(jd, scale, ayanamsha, basis, conventions)
            .map(|v| unsafe { out.write(v) }),
    )
}

unsafe extern "C" fn horizon_event_trampoline<P: EphemerisProvider>(
    user_data: *mut c_void,
    request: *const HorizonRequestC,
    out_jd_ut1: *mut f64,
    out_found: *mut u8,
) -> i32 {
    if user_data.is_null() || request.is_null() || out_jd_ut1.is_null() || out_found.is_null() {
        return invalid_call();
    }
    // SAFETY: `user_data` is the `Exported` box registered with this vtable;
    // the caller promises a readable request.
    let (this, raw) = unsafe { (&*user_data.cast::<Exported<P>>(), &*request) };
    if raw.struct_size != size_of_u32::<HorizonRequestC>() {
        return invalid_call();
    }
    let (Some(body), Some(kind), Some(disc), Some(refraction)) = (
        Body::from_id(raw.body),
        HorizonEventKind::from_id(raw.kind),
        DiscPoint::from_id(raw.disc),
        Refraction::from_id(
            raw.refraction,
            Atmosphere::given(raw.pressure_hpa, raw.temperature_c),
        ),
    ) else {
        return invalid_call();
    };
    let (Ok(place), Ok(from)) = (raw.observer.place(), JulianDay::try_new(raw.from_jd_ut1)) else {
        return invalid_call();
    };
    let (Some(model), Some(conventions)) = (raw.model(), raw.conventions.conventions()) else {
        return invalid_call();
    };
    let request = HorizonRequest {
        body,
        kind,
        place,
        from,
        window_days: raw.window_days,
        horizon: Horizon {
            disc,
            refraction,
            altitude_deg: raw.altitude_deg,
            model,
        },
        conventions,
    };
    status(this.provider.horizon_event(&request).map(|found| {
        // SAFETY: the caller promises two writable outs.
        unsafe {
            out_jd_ut1.write(found.map_or(0.0, JulianDay::get));
            out_found.write(u8::from(found.is_some()));
        }
    }))
}

/// Writes a string into a caller's buffer under the size-then-fill
/// protocol, and reports the length it wanted either way.
///
/// One helper for both native trampolines, because the protocol is the
/// thing that has to be identical between them: a caller writes the loop
/// once and uses it for both.
///
/// # Safety
///
/// `out` must be null or valid for `capacity` bytes; `out_len` must be
/// null or writable.
unsafe fn fill(text: &str, out: *mut c_char, capacity: usize, out_len: *mut usize) {
    if !out_len.is_null() {
        // SAFETY: the caller promises a writable slot.
        unsafe { out_len.write(text.len()) };
    }
    if out.is_null() || capacity < text.len() {
        // Too small, or a size query. The length is already reported, and
        // a partial answer is worse than none: JSON cut in half parses as
        // nothing and reads as something.
        return;
    }
    // SAFETY: the caller promises `capacity` writable bytes and the
    // length fits, checked above.
    unsafe {
        ptr::copy_nonoverlapping(text.as_ptr().cast::<c_char>(), out, text.len());
    }
}

/// # Safety
///
/// As [`NativeManifestFn`].
unsafe extern "C" fn native_manifest_trampoline<P: EphemerisProvider>(
    user_data: *mut c_void,
    out_json: *mut c_char,
    capacity: usize,
    out_len: *mut usize,
) -> i32 {
    if user_data.is_null() {
        return ProviderCode::Invalid as i32;
    }
    // SAFETY: the caller promises `user_data` came from this provider.
    let exported = unsafe { &*user_data.cast::<Exported<P>>() };
    match exported.provider.native_manifest() {
        Ok(manifest) => {
            // SAFETY: the caller's contract for the buffer.
            unsafe { fill(&manifest, out_json, capacity, out_len) };
            0
        }
        Err(error) => error.code(),
    }
}

/// # Safety
///
/// As [`NativeCallFn`].
unsafe extern "C" fn native_call_trampoline<P: EphemerisProvider>(
    user_data: *mut c_void,
    function: *const c_char,
    arguments_json: *const c_char,
    out_json: *mut c_char,
    capacity: usize,
    out_len: *mut usize,
) -> i32 {
    if user_data.is_null() || function.is_null() {
        return ProviderCode::Invalid as i32;
    }
    // SAFETY: the caller promises `user_data` came from this provider.
    let exported = unsafe { &*user_data.cast::<Exported<P>>() };
    // SAFETY: the caller promises NUL-terminated strings.
    let (name, arguments) = unsafe {
        (
            CStr::from_ptr(function).to_str(),
            if arguments_json.is_null() {
                Ok("{}")
            } else {
                CStr::from_ptr(arguments_json).to_str()
            },
        )
    };
    let (Ok(name), Ok(arguments)) = (name, arguments) else {
        return ProviderCode::Invalid as i32;
    };
    match exported.provider.native_call(name, arguments) {
        Ok(answer) => {
            // SAFETY: the caller's contract for the buffer.
            unsafe { fill(&answer, out_json, capacity, out_len) };
            0
        }
        Err(error) => error.code(),
    }
}

unsafe extern "C" fn crossings_trampoline<P: EphemerisProvider>(
    user_data: *mut c_void,
    request: *const CrossingRequestC,
    out_events: *mut CrossingEventC,
    capacity: u32,
    out_count: *mut u32,
) -> i32 {
    if user_data.is_null()
        || request.is_null()
        || out_count.is_null()
        || (out_events.is_null() && capacity > 0)
    {
        return invalid_call();
    }
    // SAFETY: `user_data` is the `Exported` box registered with this vtable;
    // the caller promises a readable request.
    let (this, raw) = unsafe { (&*user_data.cast::<Exported<P>>(), &*request) };
    if raw.struct_size != size_of_u32::<CrossingRequestC>() {
        return invalid_call();
    }
    let Some(first) = Body::from_id(raw.first_body) else {
        return invalid_call();
    };
    let second = (raw.quantity_kind == 2).then(|| Body::from_id(raw.second_body));
    let second = match second {
        Some(None) => return invalid_call(),
        Some(Some(body)) => Some(body),
        None => None,
    };
    let Some(quantity) = Quantity::from_parts(
        raw.quantity_kind,
        first,
        second,
        raw.coefficient_a,
        raw.coefficient_b,
    ) else {
        return invalid_call();
    };
    let (Ok(frame), Ok(from), Ok(to)) = (
        Frame::try_from_bits(raw.frame_bits),
        JulianDay::try_new(raw.from_jd_ut1),
        JulianDay::try_new(raw.to_jd_ut1),
    ) else {
        return invalid_call();
    };
    let observer = if raw.has_observer == 0 {
        None
    } else {
        match raw.observer.place() {
            Ok(place) => Some(place),
            Err(_) => return invalid_call(),
        }
    };
    let Some(conventions) = raw.conventions.conventions() else {
        return invalid_call();
    };
    let request = CrossingRequest {
        quantity,
        lattice: Lattice {
            origin_deg: raw.origin_deg,
            step_deg: raw.step_deg,
        },
        from,
        to,
        tolerance_days: raw.tolerance_days,
        frame,
        observer,
        conventions,
    };
    status(this.provider.crossings(&request).map(|events| {
        // SAFETY: the caller promises a writable count and a buffer of
        // `capacity` events.
        unsafe {
            out_count.write(u32::try_from(events.len()).unwrap_or(u32::MAX));
            for (index, event) in events.iter().take(capacity as usize).enumerate() {
                out_events.add(index).write(CrossingEventC::of(event));
            }
        }
    }))
}

/// An [`Exported`] provider seen through its vtable, tied to the box's
/// lifetime so the pointers inside stay valid.
///
/// ```
/// use teistro_port_ephemeris::{EphemerisProvider, Exported, TestProvider};
///
/// let exported = Exported::new(TestProvider::new());
/// let bound = exported.bound()?;
/// // The native operations cross too.
/// assert_eq!(bound.native_call("tp_echo", r#"{"value": 3}"#)?, r#"{"value":3.0}"#);
/// # Ok::<(), teistro_port_ephemeris::ProviderError>(())
/// ```
pub struct ExportedVtable<'a> {
    provider: VtableProvider,
    owner: core::marker::PhantomData<&'a ()>,
}

impl core::fmt::Debug for ExportedVtable<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.provider.fmt(f)
    }
}

impl EphemerisProvider for ExportedVtable<'_> {
    fn capabilities(&self) -> Capabilities {
        self.provider.capabilities()
    }

    fn positions(&self, request: &PositionRequest<'_>) -> Result<PositionColumns, ProviderError> {
        self.provider.positions(request)
    }

    fn obliquity(
        &self,
        jd: f64,
        scale: TimeScale,
        conventions: Conventions,
    ) -> Result<Obliquity, ProviderError> {
        self.provider.obliquity(jd, scale, conventions)
    }

    fn delta_t(&self, jd_ut1: f64, model: DeltaTModel) -> Result<DeltaTEstimate, ProviderError> {
        self.provider.delta_t(jd_ut1, model)
    }

    fn ayanamsha_deg(
        &self,
        jd: f64,
        scale: TimeScale,
        ayanamsha: Ayanamsha,
        basis: AyanamshaBasis,
        conventions: Conventions,
    ) -> Result<f64, ProviderError> {
        self.provider
            .ayanamsha_deg(jd, scale, ayanamsha, basis, conventions)
    }

    fn dut1_seconds(&self, jd_utc: f64) -> Result<f64, ProviderError> {
        self.provider.dut1_seconds(jd_utc)
    }

    fn horizon_event(
        &self,
        request: &HorizonRequest,
    ) -> Result<Option<JulianDay<Ut1>>, ProviderError> {
        self.provider.horizon_event(request)
    }

    fn angles(&self, request: &AnglesRequest) -> Result<Angles, ProviderError> {
        self.provider.angles(request)
    }

    fn crossings(&self, request: &CrossingRequest) -> Result<Vec<Event>, ProviderError> {
        self.provider.crossings(request)
    }

    fn native_manifest(&self) -> Result<String, ProviderError> {
        self.provider.native_manifest()
    }

    fn native_call(&self, function: &str, arguments_json: &str) -> Result<String, ProviderError> {
        self.provider.native_call(function, arguments_json)
    }
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    #![allow(clippy::panic, clippy::unwrap_used, reason = "tests fail by panicking")]

    use teistro_core::quantity::{Altitude, Latitude, Longitude};

    use super::*;
    use crate::frame::Zodiac;
    use crate::test_provider::TestProvider;

    #[test]
    fn a_rust_provider_round_trips_through_its_vtable() {
        let exported = Exported::new(TestProvider::new());
        // SAFETY: the box outlives the bound provider in this test.
        let bound = unsafe {
            VtableProvider::bind(Exported::<TestProvider>::vtable(), exported.user_data())
        }
        .unwrap();
        let direct = exported.provider().capabilities();
        assert_eq!(bound.capabilities(), direct);
        let jds = [2_460_000.5, 2_460_100.5];
        let request = PositionRequest::new(
            &jds,
            TimeScale::Ut1,
            &[Body::Sun, Body::Moon],
            Frame::CANONICAL,
        );
        let via_vtable = bound.positions(&request).unwrap();
        let via_trait = exported.provider().positions(&request).unwrap();
        assert!(via_vtable.bit_identical(&via_trait));
        assert_eq!(via_vtable.frame, via_trait.frame);
        let stated = Conventions::STANDARD;
        assert!(bound.obliquity(2_460_000.5, TimeScale::Tt, stated).is_err());
        assert!(bound.delta_t(2_460_000.5, stated.delta_t).is_err());
        assert!(bound.dut1_seconds(2_460_000.5).is_err());
        assert!(
            bound
                .ayanamsha_deg(
                    2_460_000.5,
                    TimeScale::Tt,
                    Ayanamsha::Lahiri,
                    AyanamshaBasis::True,
                    stated
                )
                .is_err()
        );
        let place = Place::new(
            Latitude::literal(27.7172),
            Longitude::literal(85.324),
            Altitude::literal(1400.0),
        );
        let horizon = HorizonRequest {
            body: Body::Sun,
            kind: HorizonEventKind::Rise,
            place,
            from: JulianDay::literal(2_460_000.5),
            window_days: 1.0,
            horizon: Horizon::CENTRE_NO_REFRACTION,
            conventions: Conventions::STANDARD,
        };
        assert!(matches!(
            bound.horizon_event(&horizon),
            Err(ProviderError::Unsupported { .. })
        ));
        let crossings = CrossingRequest {
            quantity: Quantity::Longitude(Body::Sun),
            lattice: Lattice::SIGNS,
            from: JulianDay::literal(2_460_000.5),
            to: JulianDay::literal(2_460_030.5),
            tolerance_days: 1e-7,
            frame: Frame::CANONICAL,
            observer: None,
            conventions: Conventions::STANDARD,
        };
        assert!(matches!(
            bound.crossings(&crossings),
            Err(ProviderError::Unsupported { .. })
        ));
        let through_box = exported.bound().unwrap();
        assert!(
            through_box
                .positions(&request)
                .unwrap()
                .bit_identical(&via_trait)
        );
        assert!(format!("{through_box:?}").contains("test-provider"));
    }

    /// The engine's own operations cross the box's C path as the
    /// positions do: a forward left out answered them `Unsupported`.
    #[test]
    fn the_native_operations_cross_the_boxed_vtable() {
        let exported = Exported::new(TestProvider::new());
        let bound = exported.bound().unwrap();
        assert_eq!(
            bound.native_manifest().unwrap(),
            TestProvider::new().native_manifest().unwrap()
        );
        assert_eq!(
            bound
                .native_call("tp_sum", r#"{"values": [1, 2]}"#)
                .unwrap(),
            TestProvider::new()
                .native_call("tp_sum", r#"{"values": [1, 2]}"#)
                .unwrap()
        );
        assert!(bound.native().is_some());
    }

    /// The test provider with a horizon override that keeps what it was
    /// asked, so a test can read the request as it arrived through C.
    struct KeepsTheHorizon(TestProvider, std::sync::Mutex<Vec<HorizonRequest>>);

    impl EphemerisProvider for KeepsTheHorizon {
        fn capabilities(&self) -> Capabilities {
            self.0.capabilities()
        }

        fn positions(
            &self,
            request: &PositionRequest<'_>,
        ) -> Result<PositionColumns, ProviderError> {
            self.0.positions(request)
        }

        fn horizon_event(
            &self,
            request: &HorizonRequest,
        ) -> Result<Option<JulianDay<Ut1>>, ProviderError> {
            self.1
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .push(*request);
            Ok(Some(request.from))
        }
    }

    #[test]
    fn an_air_crosses_the_vtable_resolved_at_the_place() {
        let exported = Exported::new(KeepsTheHorizon(
            TestProvider::new(),
            std::sync::Mutex::default(),
        ));
        // SAFETY: the box outlives the bound provider in this test.
        let bound = unsafe {
            VtableProvider::bind(Exported::<KeepsTheHorizon>::vtable(), exported.user_data())
        }
        .unwrap();
        let place = Place::new(
            Latitude::literal(27.7172),
            Longitude::literal(85.324),
            Altitude::literal(1400.0),
        );
        let named = [
            Horizon::CENTRE_NO_REFRACTION,
            Horizon::UPPER_LIMB_REFRACTION,
            Horizon::CENTRE_REFRACTION,
            Horizon::from_convention(teistro_core::settings::SunriseConvention::Atmospheric {
                which: teistro_core::settings::Sunrise::UpperLimbRefraction,
                air: Atmosphere::STANDARD,
            }),
            Horizon::from_convention(teistro_core::settings::SunriseConvention::Atmospheric {
                which: teistro_core::settings::Sunrise::LowerLimbRefraction,
                air: Atmosphere::given(987.0, -4.5),
            }),
        ];
        // Every part of the model and the conventions cross with it.
        let model = HorizonModel {
            refraction: RefractionFormula::Saemundsson,
            disc_size: DiscSize::Fixed {
                semidiameter_arcmin: 16.0,
            },
            radii: Radii::Custom {
                sun_km: 696_000.0,
                moon_km: 1_738.0,
            },
            latitude: RisingLatitude::Zero,
            dip: Dip::Refracted,
            altitude_deg: 0.25,
        };
        let stated = Conventions {
            delta_t: DeltaTModel::Custom { seconds: 69.25 },
            models: Models {
                precession: teistro_core::settings::Precession::Iau2006,
                nutation: teistro_core::settings::Nutation::Iau2000A,
                frame_bias: teistro_core::settings::FrameBias::Iau2000,
                sidereal_time: teistro_core::settings::SiderealTime::LongTerm,
            },
        };
        for (index, horizon) in named.into_iter().enumerate() {
            let (horizon, conventions) = if index == 0 {
                (horizon.with_model(model), stated)
            } else {
                (horizon, Conventions::STANDARD)
            };
            let request = HorizonRequest {
                body: Body::Sun,
                kind: HorizonEventKind::Rise,
                place,
                from: JulianDay::literal(2_460_000.5),
                window_days: 1.0,
                horizon,
                conventions,
            };
            assert_eq!(bound.horizon_event(&request).unwrap(), Some(request.from));
            let arrived = exported.provider().1.lock().unwrap().pop().unwrap();
            assert_eq!(
                (arrived.body, arrived.kind, arrived.place),
                (request.body, request.kind, place)
            );
            assert_eq!(arrived.horizon.disc, horizon.disc);
            assert_eq!(arrived.horizon.model, horizon.model);
            assert_eq!(arrived.conventions, conventions);
            // What arrives is the air the SDK's solver refracts by: a part
            // left to the standard comes resolved at the place's height.
            let expected = match horizon.refraction {
                Refraction::Atmosphere(air) => {
                    let air = air.at(place.altitude);
                    Refraction::Atmosphere(Atmosphere::given(air.pressure_hpa, air.temperature_c))
                }
                other => other,
            };
            assert_eq!(arrived.horizon.refraction, expected, "{horizon}");
        }
    }

    /// The test provider with a crossings override that answers one event
    /// a day, so a window longer than the first buffer makes the caller
    /// come back for more.
    struct DailyCrossings(TestProvider);

    impl EphemerisProvider for DailyCrossings {
        fn capabilities(&self) -> Capabilities {
            let mut capabilities = self.0.capabilities();
            capabilities.overrides = capabilities.overrides.with(Overrides::CROSSINGS);
            capabilities
        }

        fn positions(
            &self,
            request: &PositionRequest<'_>,
        ) -> Result<PositionColumns, ProviderError> {
            self.0.positions(request)
        }

        fn crossings(&self, request: &CrossingRequest) -> Result<Vec<Event>, ProviderError> {
            if request.observer.is_some() {
                return Err(ProviderError::unsupported("crossings: topocentric"));
            }
            let mut events = Vec::new();
            let mut day = request.from.get().ceil();
            let mut k = 0i64;
            while day < request.to.get() {
                events.push(Event {
                    instant: JulianDay::literal(day),
                    boundary_deg: request.lattice.line(k),
                    direction: if k % 2 == 0 {
                        Direction::Rising
                    } else {
                        Direction::Falling
                    },
                    evaluations: 0,
                });
                day += 1.0;
                k += 1;
            }
            Ok(events)
        }
    }

    #[test]
    fn a_crossings_override_round_trips_through_its_vtable_whatever_the_count() {
        let exported = Exported::new(DailyCrossings(TestProvider::new()));
        // SAFETY: the box outlives the bound provider in this test.
        let bound = unsafe {
            VtableProvider::bind(Exported::<DailyCrossings>::vtable(), exported.user_data())
        }
        .unwrap();
        assert!(bound.capabilities().has(Overrides::CROSSINGS));
        for days in [10u32, 64, 200] {
            let request = CrossingRequest {
                quantity: Quantity::ELONGATION,
                lattice: Lattice::TITHIS,
                from: JulianDay::literal(2_460_000.5),
                to: JulianDay::literal(2_460_000.5 + f64::from(days)),
                tolerance_days: 1e-7,
                frame: Frame::CANONICAL.with_zodiac(Zodiac::sidereal(Ayanamsha::Lahiri)),
                observer: None,
                conventions: Conventions::STANDARD,
            };
            let via_vtable = bound.crossings(&request).unwrap();
            let direct = exported.provider().crossings(&request).unwrap();
            assert_eq!(via_vtable, direct);
            assert_eq!(via_vtable.len(), usize::try_from(days).unwrap());
        }
        let topocentric = CrossingRequest {
            quantity: Quantity::Longitude(Body::Moon),
            lattice: Lattice::NAKSHATRAS,
            from: JulianDay::literal(2_460_000.5),
            to: JulianDay::literal(2_460_001.5),
            tolerance_days: 1e-7,
            frame: Frame::CANONICAL,
            observer: Some(Place::new(
                Latitude::literal(27.7172),
                Longitude::literal(85.324),
                Altitude::literal(1400.0),
            )),
            conventions: Conventions::STANDARD,
        };
        assert!(matches!(
            bound.crossings(&topocentric),
            Err(ProviderError::Unsupported { .. })
        ));
    }

    #[test]
    fn a_wrong_abi_or_a_bad_observer_is_refused() {
        let exported = Exported::new(TestProvider::new());
        let mut vtable = Exported::<TestProvider>::vtable();
        vtable.abi_version += 1;
        // SAFETY: the box outlives the call.
        let error = unsafe { VtableProvider::bind(vtable, exported.user_data()) }.unwrap_err();
        assert!(matches!(error, ProviderError::Invalid { .. }));
        let mut without = Exported::<TestProvider>::vtable();
        without.positions = None;
        // SAFETY: as above.
        assert!(unsafe { VtableProvider::bind(without, exported.user_data()) }.is_err());
        assert!(
            ObserverC {
                longitude_deg: 200.0,
                latitude_deg: 0.0,
                altitude_m: 0.0
            }
            .place()
            .is_err()
        );
    }
}
