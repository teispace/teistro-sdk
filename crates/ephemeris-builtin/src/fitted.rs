//! The Moon and the Earth from fitted series: each theory evaluated at
//! nine instants of a two-day segment, and every instant inside the
//! segment answered from the Chebyshev series through them
//! ([`teistro_core::chebyshev::Segments`]).
//!
//! # Why
//!
//! An almanac asks for the Sun and the Moon hundreds of times a day:
//! every sunrise, tithi end, nakshatra end and sankranti is a root
//! search. Each answer from a theory is hundreds to a thousand terms with
//! a sine each, and almost all of the built-in's time went there (P2-6
//! of the consumer brief: 80% in the sine, the cosine and their argument
//! reduction, in ELP2000-82B). Over two days either body is a smooth arc
//! that nine values pin: a segment costs nine evaluations of the theory
//! and then answers any number of instants for about thirty
//! multiplications each.
//!
//! The Earth is fitted because the Sun is the Earth reversed and every
//! planet is its own place less the Earth's. The other planets are
//! fitted only for a request that sweeps (`PositionRequest::sweep`): a
//! chart asks for each once, where a fit would cost nine, and a search
//! asks for each thousands of times inside one segment
//! (`03-design/planet-fits.md`). Each planet's segment is as long as its
//! fit stays at the instant's own resolution ([`PLANET_SEGMENT_DAYS`]).
//!
//! # How close
//!
//! Measured against the theories over the provider's six centuries
//! (`tests/fitted.rs`): the Moon within 1.1e-5 arcseconds and 3.6e-7
//! degrees a day, the Sun within 7e-7 arcseconds and 3e-9 degrees a day.
//! Neither is the fit's own figure: a Julian day near 2.4 million is an
//! `f64` with a resolution of 40 microseconds, in which the Moon moves
//! 2e-5 arcseconds, so the theory itself cannot be asked more finely than
//! that. The tiers' own truncation on the Moon is 18, 0.71 and 0
//! arcseconds, and the theories differ from a modern ephemeris by 20 to
//! 30. The fit's rate is the closer of the two to the theory's own
//! derivative: the series' analytic rate is 1e-8 to 3e-8 from it, the
//! fit's 6e-9.
//!
//! # The rate is the fit's derivative
//!
//! The port asks for a speed beside every position, and this crate
//! differentiates rather than differences. A Chebyshev series has an
//! exact derivative, so the rate is the derivative of the position the
//! same call returns: the two can never disagree, and the nodes need only
//! the theory's positions, which for the Moon is half its work.
//!
//! # Determinism
//!
//! The segments are a fixed grid, two days from J2000, so an instant's
//! answer depends on the instant alone: never on what was asked before
//! it, nor on which segments a thread happens to hold. The segments are a
//! thread's own, so threads share nothing and take no lock, and a segment
//! evicted and fitted again is the same bits.

use std::cell::RefCell;

use teistro_core::chebyshev::Segments;

use crate::elp;
use crate::series::J2000;
use crate::tables;

/// A segment's length, days: a power of two, so an instant's place in
/// its segment is exact.
///
/// ```
/// use teistro_ephemeris_builtin::fitted::SEGMENT_DAYS;
///
/// assert_eq!(SEGMENT_DAYS.log2().fract(), 0.0, "a power of two");
/// ```
pub const SEGMENT_DAYS: f64 = 2.0;

/// The series' degree; a segment is fitted through one more value than
/// this.
///
/// ```
/// use teistro_ephemeris_builtin::fitted::{DEGREE, SEGMENT_DAYS};
///
/// // Nine values to a two-day segment.
/// assert_eq!((DEGREE + 1, SEGMENT_DAYS), (9, 2.0));
/// ```
pub const DEGREE: usize = 8;

/// The values a segment is fitted through.
const NODES: usize = DEGREE + 1;

/// A thread's fitted segments of one body.
type Store = RefCell<Segments<NODES, 3>>;

