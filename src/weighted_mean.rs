/// Returns the weighted arithmetic mean of `values`.
///
/// Inputs must be non-empty and have equal lengths. Every value and weight
/// must be finite, weights must be nonnegative, and the total weight must be
/// positive. Invalid input returns `None`.
///
/// **Time Complexity:** O(n) time and O(1) additional space.
///
/// # Examples
/// ```rust
/// use lowdash::weighted_mean;
///
/// assert_eq!(weighted_mean(&[1.0, 3.0], &[1.0, 3.0]), Some(2.5));
/// assert_eq!(weighted_mean(&[1.0], &[0.0]), None);
/// ```
#[cfg(not(verus_only))]
pub fn weighted_mean(values: &[f64], weights: &[f64]) -> Option<f64> {
    if values.is_empty() || values.len() != weights.len() {
        return None;
    }

    let mut weighted_sum = 0.0;
    let mut weighted_compensation = 0.0;
    let mut total_weight = 0.0;
    let mut weight_compensation = 0.0;

    for (&value, &weight) in values.iter().zip(weights) {
        if !value.is_finite() || !weight.is_finite() || weight < 0.0 {
            return None;
        }

        let product = value * weight;
        if !product.is_finite() {
            return None;
        }

        let next_weighted_sum = weighted_sum + product;
        if weighted_sum.abs() >= product.abs() {
            weighted_compensation += (weighted_sum - next_weighted_sum) + product;
        } else {
            weighted_compensation += (product - next_weighted_sum) + weighted_sum;
        }
        weighted_sum = next_weighted_sum;

        let next_weight = total_weight + weight;
        if total_weight.abs() >= weight.abs() {
            weight_compensation += (total_weight - next_weight) + weight;
        } else {
            weight_compensation += (weight - next_weight) + total_weight;
        }
        total_weight = next_weight;
    }

    let total_weight = total_weight + weight_compensation;
    if total_weight <= 0.0 || !total_weight.is_finite() {
        return None;
    }

    let result = (weighted_sum + weighted_compensation) / total_weight;
    result.is_finite().then_some(result)
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    fn finite_value(value: f64) -> bool {
        value == value && value != f64::INFINITY && value != f64::NEG_INFINITY
    }

    fn magnitude(value: f64) -> f64 {
        if value < 0.0 { -value } else { value }
    }

    pub fn weighted_mean(
        values: &[f64],
        weights: &[f64],
    ) -> (result: Option<f64>)
        ensures
            (values.len() != weights.len() || values.len() == 0) ==> result == None,
    {
        if values.is_empty() || values.len() != weights.len() {
            return None;
        }

        let mut weighted_sum = 0.0;
        let mut weighted_compensation = 0.0;
        let mut total_weight = 0.0;
        let mut weight_compensation = 0.0;

        let mut index = 0usize;
        while index < values.len()
            invariant
                index <= values.len(),
                values.len() == weights.len(),
            decreases values.len() - index,
        {
            let value = values[index];
            let weight = weights[index];
            if !finite_value(value) || !finite_value(weight) || weight < 0.0 {
                return None;
            }

            let product = value * weight;
            if !finite_value(product) {
                return None;
            }

            let next_weighted_sum = weighted_sum + product;
            if magnitude(weighted_sum) >= magnitude(product) {
                weighted_compensation += (weighted_sum - next_weighted_sum) + product;
            } else {
                weighted_compensation += (product - next_weighted_sum) + weighted_sum;
            }
            weighted_sum = next_weighted_sum;

            let next_weight = total_weight + weight;
            if magnitude(total_weight) >= magnitude(weight) {
                weight_compensation += (total_weight - next_weight) + weight;
            } else {
                weight_compensation += (weight - next_weight) + total_weight;
            }
            total_weight = next_weight;
            index += 1;
        }

        let total_weight = total_weight + weight_compensation;
        if total_weight <= 0.0 || !finite_value(total_weight) {
            return None;
        }

        let result = (weighted_sum + weighted_compensation) / total_weight;
        if finite_value(result) {
            Some(result)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculates_known_weighted_means() {
        assert_eq!(weighted_mean(&[1.0, 3.0], &[1.0, 3.0]), Some(2.5));
    }

    #[test]
    fn handles_empty_and_mismatched_inputs() {
        assert_eq!(weighted_mean(&[], &[]), None);
        assert_eq!(weighted_mean(&[1.0], &[]), None);
        assert_eq!(weighted_mean(&[1.0, 2.0], &[1.0]), None);
    }

    #[test]
    fn accepts_negative_values_and_zero_weights() {
        assert_eq!(weighted_mean(&[-2.0, 4.0], &[1.0, 1.0]), Some(1.0));
        assert_eq!(weighted_mean(&[10.0, 20.0], &[0.0, 1.0]), Some(20.0));
    }

    #[test]
    fn rejects_invalid_weights_and_nonpositive_totals() {
        assert_eq!(weighted_mean(&[1.0], &[-1.0]), None);
        assert_eq!(weighted_mean(&[1.0], &[f64::NAN]), None);
        assert_eq!(weighted_mean(&[1.0], &[f64::INFINITY]), None);
        assert_eq!(weighted_mean(&[1.0, 2.0], &[0.0, 0.0]), None);
    }

    #[test]
    fn rejects_nonfinite_values() {
        assert_eq!(weighted_mean(&[f64::NAN], &[1.0]), None);
        assert_eq!(weighted_mean(&[f64::INFINITY], &[1.0]), None);
    }

    #[test]
    fn handles_duplicate_values() {
        let result = weighted_mean(&[2.0, 2.0, 6.0], &[1.0, 1.0, 2.0]).unwrap();

        assert!((result - 4.0).abs() < 1e-12);
    }

    #[test]
    fn rejects_finite_products_that_overflow() {
        assert_eq!(weighted_mean(&[f64::MAX], &[2.0]), None);
    }
}
