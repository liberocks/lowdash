/// Returns whether two floating-point values are within the supplied
/// relative or absolute tolerance.
///
/// Tolerances must be finite and nonnegative. NaN values return `false`, while
/// matching positive or negative infinities return `true`. With both
/// tolerances set to zero, only exactly equal finite values (including signed
/// zero) and matching infinities are close.
///
/// # Complexity
///
/// Runs in `O(1)` time and uses `O(1)` space.
///
/// # Examples
///
/// ```rust
/// use lowdash::is_close;
///
/// assert!(is_close(100.0, 101.0, 0.01, 0.0));
/// assert!(is_close(0.0, 1.0e-9, 0.0, 1.0e-8));
/// assert!(!is_close(0.0, 1.0, 0.0, 1.0e-8));
/// ```
#[cfg(not(verus_only))]
pub fn is_close(a: f64, b: f64, relative_tolerance: f64, absolute_tolerance: f64) -> bool {
    if !relative_tolerance.is_finite()
        || !absolute_tolerance.is_finite()
        || relative_tolerance < 0.0
        || absolute_tolerance < 0.0
    {
        return false;
    }

    if a != a || b != b {
        return false;
    }

    if a == b {
        return true;
    }

    if a == f64::INFINITY || a == f64::NEG_INFINITY
            || b == f64::INFINITY || b == f64::NEG_INFINITY {
        return false;
    }

    let difference = (a - b).abs();
    let scale = a.abs().max(b.abs());
    let tolerance = (relative_tolerance * scale).max(absolute_tolerance);

    difference <= tolerance
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    pub fn is_close(a: f64, b: f64, relative_tolerance: f64, absolute_tolerance: f64) -> bool {
        // x - x is zero exactly for finite f64 values; it is NaN for NaN and infinity.
        if relative_tolerance < 0.0
            || absolute_tolerance < 0.0
            || relative_tolerance - relative_tolerance != 0.0
            || absolute_tolerance - absolute_tolerance != 0.0
        {
            return false;
        }

        // Preserve equality for matching infinities and signed zero.
        if a == b {
            return true;
        }
        if a - a != 0.0 || b - b != 0.0 {
            return false;
        }

        let raw_difference = a - b;
        let difference = if raw_difference < 0.0 { 0.0 - raw_difference } else { raw_difference };
        let abs_a = if a < 0.0 { 0.0 - a } else { a };
        let abs_b = if b < 0.0 { 0.0 - b } else { b };
        let scale = if abs_a > abs_b { abs_a } else { abs_b };
        let relative_bound = relative_tolerance * scale;
        let tolerance = if relative_bound > absolute_tolerance {
            relative_bound
        } else {
            absolute_tolerance
        };
        difference <= tolerance
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_close_exact_and_zero_tolerance_behavior() {
        assert!(is_close(1.0, 1.0, 0.0, 0.0));
        assert!(is_close(0.0, -0.0, 0.0, 0.0));
        assert!(!is_close(1.0, 1.0 + f64::EPSILON * 2.0, 0.0, 0.0));
    }

    #[test]
    fn test_is_close_relative_tolerance() {
        assert!(is_close(100.0, 101.0, 0.01, 0.0));
        assert!(!is_close(100.0, 101.0, 0.009, 0.0));
    }

    #[test]
    fn test_is_close_absolute_tolerance_near_zero() {
        assert!(is_close(0.0, 1.0e-9, 0.0, 1.0e-8));
        assert!(!is_close(0.0, 1.0e-7, 0.0, 1.0e-8));
    }

    #[test]
    fn test_is_close_nan_and_infinity_behavior() {
        assert!(!is_close(f64::NAN, 1.0, 1.0, 1.0));
        assert!(!is_close(1.0, f64::NAN, 1.0, 1.0));
        assert!(is_close(f64::INFINITY, f64::INFINITY, 0.0, 0.0));
        assert!(is_close(f64::NEG_INFINITY, f64::NEG_INFINITY, 0.0, 0.0));
        assert!(!is_close(f64::INFINITY, f64::NEG_INFINITY, 1.0, 1.0));
        assert!(!is_close(f64::INFINITY, 1.0, 1.0, 1.0));
    }

    #[test]
    fn test_is_close_rejects_invalid_tolerances() {
        assert!(!is_close(1.0, 1.0, -0.1, 0.0));
        assert!(!is_close(1.0, 1.0, 0.0, -0.1));
        assert!(!is_close(1.0, 1.0, f64::NAN, 0.0));
        assert!(!is_close(1.0, 1.0, 0.0, f64::INFINITY));
        assert!(!is_close(f64::INFINITY, f64::INFINITY, -0.1, 0.0));
    }
}
