/// Returns the population standard deviation of `values`.
///
/// This is the square root of the existing population [`crate::variance`].
/// Empty input, nonfinite input, and nonfinite results return `None`; a
/// singleton therefore returns `Some(0.0)`.
///
/// **Time Complexity:** O(n) time and O(1) additional space.
///
/// # Examples
/// ```rust
/// use lowdash::population_standard_deviation;
///
/// let result = population_standard_deviation(&[1.0, 2.0, 3.0]);
/// assert!((result.unwrap() - (2.0_f64 / 3.0).sqrt()).abs() < 1e-12);
/// ```
#[cfg(not(verus_only))]
pub fn population_standard_deviation(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }

    let mut count = 0.0;
    let mut mean = 0.0;
    let mut sum_squared_differences = 0.0;
    for &value in values {
        if !value.is_finite() {
            return None;
        }
        count += 1.0;
        let difference_from_mean = value - mean;
        mean += difference_from_mean / count;
        let updated_difference = value - mean;
        sum_squared_differences += difference_from_mean * updated_difference;
    }

    let variance = sum_squared_differences / count;
    if !variance.is_finite() || variance < 0.0 {
        return None;
    }
    let result = crate::common::sqrt_nonnegative(variance);
    result.is_finite().then_some(result)
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    pub fn population_standard_deviation(values: &[f64]) -> (result: Option<f64>)
        ensures result.is_some() ==> values.len() > 0,
    {
        if values.len() == 0 {
            return None;
        }

        let length = values.len();
        let mut count = 0.0;
        let mut mean = 0.0;
        let mut sum_squared_differences = 0.0;
        let mut index = 0usize;
        while index < length
            invariant
                index <= length,
                length == values.len(),
            decreases length - index
        {
            let value = values[index];
            if value - value != 0.0 {
                return None;
            }
            count += 1.0;
            let difference_from_mean = value - mean;
            mean += difference_from_mean / count;
            let updated_difference = value - mean;
            sum_squared_differences += difference_from_mean * updated_difference;
            index += 1;
        }

        let variance = sum_squared_differences / count;
        if variance - variance != 0.0 || variance < 0.0 {
            return None;
        }
        let result = crate::common::sqrt_nonnegative(variance);
        if result - result != 0.0 {
            return None;
        }
        Some(result)
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculates_known_population_standard_deviation() {
        let result = population_standard_deviation(&[1.0, 2.0, 3.0]);

        assert!((result.unwrap() - (2.0_f64 / 3.0).sqrt()).abs() < 1e-12);
    }

    #[test]
    fn handles_empty_singleton_and_duplicates() {
        assert_eq!(population_standard_deviation(&[]), None);
        assert_eq!(population_standard_deviation(&[42.0]), Some(0.0));
        assert_eq!(population_standard_deviation(&[3.0, 3.0, 3.0]), Some(0.0));
    }

    #[test]
    #[allow(clippy::approx_constant)]
    fn handles_negative_values() {
        let result = population_standard_deviation(&[-2.0, -1.0, 0.0, 1.0, 2.0]).unwrap();

        assert!((result - 1.4142135623730951).abs() < 1e-12);
    }

    #[test]
    fn rejects_nonfinite_values() {
        assert_eq!(population_standard_deviation(&[1.0, f64::NAN]), None);
        assert_eq!(population_standard_deviation(&[1.0, f64::INFINITY]), None);
    }
}
