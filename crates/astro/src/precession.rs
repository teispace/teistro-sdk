//! Precession as a catalogue of models over the ported IAU routines: the
//! matrix from the mean equator and equinox of J2000.0 to the mean of a
//! date, its inverse, the rotation between two dates, and the mean
//! obliquity each model is consistent with
//! (`docs/03-design/astro-timescales-and-frames.md`).
//!
//! The default is Vondrák, Capitaine and Wallace (2011), valid over two
//! hundred millennia either side of J2000.0, which the ayanamsha catalogue
//! needs for epochs in the first millennium BCE; IAU 2006 is the modern
//! short-term model; IAU 1976 and Newcomb are the older rotation-angle
//! formulations kept because several published ayanamsha constants were
//! fitted with them.
//!
//! ```
//! use teistro_astro::precession::{PrecessionModel, mean_obliquity_deg, to_date};
//! use teistro_core::quantity::{JulianDay, Tt};
//!
//! let tt = JulianDay::<Tt>::literal(2_451_545.0 + 36_525.0);
//! // The J2000.0 equinox seen from 2100: the equinox has moved west, so the
//! // old one lies about 1.39° east along the equator.
//! let x = to_date(PrecessionModel::Vondrak2011, tt, [1.0, 0.0, 0.0]);
//! assert!((x[1].atan2(x[0]).to_degrees() - 1.28).abs() < 0.02);
//! assert!((mean_obliquity_deg(PrecessionModel::Iau2006, tt) - 23.426).abs() < 0.001);
//! ```

use serde::{Deserialize, Serialize};
use teistro_core::error::Error;
use teistro_core::quantity::{JulianDay, Tt};
use teistro_core::settings::Precession;

use crate::iau::vector::{Matrix3, Vector3, ir, rx, rxp, ry, rz, trxp};
use crate::iau::{DAS2R, DJ00, DJC, DJY, RAD2DEG, ltp, obl06, obl80, p06};

/// A precession model.
///
/// ```
/// use teistro_astro::precession::PrecessionModel;
///
/// assert_eq!(PrecessionModel::default(), PrecessionModel::Vondrak2011);
/// // Written as its key.
/// for model in [PrecessionModel::Vondrak2011, PrecessionModel::Iau2006, PrecessionModel::Iau1976, PrecessionModel::Newcomb] {
///     assert_eq!(serde_json::to_string(&model)?, format!("\"{}\"", model.key()));
/// }
/// assert_eq!(serde_json::from_str::<PrecessionModel>(r#""IAU_2006""#)?, PrecessionModel::Iau2006);
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PrecessionModel {
    /// Vondrák, Capitaine and Wallace (2011): the long-term model, the
    /// default.
    #[default]
    #[serde(rename = "VONDRAK_2011")]
    Vondrak2011,
    /// IAU 2006 (Capitaine, Wallace and Chapront 2003, P03).
    #[serde(rename = "IAU_2006")]
    Iau2006,
    /// IAU 1976 (Lieske, Lederle, Fricke and Morando 1977), the
    /// rotation-angle formulation.
    #[serde(rename = "IAU_1976")]
    Iau1976,
    /// Newcomb's precession in Kinoshita's (1975) form, referred to B1850.
    Newcomb,
}

impl PrecessionModel {
    /// The model a context's `frame.precession` names; `None` for one this
    /// crate does not implement.
    ///
    /// ```
    /// use teistro_astro::precession::PrecessionModel;
    /// use teistro_core::settings::Precession;
    ///
    /// for knob in Precession::ALL {
    ///     let model = PrecessionModel::from_knob(*knob).expect("every precession the settings name");
    ///     assert_eq!(model.knob(), *knob);
    ///     assert_eq!(model.key(), knob.key());
    /// }
    /// // The root setting is the SDK's default model.
    /// assert_eq!(PrecessionModel::from_knob(Precession::Vondrak2011), Some(PrecessionModel::default()));
    /// ```
    #[must_use]
    pub const fn from_knob(knob: Precession) -> Option<PrecessionModel> {
        match knob {
            Precession::Vondrak2011 => Some(PrecessionModel::Vondrak2011),
            Precession::Iau2006 => Some(PrecessionModel::Iau2006),
            Precession::Iau1976 => Some(PrecessionModel::Iau1976),
            Precession::Newcomb => Some(PrecessionModel::Newcomb),
            _ => None,
        }
    }