/// Each planet's segment length, days: the longest power of two at which
/// its fit stays within the instant's resolution of its sum, seen from
/// the Earth at its closest, at every tier (`tests/planet_fits.rs`). The
/// full tier's short-period terms set Mars, Jupiter and Saturn at 16
/// days where the standard tier would allow 32 and 64; Neptune's own
/// set it at 8.
///
/// ```
/// use teistro_ephemeris_builtin::fitted::PLANET_SEGMENT_DAYS;
///
/// assert!(PLANET_SEGMENT_DAYS.iter().all(|(_, days)| days.log2().fract() == 0.0), "powers of two");
/// assert_eq!(PLANET_SEGMENT_DAYS[0], ("Mercury", 4.0));
/// ```
pub const PLANET_SEGMENT_DAYS: [(&str, f64); 7] = [
    ("Mercury", 4.0),
    ("Venus", 16.0),
    ("Mars", 16.0),
    ("Jupiter", 16.0),
    ("Saturn", 16.0),
    ("Uranus", 16.0),
    ("Neptune", 8.0),
];

/// A planet's store, at its segment length.
const fn planet_store(days: f64) -> Store {
    RefCell::new(Segments::new(J2000, days))
}

thread_local! {
    /// The Moon's segments this thread has fitted, from J2000.
    static MOON: Store = const { RefCell::new(Segments::new(J2000, SEGMENT_DAYS)) };
    /// The Earth's segments this thread has fitted, from J2000.
    static EARTH: Store = const { RefCell::new(Segments::new(J2000, SEGMENT_DAYS)) };
    /// Each planet's segments this thread has fitted, in the order of
    /// [`PLANET_SEGMENT_DAYS`].
    static PLANETS: [Store; 7] = const {
        let [(_, a), (_, b), (_, c), (_, d), (_, e), (_, f), (_, g)] = PLANET_SEGMENT_DAYS;
        [
            planet_store(a),
            planet_store(b),
            planet_store(c),
            planet_store(d),
            planet_store(e),
            planet_store(f),
            planet_store(g),
        ]
    };
}

/// A body's position and rate at `jd` from a thread's store, fitted from
/// `theory`; `None` for an instant that is not finite, which falls in no
/// segment.
fn from(
    store: &'static std::thread::LocalKey<Store>,
    jd: f64,
    theory: impl FnMut(f64) -> [f64; 3],
) -> Option<([f64; 3], [f64; 3])> {
    store.with(|segments| segments.borrow_mut().at(jd, theory))
}

/// The Moon's geocentric position and rate at a Julian day in dynamical
/// time: kilometres and kilometres a day, in the frame
/// [`elp::position_and_rate_from`] answers in.
///
/// An instant that is not finite is answered by the series itself.
///
/// ```
/// use teistro_ephemeris_builtin::{elp, fitted, tables};
///
/// // The fit against the series it was fitted from, a quarter-day off a node.
/// let jd = 2_460_000.3;
/// let (fit, fit_rate) = fitted::moon(jd);
/// let (series, series_rate) = elp::position_and_rate_from(&tables::MOON_MAIN, &tables::MOON_PERTURBATIONS, jd);
/// for axis in 0..3 {
///     assert!((fit[axis] - series[axis]).abs() < 1e-4, "under ten centimetres");
///     assert!((fit_rate[axis] - series_rate[axis]).abs() < 1e-2, "of some 90 000 km a day");
/// }
/// // An instant that is not finite is the series' own answer.
/// assert!(fitted::moon(f64::NAN).0[0].is_nan());
/// ```
#[must_use]
pub fn moon(jd: f64) -> ([f64; 3], [f64; 3]) {
    from(&MOON, jd, |at| {
        elp::position_from(&tables::MOON_MAIN, &tables::MOON_PERTURBATIONS, at)
    })
    .unwrap_or_else(|| {
        elp::position_and_rate_from(&tables::MOON_MAIN, &tables::MOON_PERTURBATIONS, jd)
    })
}

