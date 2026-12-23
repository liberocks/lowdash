/// Returns ordinary least-squares `(slope, intercept)` for paired data.
///
/// Inputs must have equal lengths, at least two finite pairs, and nonconstant
/// `x` values. The fit uses stable one-pass centered sums. Invalid input or a
/// nonfinite fit returns `None`.
///
/// **Time Complexity:** O(n) time and O(1) additional space.
///
/// # Examples
/// ```rust
/// use lowdash::linear_regression;
///
/// let (slope, intercept) = linear_regression(&[1.0, 2.0, 3.0], &[3.0, 5.0, 7.0]).unwrap();
/// assert!((slope - 2.0).abs() < 1e-12);
/// assert!((intercept - 1.0).abs() < 1e-12);
/// ```
#[cfg(not(verus_only))]
pub fn linear_regression(x: &[f64], y: &[f64]) -> Option<(f64, f64)> {
    if x.len() < 2 || x.len() != y.len() {
        return None;
    }
    let mut count = 0.0;
    let mut mean_x = 0.0;
    let mut mean_y = 0.0;
    let mut sum_xx = 0.0;
    let mut sum_xy = 0.0;

    for (&value_x, &value_y) in x.iter().zip(y) {
        if value_x - value_x != 0.0 || value_y - value_y != 0.0 {
            return None;
        }
        count += 1.0;
        let difference_x = value_x - mean_x;
        let difference_y = value_y - mean_y;
        mean_x += difference_x / count;
        mean_y += difference_y / count;
        sum_xx += difference_x * (value_x - mean_x);
        sum_xy += difference_x * (value_y - mean_y);
    }

    if sum_xx - sum_xx != 0.0 || sum_xy - sum_xy != 0.0 || sum_xx <= 0.0 {
        return None;
    }

    let slope = sum_xy / sum_xx;
    let intercept = mean_y - slope * mean_x;
    if slope - slope != 0.0 || intercept - intercept != 0.0 {
        None
    } else {
        Some((slope, intercept))
    }
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    pub fn linear_regression(x: &[f64], y: &[f64]) -> (result: Option<(f64, f64)>)
        ensures
            result.is_some() ==> x.len() >= 2 && x.len() == y.len(),
    {
        if x.len() < 2 || x.len() != y.len() {
            return None;
        }

        let mut count = 0.0_f64;
        let mut mean_x = 0.0_f64;
        let mut mean_y = 0.0_f64;
        let mut sum_xx = 0.0_f64;
        let mut sum_xy = 0.0_f64;
        let mut index = 0usize;

        while index < x.len()
            invariant
                index <= x.len(),
                x.len() == y.len(),
            decreases x.len() - index,
        {
            let value_x = x[index];
            let value_y = y[index];
            if value_x - value_x != 0.0 || value_y - value_y != 0.0 {
                return None;
            }
            count += 1.0;
            let difference_x = value_x - mean_x;
            let difference_y = value_y - mean_y;
            mean_x += difference_x / count;
            mean_y += difference_y / count;
            sum_xx += difference_x * (value_x - mean_x);
            sum_xy += difference_x * (value_y - mean_y);
            index += 1;
        }

        if sum_xx - sum_xx != 0.0 || sum_xy - sum_xy != 0.0 || sum_xx <= 0.0 {
            return None;
        }

        let slope = sum_xy / sum_xx;
        let intercept = mean_y - slope * mean_x;
        if slope - slope != 0.0 || intercept - intercept != 0.0 {
            None
        } else {
            Some((slope, intercept))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculates_a_known_positive_regression() {
        let (slope, intercept) = linear_regression(&[1.0, 2.0, 3.0], &[3.0, 5.0, 7.0]).unwrap();

        assert!((slope - 2.0).abs() < 1e-12);
        assert!((intercept - 1.0).abs() < 1e-12);
    }

    #[test]
    fn calculates_negative_and_duplicate_x_values() {
        let (slope, intercept) =
            linear_regression(&[-1.0, 0.0, 0.0, 1.0], &[3.0, 1.0, 1.0, -1.0]).unwrap();

        assert!((slope + 2.0).abs() < 1e-12);
        assert!((intercept - 1.0).abs() < 1e-12);
    }

    #[test]
    fn rejects_empty_singleton_and_mismatched_inputs() {
        assert_eq!(linear_regression(&[], &[]), None);
        assert_eq!(linear_regression(&[1.0], &[2.0]), None);
        assert_eq!(linear_regression(&[1.0, 2.0], &[3.0]), None);
    }

    #[test]
    fn rejects_constant_x_and_nonfinite_values() {
        assert_eq!(linear_regression(&[1.0, 1.0, 1.0], &[2.0, 3.0, 4.0]), None);
        assert_eq!(linear_regression(&[1.0, f64::NAN], &[2.0, 3.0]), None);
        assert_eq!(linear_regression(&[1.0, 2.0], &[2.0, f64::INFINITY]), None);
    }

    #[test]
    fn is_stable_for_large_offsets() {
        let x = [1_000_000_001.0, 1_000_000_002.0, 1_000_000_003.0];
        let y = [2_000_000_003.0, 2_000_000_005.0, 2_000_000_007.0];
        let (slope, intercept) = linear_regression(&x, &y).unwrap();

        assert!((slope - 2.0).abs() < 1e-12);
        assert!((intercept - 1.0).abs() < 1e-6);
    }
}