    /// The model a context's `frame.precession` names, for an SDK step
    /// that precesses: [`PrecessionModel::from_knob`], or the setting
    /// named in a refusal for one this crate does not implement.
    ///
    /// ```
    /// use teistro_astro::precession::PrecessionModel;
    /// use teistro_core::settings::Precession;
    ///
    /// assert_eq!(PrecessionModel::of_setting(Precession::Iau2006)?, PrecessionModel::Iau2006);
    /// # Ok::<(), teistro_core::error::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// `UNSUPPORTED` on `frame.precession` for a model the SDK's steps do
    /// not implement.
    pub fn of_setting(knob: Precession) -> Result<PrecessionModel, Error> {
        PrecessionModel::from_knob(knob).ok_or_else(|| {
            Error::unsupported(format!(
                "the SDK's steps do not implement the {} precession",
                knob.key()
            ))
            .with_field("frame.precession")
        })
    }

    /// The setting that names this model.
    ///
    /// ```
    /// use teistro_astro::precession::PrecessionModel;
    /// use teistro_core::settings::Precession;
    ///
    /// assert_eq!(PrecessionModel::Vondrak2011.knob(), Precession::Vondrak2011);
    /// assert_eq!(PrecessionModel::from_knob(PrecessionModel::Iau1976.knob()), Some(PrecessionModel::Iau1976));
    /// ```
    #[must_use]
    pub const fn knob(self) -> Precession {
        match self {
            PrecessionModel::Vondrak2011 => Precession::Vondrak2011,
            PrecessionModel::Iau2006 => Precession::Iau2006,
            PrecessionModel::Iau1976 => Precession::Iau1976,
            PrecessionModel::Newcomb => Precession::Newcomb,
        }
    }

    /// The stable key.
    ///
    /// ```
    /// use teistro_astro::precession::PrecessionModel;
    ///
    /// assert_eq!(PrecessionModel::Newcomb.key(), "NEWCOMB");
    /// ```
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            PrecessionModel::Vondrak2011 => "VONDRAK_2011",
            PrecessionModel::Iau2006 => "IAU_2006",
            PrecessionModel::Iau1976 => "IAU_1976",
            PrecessionModel::Newcomb => "NEWCOMB",
        }
    }
}

/// **Vondrák's precession as the sky reads it**: the matrix
/// ([`ltp::ltp`]) and the mean obliquity ([`ltp::ltpeps`]) on a grid of
/// nodes every [`PRECESSION_STEP_DAYS`] from J2000.0, read between the two
/// nodes either side by the cubic through the four nearest
/// (`03-design/precession-grid.md`).
///
/// The series are a cubic and periodic terms whose shortest period is
/// 157.87 years, so the cubic's remainder, at most h⁴/24 · max|f⁗| · 9/16,
/// is under 1e-15 rad at h = 16 days for every element: below the last bit
/// of an angle near one radian. A node is summed once a thread and an
/// instant between is a few multiplications, where the series are 32
/// periodic terms of sines and cosines at every instant a search tries.
/// On a node it is the series' own value.
fn vondrak(tt: JulianDay<Tt>) -> (Matrix3, f64) {
    let (date1, date2) = tt.split();
    let steps = ((date1 - DJ00) + date2) / PRECESSION_STEP_DAYS;
    let node = steps.floor();
    let x = steps - node;
    let (m1, e1) = vondrak_node(node);
    if x == 0.0 {
        return (m1, e1);
    }
    let (m0, e0) = vondrak_node(node - 1.0);
    let (m2, e2) = vondrak_node(node + 1.0);
    let (m3, e3) = vondrak_node(node + 2.0);
    // Lagrange's cubic through the nodes at -1, 0, 1 and 2, read at x.
    let (xm, xp, x2) = (x - 1.0, x + 1.0, x - 2.0);
    let w0 = -x * xm * x2 / 6.0;
    let w1 = xp * xm * x2 / 2.0;
    let w2 = -xp * x * x2 / 2.0;
    let w3 = xp * x * xm / 6.0;
    let at = |a: f64, b: f64, c: f64, d: f64| w0 * a + w1 * b + w2 * c + w3 * d;
    let mut matrix = m1;
    let rows = m0.iter().zip(&m1).zip(&m2).zip(&m3);
    for (cells, (((r0, r1), r2), r3)) in matrix.iter_mut().zip(rows) {
        let columns = r0.iter().zip(r1).zip(r2).zip(r3);
        for (cell, (((a, b), c), d)) in cells.iter_mut().zip(columns) {
            *cell = at(*a, *b, *c, *d);
        }
    }
    (matrix, at(e0, e1, e2, e3))
}

