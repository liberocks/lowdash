/// Estimates a grouped-data median from sorted class-midpoint observations.
///
/// `interval` is the fixed, positive class width. The upper middle midpoint
/// is used for even-length input. If `m` is that midpoint, `L = m - interval / 2`,
/// `cf` is the count below `m`, and `f` is the count equal to `m`, the estimate
/// is `L + interval * (n / 2 - cf) / f`. Empty input, nonfinite values, or an
/// interval that is not finite and positive returns `None`.
///
/// **Time Complexity:** O(n log n) time and O(n) space.
///
/// # Examples
/// ```rust
/// use lowdash::median_grouped;
///
/// let values = [10.0, 10.0, 20.0, 20.0, 20.0, 30.0];
/// let result = median_grouped(&values, 10.0).unwrap();
/// assert!((result - 18.333333333333336).abs() < 1e-12);
/// ```
#[cfg(not(verus_only))]
pub fn median_grouped(values: &[f64], interval: f64) -> Option<f64> {
    if values.is_empty() || !interval.is_finite() || interval <= 0.0 {
        return None;
    }
    if values.iter().any(|value| !value.is_finite()) {
        return None;
    }

    let mut sorted = values.to_vec();
    sorted.sort_by(|left, right| left.partial_cmp(right).unwrap());
    let midpoint = sorted[sorted.len() / 2];
    let cumulative = sorted.iter().take_while(|value| **value < midpoint).count() as f64;
    let frequency = sorted.iter().filter(|value| **value == midpoint).count() as f64;
    let lower_boundary = midpoint - interval / 2.0;
    let result = lower_boundary + interval * (sorted.len() as f64 / 2.0 - cumulative) / frequency;

    result.is_finite().then_some(result)
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    pub fn median_grouped(values: &[f64], interval: f64) -> (result: Option<f64>)
        ensures
            values.is_empty() ==> result.is_none(),
    {
        if values.is_empty() {
            return None;
        }
        if interval - interval != 0.0 {
            return None;
        }
        if interval <= 0.0 {
            return None;
        }

        let length = values.len();
        let mut sorted: Vec<f64> = Vec::new();
        let mut validation_index = 0usize;
        while validation_index < length
            invariant
                validation_index <= length,
                length == values.len(),
                sorted.len() == validation_index,
            decreases length - validation_index,
        {
            let value = values[validation_index];
            if value - value != 0.0 {
                return None;
            }
            sorted.push(value);
            validation_index += 1;
        }

        let mut sort_index = 1usize;
        while sort_index < length
            invariant
                1 <= sort_index <= length,
                sorted.len() == length,
                length == values.len(),
            decreases length - sort_index,
        {
            let value = sorted[sort_index];
            let mut insertion_index = sort_index;
            while insertion_index > 0 && sorted[insertion_index - 1] > value
                invariant
                    insertion_index <= sort_index,
                    sort_index < length,
                    sorted.len() == length,
                    length == values.len(),
                decreases insertion_index,
            {
                sorted[insertion_index] = sorted[insertion_index - 1];
                insertion_index -= 1;
            }
            sorted[insertion_index] = value;
            sort_index += 1;
        }

        let midpoint_index = length / 2;
        let midpoint = sorted[midpoint_index];
        let mut cumulative = 0usize;
        let mut count_index = 0usize;
        while count_index < length
            invariant
                count_index <= length,
                length == sorted.len(),
                length == values.len(),
                cumulative <= count_index,
            decreases length - count_index,
        {
            if sorted[count_index] < midpoint {
                cumulative += 1;
            }
            count_index += 1;
        }

        let mut frequency = 0usize;
        let mut frequency_index = 0usize;
        while frequency_index < length
            invariant
                frequency_index <= length,
                length == sorted.len(),
                length == values.len(),
                frequency <= frequency_index,
            decreases length - frequency_index,
        {
            if sorted[frequency_index] == midpoint {
                frequency += 1;
            }
            frequency_index += 1;
        }

        let lower_boundary = midpoint - interval / 2.0;
        let estimate = lower_boundary
            + interval * (length as f64 / 2.0 - cumulative as f64) / frequency as f64;
        if estimate - estimate == 0.0 {
            Some(estimate)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn estimates_a_known_grouped_median() {
        let values = [10.0, 10.0, 20.0, 20.0, 20.0, 30.0];

        assert!((median_grouped(&values, 10.0).unwrap() - 18.333333333333336).abs() < 1e-12);
    }

    #[test]
    fn handles_empty_singleton_and_duplicates() {
        assert_eq!(median_grouped(&[], 1.0), None);
        assert_eq!(median_grouped(&[5.0], 2.0), Some(5.0));
        assert_eq!(median_grouped(&[2.0, 2.0, 2.0], 4.0), Some(2.0));
    }

    #[test]
    fn handles_unsorted_and_negative_midpoints() {
        let values = [0.0, -10.0, 10.0, 0.0, -10.0, 0.0];
        let result = median_grouped(&values, 10.0).unwrap();

        assert!((result - (-5.0 / 3.0)).abs() < 1e-12);
    }

    #[test]
    fn rejects_invalid_intervals() {
        let values = [1.0, 2.0, 3.0];

        assert_eq!(median_grouped(&values, 0.0), None);
        assert_eq!(median_grouped(&values, -1.0), None);
        assert_eq!(median_grouped(&values, f64::NAN), None);
        assert_eq!(median_grouped(&values, f64::INFINITY), None);
    }

    #[test]
    fn rejects_nonfinite_values() {
        assert_eq!(median_grouped(&[1.0, f64::NAN], 1.0), None);
        assert_eq!(median_grouped(&[f64::INFINITY], 1.0), None);
    }
}
