//! A Julian day's decimal, written by whole numbers.
//!
//! A day's answer is mostly instants, and `Display`, which has to serve
//! every double, was much of the time spent writing one. From 2²¹ to 2²²
//! every double is a whole number of 2⁻³¹, so the shortest decimal that
//! reads back is found by two multiplications.
//!
//! **The digits are `Display`'s own**, for every stored hash is over them.
//! Two shortest writers may disagree where two decimals stand equally near
//! a double, so that case is left to `Display` rather than decided here,
//! and the tests hold the two to each other.

/// The bits of the fraction, a double's 52 less the 21 its whole part takes.
const FRACTION_BITS: u32 = 31;
/// The biased exponent of 2²¹.
const EXPONENT: u64 = 1023 + 21;
/// The digits before the point, for 2 097 152 to 4 194 303.
const WHOLE_DIGITS: usize = 7;
/// Room for the whole part, the point and ten decimals.
const LENGTH: usize = WHOLE_DIGITS + 1 + 10;
/// One, in units of the ninth decimal.
const NINTH_ONE: u64 = 1_000_000_000;

/// Writes `value` as `Display` does when it is from 2²¹ up to 2²², the
/// Julian days of the years 1029 to 6771. `false`, with nothing written,
/// for any other, and for one that two shortest decimals stand equally near.
pub(super) fn push(value: f64, out: &mut String) -> bool {
    let bits = value.to_bits();
    if bits >> 52 != EXPONENT {
        return false;
    }
    let mantissa = (bits & ((1 << 52) - 1)) | (1 << 52);
    let whole = mantissa >> FRACTION_BITS;
    let part = mantissa & ((1 << FRACTION_BITS) - 1);
    let Some((carry, decimals, places)) = shortest(part) else {
        return false;
    };
    let mut text = [b'0'; LENGTH];
    let (front, back) = text.split_at_mut(WHOLE_DIGITS);
    write_digits(whole + carry, front);
    let mut kept = WHOLE_DIGITS;
    if let Some((point, fraction)) = back.split_first_mut() {
        *point = b'.';
        let fraction = fraction.get_mut(..places).unwrap_or_default();
        write_digits(decimals, fraction);
        if let Some(last) = fraction.iter().rposition(|digit| *digit != b'0') {
            kept += last + 2;
        }
    }
    out.push_str(
        text.get(..kept)
            .and_then(|written| core::str::from_utf8(written).ok())
            .unwrap_or_default(),
    );
    true
}

/// The shortest decimal within half a step of `part` / 2³¹: what it carries
/// into the whole part, its digits, and how many places they fill.
///
/// Nine places or fewer hold one candidate at most, for they stand 10⁻⁹
/// apart and the reach is 2⁻³¹ across. So the nearest at nine places is it,
/// shorter once its noughts are cut, or ten places are needed.
fn shortest(part: u64) -> Option<(u64, u64, usize)> {
    // In units of the ninth decimal, part · 5⁹ / 2²².
    let ninth = part * 1_953_125 + (1 << 21);
    let off = (ninth & ((1 << 22) - 1)).abs_diff(1 << 21);
    match (off * 1024).cmp(&NINTH_ONE) {
        core::cmp::Ordering::Less => {
            let digits = ninth >> 22;
            Some((digits / NINTH_ONE, digits % NINTH_ONE, 9))
        }
        // On the edge of what reads back, which the double's parity decides.
        core::cmp::Ordering::Equal => None,
        core::cmp::Ordering::Greater => {
            // In units of the tenth, part · 5¹⁰ / 2²¹.
            let tenth = part * 9_765_625;
            // Half way between two candidates.
            if tenth & ((1 << 21) - 1) == 1 << 20 {
                return None;
            }
            Some((0, (tenth + (1 << 20)) >> 21, 10))
        }
    }
}

/// Writes a number's digits over the whole of `slots`, noughts before it.
fn write_digits(mut number: u64, slots: &mut [u8]) {
    for slot in slots.iter_mut().rev() {
        *slot = b'0' + u8::try_from(number % 10).unwrap_or_default();
        number /= 10;
    }
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use super::push;

    /// Every value is `Display`'s to the byte, or left to it.
    fn held(value: f64, left: &mut u32) {
        let mut text = String::from("[");
        if push(value, &mut text) {
            assert_eq!(text, format!("[{value}"), "{:#x}", value.to_bits());
        } else {
            assert_eq!(text, "[");
            *left += 1;
        }
    }

    #[test]
    fn a_julian_day_is_written_as_display_writes_it() {
        let (first, after) = (2_097_152.0_f64, 4_194_304.0_f64);
        let span = after.to_bits() - first.to_bits();
        let mut state = 0x9e37_79b9_7f4a_7c15_u64;
        let mut left = 0;
        for _ in 0..400_000 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            held(f64::from_bits(first.to_bits() + state % span), &mut left);
        }
        // Of any double here, about one in a thousand stands on a tie.
        assert!(left < 2_000, "{left}");
        let whole = |state: u64| {
            2_097_152.0 + f64::from(u32::try_from(state % 2_097_151).unwrap_or_default())
        };
        for step in 0..4_096_u32 {
            // Dyadic fractions, where the ties are; and the doubles beside
            // a whole number, where a fraction carries into it.
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            let day = whole(state >> 20);
            held(day + f64::from(step) / 4_096.0, &mut left);
            held(day + f64::from(step) / 10_000.0, &mut left);
            held(
                f64::from_bits((day + 1.0).to_bits() - u64::from(step % 9)),
                &mut left,
            );
            held(
                f64::from_bits(day.to_bits() + u64::from(step % 9)),
                &mut left,
            );
        }
        assert!(left > 0, "no tie was met");
    }

    #[test]
    fn any_other_double_is_left_alone() {
        let below = f64::from_bits(2_097_152.0_f64.to_bits() - 1);
        for value in [
            0.0,
            -2_460_310.5,
            below,
            4_194_304.0,
            1e300,
            f64::NAN,
            f64::INFINITY,
        ] {
            let mut text = String::new();
            assert!(!push(value, &mut text), "{value}");
            assert_eq!(text, "");
        }
    }
}