/// The grid's spacing, days.
const PRECESSION_STEP_DAYS: f64 = 16.0;

/// Vondrák's matrix and mean obliquity at a grid node (a whole number of
/// steps from J2000.0), summed once a thread and kept direct-mapped by
/// the node: consecutive nodes take consecutive slots, so a span of
/// [`PRECESSION_NODES`] nodes (about eleven years) is held whole.
fn vondrak_node(node: f64) -> (Matrix3, f64) {
    type Kept = [Option<(u64, Matrix3, f64)>; PRECESSION_NODES];
    thread_local! {
        static KEPT: core::cell::RefCell<Kept> =
            const { core::cell::RefCell::new([None; PRECESSION_NODES]) };
    }
    let key = node.to_bits();
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a whole number of steps, wrapped into the slots"
    )]
    let slot = node.rem_euclid(PRECESSION_NODES_F64) as usize;
    let kept = KEPT.with_borrow(|kept| kept.get(slot).copied().flatten());
    if let Some((bits, matrix, obliquity)) = kept {
        if bits == key {
            return (matrix, obliquity);
        }
    }
    let epoch = 2000.0 + node * PRECESSION_STEP_DAYS / DJY;
    let found = (ltp::ltp(epoch), ltp::ltpeps(epoch).1);
    KEPT.with_borrow_mut(|kept| {
        if let Some(entry) = kept.get_mut(slot) {
            *entry = Some((key, found.0, found.1));
        }
    });
    found
}

/// How many grid nodes a thread keeps: 256 nodes, 4096 days, about
/// 23 KiB.
const PRECESSION_NODES: usize = 256;

/// [`PRECESSION_NODES`] as the node arithmetic reads it.
const PRECESSION_NODES_F64: f64 = 256.0;

/// The three equatorial precession angles (ζ, z, θ), radians, of the
/// rotation-angle models.
fn rotation_angles(model: PrecessionModel, tt: JulianDay<Tt>) -> (f64, f64, f64) {
    let (date1, date2) = tt.split();
    match model {
        PrecessionModel::Iau1976 => {
            // Lieske et al. (1977), Julian centuries from J2000.0.
            let t = ((date1 - DJ00) + date2) / DJC;
            let zeta = ((0.017_998 * t + 0.301_88) * t + 2306.2181) * t;
            let z = ((0.018_203 * t + 1.094_68) * t + 2306.2181) * t;
            let theta = ((-0.041_833 * t - 0.426_65) * t + 2004.3109) * t;
            (zeta * DAS2R, z * DAS2R, theta * DAS2R)
        }
        PrecessionModel::Newcomb => {
            // Kinoshita (1975): tropical millennia from B1850.
            const B1850: f64 = 2_396_758.203_581_0;
            const MILLENNIUM: f64 = 365_242.198_782;
            let t1 = (DJ00 - B1850) / MILLENNIUM;
            let t2 = ((date1 - B1850) + date2) / MILLENNIUM;
            let dt = t2 - t1;
            let dt2 = dt * dt;
            let dt3 = dt2 * dt;
            let z1 = 23_035.554_8 + 139.720 * t1 + 0.069 * t1 * t1;
            let zeta = z1 * dt + (30.242 - 0.269 * t1) * dt2 + 17.996 * dt3;
            let z = z1 * dt + (109.478 - 0.387 * t1) * dt2 + 18.324 * dt3;
            let theta = (20_051.125 - 85.294 * t1 - 0.365 * t1 * t1) * dt
                + (-42.647 - 0.365 * t1) * dt2
                - 41.802 * dt3;
            (zeta * DAS2R, z * DAS2R, theta * DAS2R)
        }
        // The matrix models never reach here.
        PrecessionModel::Vondrak2011 | PrecessionModel::Iau2006 => (0.0, 0.0, 0.0),
    }
}