/// The Earth's heliocentric position and rate at a Julian day in
/// dynamical time, astronomical units and astronomical units a day,
/// fitted from `theory`: the provider's own VSOP87A sum of the Earth's
/// position.
///
/// `None` for an instant that is not finite, which the caller answers
/// from the theory itself.
///
/// ```
/// use teistro_ephemeris_builtin::fitted;
/// use teistro_ephemeris_builtin::series::{millennia, sum};
/// use teistro_ephemeris_builtin::tables::PLANETS;
///
/// // The Earth's VSOP87A position, as the provider sums it.
/// let theory = |jd: f64| PLANETS[2].1.map(|terms| sum(terms, millennia(jd)));
/// let jd = 2_460_000.3;
/// let (fit, _) = fitted::earth(jd, theory).ok_or("a finite instant")?;
/// for (fit, series) in fit.iter().zip(theory(jd)) {
///     assert!((fit - series).abs() < 1e-11, "under two metres");
/// }
/// assert!(fitted::earth(f64::NAN, theory).is_none());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[must_use]
pub fn earth(jd: f64, theory: impl FnMut(f64) -> [f64; 3]) -> Option<([f64; 3], [f64; 3])> {
    from(&EARTH, jd, theory)
}

/// A planet's heliocentric position and rate at a Julian day in
/// dynamical time, astronomical units and astronomical units a day,
/// fitted from `theory` on the planet's own segments
/// ([`PLANET_SEGMENT_DAYS`]).
///
/// `None` for a name that is not one of the seven, or an instant that is
/// not finite; the caller answers either from the theory itself.
///
/// ```
/// use teistro_ephemeris_builtin::fitted;
/// use teistro_ephemeris_builtin::series::{millennia, sum};
/// use teistro_ephemeris_builtin::tables::PLANETS;
///
/// // Mars's VSOP87A position, as the provider sums it.
/// let theory = |jd: f64| PLANETS[3].1.map(|terms| sum(terms, millennia(jd)));
/// let jd = 2_460_000.3;
/// let (fit, _) = fitted::planet("Mars", jd, theory).ok_or("a finite instant")?;
/// for (fit, series) in fit.iter().zip(theory(jd)) {
///     assert!((fit - series).abs() < 1e-11, "under two metres");
/// }
/// assert!(fitted::planet("Earth", jd, theory).is_none(), "the Earth has its own store");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[must_use]
pub fn planet(
    name: &str,
    jd: f64,
    theory: impl FnMut(f64) -> [f64; 3],
) -> Option<([f64; 3], [f64; 3])> {
    let index = PLANET_SEGMENT_DAYS
        .iter()
        .position(|(planet, _)| *planet == name)?;
    PLANETS.with(|stores| stores.get(index)?.borrow_mut().at(jd, theory))
}

/// Whether a sweep whose instants are `spacing` days apart on average
/// asks a planet often enough to repay fitting it: a fit sums the theory
/// at its [`DEGREE`] + 1 nodes, so it pays once that many instants fall in
/// one segment. A walk across years in steps of days asks Saturn once a
/// segment and sums it; a bisection, asking at one instant again and
/// again nearby (`spacing` 0), fits. `false` for a planet with no store
/// and for a spacing that is not a number.
///
/// ```
/// use teistro_ephemeris_builtin::fitted::repays;
///
/// // Saturn's segment is 16 days: nine instants in it repay the nine sums.
/// assert!(repays("Saturn", 0.0) && repays("Saturn", 16.0 / 9.0));
/// assert!(!repays("Saturn", 2.0), "eight instants a segment cost more than they save");
/// assert!(!repays("Mercury", 1.0), "Mercury's 4-day segment wants a quarter day or closer");
/// assert!(!repays("Earth", 0.0) && !repays("Saturn", f64::NAN));
/// ```
#[must_use]
pub fn repays(name: &str, spacing: f64) -> bool {
    #[expect(clippy::cast_precision_loss, reason = "nine nodes")]
    let nodes = NODES as f64;
    PLANET_SEGMENT_DAYS
        .iter()
        .find(|(planet, _)| *planet == name)
        .is_some_and(|(_, days)| spacing * nodes <= *days)
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    #![allow(
        clippy::float_cmp,
        reason = "the cache is checked to give the same bits, so it is compared exactly"
    )]

    use super::moon;

    /// An instant's answer is the same bits on a fresh thread as on one
    /// that has fitted other segments first.
    #[test]
    fn an_answer_does_not_depend_on_the_thread() {
        let jd = 2_461_000.123_456;
        let fresh = std::thread::spawn(move || moon(jd))
            .join()
            .unwrap_or_default();
        let _ = moon(jd - 1.7);
        let _ = moon(jd + 300.0);
        assert_eq!(moon(jd), fresh);
    }
}
