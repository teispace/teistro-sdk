//! The astronomy layer of the Teistro SDK: everything above raw positions
//! (`docs/02-architecture/01-module-catalog.md`,
//! `01-research/platform/13-astronomy-layer.md`).
//!
//! - [`delta_t`](mod@delta_t) and [`scale`]: Delta T as the IERS table where measured
//!   and a cited model either side, with an uncertainty on every value,
//!   and the conversions between UT1 and TT;
//! - [`iau`]: the IAU routines ported from ERFA with a provenance table
//!   (ADR-0021): the Earth rotation angle, mean and apparent sidereal
//!   time, the obliquity, the IAU 2000B nutation, the refraction
//!   constants;
//! - [`sky`]: the obliquity record, the rotation between the ecliptic and
//!   the equator, and apparent sidereal time at a place;
//! - [`completion`]: frame completion over the ephemeris port, from the
//!   frame a provider returns to the frame a caller asks for, with the
//!   override policy deciding who does each step and every step stamped;
//! - [`precession`]: precession as a catalogue of models (Vondrák 2011,
//!   IAU 2006, IAU 1976, Newcomb) over the ported routines, with the mean
//!   obliquity each is consistent with;
//! - [`ayanamsha`]: the ayanamsha catalogue, every epoch-defined member
//!   computed by the SDK from its published epoch and value carried by
//!   precession, mean or with nutation, so a sidereal zodiac needs no
//!   provider override;
//! - [`houses`]: the twenty-two catalogued house systems from the meridian,
//!   the latitude and the obliquity, with the auxiliary points and the
//!   polar policy;
//! - [`solve`]: the shared boundary solver, one root finder every event
//!   search in the SDK goes through;
//! - [`rise_set`]: the rise and set solver under a horizon convention,
//!   with polar days and nights as reported states;
//! - [`terrain`]: a horizon profile, the terrain's elevation by azimuth,
//!   and the rise and set behind it beside the level horizon's;
//! - [`stars`]: the star table's places of date from the catalogue's ICRS
//!   astrometry: proper motion, parallax, deflection and aberration over
//!   the SDK's own Earth ephemeris, then the frame bias, precession and
//!   nutation; what the star-anchored ayanamshas read.
//! - [`phenomena`]: what a body looks like: elongation, phase, the disc,
//!   the horizontal parallax and the visual magnitude under the Almanac's
//!   models; and the equation of time beside the sidereal time in [`sky`].
//! - [`events`]: crossings of a longitude, a composite angle or a speed
//!   over a lattice of boundaries, and stations, one kernel over the
//!   boundary solver.
//!
//! ```
//! use teistro_astro::delta_t::{DeltaTModel, delta_t};
//! use teistro_core::quantity::{JulianDay, Ut1};
//!
//! let at = JulianDay::<Ut1>::literal(2_451_544.5);
//! let dt = delta_t(at, DeltaTModel::TableThenModel).expect("inside the table");
//! assert!((dt.seconds - 63.83).abs() < 0.02);
//! ```

#![cfg_attr(coverage_nightly, feature(coverage_attribute))]

pub mod ayanamsha;
pub mod completion;
pub mod crescent;
pub mod day_sky;
pub mod delta_t;
pub mod eclipse;
pub mod events;
pub mod houses;
pub mod iau;
pub mod lockstep;
pub mod mean_planets;
pub mod phenomena;
pub mod precession;
pub mod rise_set;
pub mod scale;
pub mod sidereal;
pub mod sky;
pub mod sky_pose;
pub mod sky_view;
pub mod solve;
pub mod stars;
pub mod terrain;
pub mod topocentric;
pub mod visibility;

#[rustfmt::skip]
mod generated;

pub use completion::{Completed, Completion, CompletionError, Implementation, Step};
pub use delta_t::{DeltaT, DeltaTModel, DeltaTSource, delta_t};
pub use rise_set::{DayEvents, HorizonEvent, Method};
pub use scale::{tt_from_ut1, tt_of, ut1_from_tt};
pub use sky::{
    Apparent, ApparentPositions, EarthAt, Observer, Spherical, earth_at, equation_of_time_seconds,
    obliquity, observer, sidereal_time_deg,
};
pub use solve::{
    Caps, Crossing, Minimum, Scan, SolveError, first_zero, first_zero_gridded, minimum,
    next_crossing, refine,
};
pub use topocentric::Station;

/// The README's examples, run as doctests so that the first page a
/// reader meets cannot drift from the crate.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