/// The precession matrix from the mean equator and equinox of J2000.0 to
/// the mean equator and equinox of a TT date, without the frame bias.
///
/// ```
/// use teistro_astro::precession::{PrecessionModel, matrix};
/// use teistro_core::quantity::{JulianDay, Tt};
///
/// // No precession at J2000.0 itself.
/// let at_epoch = matrix(PrecessionModel::Vondrak2011, JulianDay::<Tt>::literal(2_451_545.0));
/// for (row, unit) in at_epoch.iter().zip([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]) {
///     assert!(row.iter().zip(unit).all(|(a, b)| (a - b).abs() < 1e-9));
/// }
/// ```
#[must_use]
pub fn matrix(model: PrecessionModel, tt: JulianDay<Tt>) -> Matrix3 {
    match model {
        PrecessionModel::Vondrak2011 => vondrak(tt).0,
        PrecessionModel::Iau2006 => {
            let (date1, date2) = tt.split();
            p06::bp06(date1, date2).1
        }
        PrecessionModel::Iau1976 | PrecessionModel::Newcomb => {
            // The 323 Euler rotation, as ERFA's `pmat76` composes it.
            let (zeta, z, theta) = rotation_angles(model, tt);
            let mut r = ir();
            rz(-zeta, &mut r);
            ry(theta, &mut r);
            rz(-z, &mut r);
            r
        }
    }
}

/// A J2000.0 mean equatorial vector precessed to the mean equator and
/// equinox of a TT date.
///
/// ```
/// use teistro_astro::precession::{PrecessionModel, equatorial_to_ecliptic, mean_obliquity_rad, to_date};
/// use teistro_astro::iau::{RAD2DEG, vector::c2s};
/// use teistro_core::quantity::{JulianDay, Tt};
///
/// let j2000 = JulianDay::<Tt>::literal(2_451_545.0);
/// let j2100 = JulianDay::<Tt>::literal(2_451_545.0 + 36_525.0);
/// // The J2000.0 equinox a century on: about 1.397° of longitude, the general precession.
/// let model = PrecessionModel::Vondrak2011;
/// let of_date = to_date(model, j2100, [1.0, 0.0, 0.0]);
/// let (longitude, _) = c2s(&equatorial_to_ecliptic(of_date, mean_obliquity_rad(model, j2100)));
/// assert!((longitude * RAD2DEG - 1.397).abs() < 0.001);
/// ```
#[must_use]
pub fn to_date(model: PrecessionModel, tt: JulianDay<Tt>, v: Vector3) -> Vector3 {
    rxp(&matrix(model, tt), &v)
}

/// A mean-of-date equatorial vector precessed back to J2000.0.
///
/// ```
/// use teistro_astro::precession::{PrecessionModel, to_date, to_j2000};
/// use teistro_core::quantity::{JulianDay, Tt};
///
/// let j2000 = JulianDay::<Tt>::literal(2_451_545.0);
/// let j2100 = JulianDay::<Tt>::literal(2_451_545.0 + 36_525.0);
/// // And back.
/// let v = [0.6, 0.0, 0.8];
/// let back = to_j2000(PrecessionModel::Iau2006, j2100, to_date(PrecessionModel::Iau2006, j2100, v));
/// assert!(back.iter().zip(v).all(|(a, b)| (a - b).abs() < 1e-14));
/// ```
#[must_use]
pub fn to_j2000(model: PrecessionModel, tt: JulianDay<Tt>, v: Vector3) -> Vector3 {
    trxp(&matrix(model, tt), &v)
}

/// A mean-of-date equatorial vector carried from one TT date to another.
///
/// ```
/// use teistro_astro::precession::{PrecessionModel, between, to_date};
/// use teistro_core::quantity::{JulianDay, Tt};
///
/// let j2000 = JulianDay::<Tt>::literal(2_451_545.0);
/// let j2100 = JulianDay::<Tt>::literal(2_451_545.0 + 36_525.0);
/// // From J2000.0, the same as to the date.
/// let v = [0.6, 0.0, 0.8];
/// let model = PrecessionModel::Iau1976;
/// let carried = between(model, j2000, j2100, v);
/// assert!(carried.iter().zip(to_date(model, j2100, v)).all(|(a, b)| (a - b).abs() < 1e-12));
/// ```
#[must_use]
pub fn between(
    model: PrecessionModel,
    from: JulianDay<Tt>,
    to: JulianDay<Tt>,
    v: Vector3,
) -> Vector3 {
    to_date(model, to, to_j2000(model, from, v))
}

/// The mean obliquity of the ecliptic consistent with a precession model,
/// radians: Vondrák's own series, IAU 2006's polynomial, IAU 1980's for
/// IAU 1976, and Newcomb's referred to 1850.
///
/// ```
/// use teistro_astro::precession::{PrecessionModel, mean_obliquity_rad};
/// use teistro_astro::iau::DAS2R;
/// use teistro_core::quantity::{JulianDay, Tt};
///
/// let j2000 = JulianDay::<Tt>::literal(2_451_545.0);
/// // 84381.406″ by IAU 2006 and 84381.448″ by IAU 1980.
/// assert!((mean_obliquity_rad(PrecessionModel::Iau2006, j2000) / DAS2R - 84_381.406).abs() < 1e-6);
/// assert!((mean_obliquity_rad(PrecessionModel::Iau1976, j2000) / DAS2R - 84_381.448).abs() < 1e-6);
/// ```
#[must_use]
pub fn mean_obliquity_rad(model: PrecessionModel, tt: JulianDay<Tt>) -> f64 {
    let (date1, date2) = tt.split();
    match model {
        PrecessionModel::Vondrak2011 => vondrak(tt).1,
        PrecessionModel::Iau2006 => obl06(date1, date2),
        PrecessionModel::Iau1976 => obl80(date1, date2),
        PrecessionModel::Newcomb => {
            let t = ((date1 - 2_396_758.0) + date2) / DJC;
            (((0.0017 * t - 0.0085) * t - 46.837) * t + 84_451.68) * DAS2R
        }
    }
}

/// The mean obliquity consistent with a model, degrees.
///
/// ```
/// use teistro_astro::precession::{PrecessionModel, mean_obliquity_deg};
/// use teistro_core::quantity::{JulianDay, Tt};
///
/// let j2000 = JulianDay::<Tt>::literal(2_451_545.0);
/// assert!((mean_obliquity_deg(PrecessionModel::Vondrak2011, j2000) - 23.439_279).abs() < 1e-5);
/// ```
#[must_use]
pub fn mean_obliquity_deg(model: PrecessionModel, tt: JulianDay<Tt>) -> f64 {
    mean_obliquity_rad(model, tt) * RAD2DEG
}

/// [`matrix`] and [`mean_obliquity_deg`] at one instant, to their bits.
/// Vondrák's come of one reading of the grid, which the two calls would
/// each make.
pub(crate) fn matrix_and_obliquity_deg(
    model: PrecessionModel,
    tt: JulianDay<Tt>,
) -> (Matrix3, f64) {
    match model {
        PrecessionModel::Vondrak2011 => {
            let (matrix, obliquity) = vondrak(tt);
            (matrix, obliquity * RAD2DEG)
        }
        _ => (matrix(model, tt), mean_obliquity_deg(model, tt)),
    }
}

/// Rotates a mean equatorial vector of date into the ecliptic of the same
/// date (about the x axis by the obliquity).
///
/// ```
/// use teistro_astro::precession::equatorial_to_ecliptic;
/// use teistro_astro::iau::DEG2RAD;
///
/// // The celestial pole lies the obliquity from the ecliptic's.
/// let [_, y, z] = equatorial_to_ecliptic([0.0, 0.0, 1.0], 23.44 * DEG2RAD);
/// assert!((z - (23.44 * DEG2RAD).cos()).abs() < 1e-15 && y > 0.0);
/// ```
#[must_use]
pub fn equatorial_to_ecliptic(v: Vector3, obliquity_rad: f64) -> Vector3 {
    let mut r = ir();
    rx(obliquity_rad, &mut r);
    rxp(&r, &v)
}

/// Rotates an ecliptic vector of date into the mean equator of the same
/// date.
///
/// ```
/// use teistro_astro::precession::{ecliptic_to_equatorial, equatorial_to_ecliptic};
///
/// let v = [0.3, -0.4, 0.866];
/// let back = ecliptic_to_equatorial(equatorial_to_ecliptic(v, 0.409), 0.409);
/// assert!(back.iter().zip(v).all(|(a, b)| (a - b).abs() < 1e-15));
/// ```
#[must_use]
pub fn ecliptic_to_equatorial(v: Vector3, obliquity_rad: f64) -> Vector3 {
    let mut r = ir();
    rx(-obliquity_rad, &mut r);
    rxp(&r, &v)
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    #![allow(
        clippy::panic,
        clippy::indexing_slicing,
        reason = "tests fail by panicking and read fixed matrices"
    )]

    use crate::iau::vector::{c2s, pdp};

    use super::*;

    /// The grid holds Vondrák's series from 1800 to 2400: every element of
    /// the matrix and the obliquity within 1e-14 rad at instants that fall
    /// between nodes everywhere in a step, and on a node exactly.
    #[test]
    fn the_precession_grid_holds_the_series_from_1800_to_2400() {
        let first = 2_378_496.5; // 1800 January 1
        let last = 2_597_641.5; // 2400 January 1
        // A prime step in days, so the instants walk every phase of a node.
        let mut jd = first;
        let mut worst: f64 = 0.0;
        while jd < last {
            let tt = JulianDay::<Tt>::literal(jd);
            let epoch = 2000.0 + (jd - DJ00) / DJY;
            let (grid, obliquity) = vondrak(tt);
            let series = ltp::ltp(epoch);
            for (row, cells) in grid.iter().enumerate() {
                for (column, cell) in cells.iter().enumerate() {
                    worst = worst.max((cell - series[row][column]).abs());
                }
            }
            worst = worst.max((obliquity - ltp::ltpeps(epoch).1).abs());
            jd += 7.381;
        }
        assert!(worst < 1e-14, "the grid is {worst:e} rad from the series");
        let node = JulianDay::<Tt>::literal(DJ00 + 16.0 * 1_000.0);
        let epoch = 2000.0 + 16.0 * 1_000.0 / DJY;
        assert_eq!(vondrak(node).0, ltp::ltp(epoch));
    }

    #[test]
    fn every_precession_the_settings_name_is_a_model_and_back() {
        for knob in Precession::ALL {
            let model = PrecessionModel::of_setting(*knob).unwrap_or_else(|e| panic!("{e}"));
            assert_eq!(PrecessionModel::from_knob(*knob), Some(model));
            assert_eq!(model.knob(), *knob);
            assert_eq!(model.key(), knob.key());
        }
    }

    const ALL: [PrecessionModel; 4] = [
        PrecessionModel::Vondrak2011,
        PrecessionModel::Iau2006,
        PrecessionModel::Iau1976,
        PrecessionModel::Newcomb,
    ];

    #[test]
    fn a_matrix_and_its_obliquity_read_together_are_the_two_read_apart() {
        for model in [
            PrecessionModel::Vondrak2011,
            PrecessionModel::Iau2006,
            PrecessionModel::Iau1976,
            PrecessionModel::Newcomb,
        ] {
            // On a node of the grid, between two, and either side of J2000.0.
            for jd in [2_451_545.0, 2_460_310.25, 2_415_020.7] {
                let at = JulianDay::<Tt>::literal(jd);
                let (together, obliquity) = matrix_and_obliquity_deg(model, at);
                let bits = |m: Matrix3| m.map(|row| row.map(f64::to_bits));
                assert_eq!(bits(together), bits(matrix(model, at)), "{model:?} {jd}");
                assert_eq!(
                    obliquity.to_bits(),
                    mean_obliquity_deg(model, at).to_bits(),
                    "{model:?} {jd}"
                );
            }
        }
    }

    #[test]
    fn every_model_is_the_identity_at_j2000_and_orthogonal_elsewhere() {
        let j2000 = JulianDay::<Tt>::literal(DJ00);
        for model in ALL {
            let m = matrix(model, j2000);
            for (i, row) in m.iter().enumerate() {
                for (j, cell) in row.iter().enumerate() {
                    let expected = if i == j { 1.0 } else { 0.0 };
                    assert!((cell - expected).abs() < 1e-7, "{model:?} {i}{j} {cell}");
                }
            }
            let tt = JulianDay::<Tt>::literal(DJ00 + 3.0 * DJC);
            let m = matrix(model, tt);
            for i in 0..3 {
                for j in 0..3 {
                    let dot = pdp(&m[i], &m[j]);
                    let expected = if i == j { 1.0 } else { 0.0 };
                    assert!((dot - expected).abs() < 1e-12, "{model:?} rows {i} {j}");
                }
            }
            // Round trip through J2000.
            let v = [0.3, -0.5, 0.8];
            let back = to_j2000(model, tt, to_date(model, tt, v));
            for k in 0..3 {
                assert!((back[k] - v[k]).abs() < 1e-14, "{model:?} round trip");
            }
        }
    }

    #[test]
    fn the_models_agree_on_the_general_precession_over_a_century() {
        // The J2000.0 equinox seen a century later: the equinox moves west,
        // so the old one lies 1.396° east along the ecliptic of date, the
        // textbook 50.3″ a year of general precession.
        let tt = JulianDay::<Tt>::literal(DJ00 + DJC);
        for model in ALL {
            let x = to_date(model, tt, [1.0, 0.0, 0.0]);
            let ecl = equatorial_to_ecliptic(x, mean_obliquity_rad(model, tt));
            let (lon, _) = c2s(&ecl);
            let deg = lon.to_degrees();
            assert!((deg - 1.396).abs() < 0.002, "{model:?}: {deg}");
        }
        // Vondrák and IAU 2006 agree to a few milliarcseconds over that
        // century (measured 4.3 mas), the two solutions' own difference.
        let a = to_date(PrecessionModel::Vondrak2011, tt, [0.0, 1.0, 0.0]);
        let b = to_date(PrecessionModel::Iau2006, tt, [0.0, 1.0, 0.0]);
        let apart = ((pdp(&a, &b)).clamp(-1.0, 1.0)).acos() / DAS2R;
        assert!(apart < 0.01, "{apart}\"");
    }

    #[test]
    fn the_obliquities_are_consistent_and_between_is_a_composition() {
        let tt = JulianDay::<Tt>::literal(DJ00 - 20.0 * DJC);
        let vondrak = mean_obliquity_deg(PrecessionModel::Vondrak2011, tt);
        let iau = mean_obliquity_deg(PrecessionModel::Iau2006, tt);
        assert!((vondrak - iau).abs() < 0.002, "{vondrak} {iau}");
        assert!(
            (mean_obliquity_deg(PrecessionModel::Newcomb, JulianDay::literal(DJ00)) - 23.4393)
                .abs()
                < 0.0005
        );
        let from = JulianDay::<Tt>::literal(DJ00 - DJC);
        let to = JulianDay::<Tt>::literal(DJ00 + DJC);
        let v = [0.6, 0.0, 0.8];
        let direct = between(PrecessionModel::Vondrak2011, from, to, v);
        let stepwise = to_date(
            PrecessionModel::Vondrak2011,
            to,
            to_j2000(PrecessionModel::Vondrak2011, from, v),
        );
        for (a, b) in direct.iter().zip(stepwise.iter()) {
            assert!((a - b).abs() < 1e-15, "{a} {b}");
        }
        assert_eq!(PrecessionModel::default().key(), "VONDRAK_2011");
    }
}
