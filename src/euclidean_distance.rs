/// Returns the Euclidean distance between two points.
///
/// The points must have equal lengths and contain only finite values. Returns
/// `None` for mismatched lengths, nonfinite input, or a distance that cannot be
/// represented by `f64`. Equal empty points return `Some(0.0)`.
///
/// Coordinate differences are accumulated with a scaled sum of squares, which
/// avoids unnecessary intermediate overflow.
///
/// # Complexity
///
/// Runs in `O(n)` time and `O(1)` additional space.
///
/// # Examples
///
/// ```rust
/// use lowdash::euclidean_distance;
///
/// assert_eq!(euclidean_distance(&[0.0, 0.0], &[3.0, 4.0]), Some(5.0));
/// assert_eq!(euclidean_distance(&[], &[]), Some(0.0));
/// ```
#[cfg(not(verus_only))]
pub fn euclidean_distance(p: &[f64], q: &[f64]) -> Option<f64> {
    if p.len() != q.len() {
        return None;
    }
    if p.is_empty() {
        return Some(0.0);
    }

    let mut scale = 0.0_f64;
    let mut scaled_sum = 0.0_f64;
    for (&left, &right) in p.iter().zip(q) {
        if left - left != 0.0 || right - right != 0.0 {
            return None;
        }

        let left_magnitude = left.abs();
        let right_magnitude = right.abs();
        let difference = if (left < 0.0) == (right < 0.0) {
            (left_magnitude - right_magnitude).abs()
        } else {
            left_magnitude + right_magnitude
        };
        if difference - difference != 0.0 {
            return None;
        }

        if difference == 0.0 {
            continue;
        }

        if difference > scale {
            let ratio = scale / difference;
            scaled_sum = 1.0 + scaled_sum * ratio * ratio;
            scale = difference;
        } else {
            let ratio = difference / scale;
            scaled_sum += ratio * ratio;
        }
    }

    let distance = scale * crate::common::sqrt_nonnegative(scaled_sum);
    if distance - distance != 0.0 {
        None
    } else {
        Some(distance)
    }
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    pub fn euclidean_distance(p: &[f64], q: &[f64]) -> (result: Option<f64>)
        ensures
            p.len() != q.len() ==> result.is_none(),
    {
        if p.len() != q.len() {
            return None;
        }
        if p.is_empty() {
            return Some(0.0);
        }

        let mut scale = 0.0_f64;
        let mut scaled_sum = 0.0_f64;
        let mut index = 0usize;
        while index < p.len()
            invariant
                index <= p.len(),
                p.len() == q.len(),
            decreases p.len() - index,
        {
            let left = p[index];
            let right = q[index];
            if left - left != 0.0 || right - right != 0.0 {
                return None;
            }
            let left_magnitude = if left < 0.0 { 0.0 - left } else { left };
            let right_magnitude = if right < 0.0 { 0.0 - right } else { right };
            let difference = if (left < 0.0) == (right < 0.0) {
                let difference = left_magnitude - right_magnitude;
                if difference < 0.0 { 0.0 - difference } else { difference }
            } else {
                left_magnitude + right_magnitude
            };
            if difference - difference != 0.0 {
                return None;
            }

            if difference != 0.0 {
                if difference > scale {
                    let ratio = scale / difference;
                    scaled_sum = 1.0 + scaled_sum * ratio * ratio;
                    scale = difference;
                } else {
                    let ratio = difference / scale;
                    scaled_sum += ratio * ratio;
                }
            }
            index += 1;
        }

        let distance = scale * crate::common::sqrt_nonnegative(scaled_sum);
        if distance - distance != 0.0 {
            None
        } else {
            Some(distance)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_euclidean_distance_known_points() {
        assert_eq!(euclidean_distance(&[0.0, 0.0], &[3.0, 4.0]), Some(5.0));
        assert_eq!(euclidean_distance(&[1.0, -2.0], &[4.0, 2.0]), Some(5.0));
    }

    #[test]
    fn test_euclidean_distance_empty_and_equal_points() {
        assert_eq!(euclidean_distance(&[], &[]), Some(0.0));
        assert_eq!(euclidean_distance(&[1.0, 2.0], &[1.0, 2.0]), Some(0.0));
    }

    #[test]
    fn test_euclidean_distance_mismatched_lengths() {
        assert_eq!(euclidean_distance(&[1.0], &[1.0, 2.0]), None);
    }

    #[test]
    fn test_euclidean_distance_rejects_nonfinite_inputs() {
        assert_eq!(euclidean_distance(&[f64::NAN], &[0.0]), None);
        assert_eq!(euclidean_distance(&[f64::INFINITY], &[0.0]), None);
        assert_eq!(euclidean_distance(&[0.0], &[f64::NEG_INFINITY]), None);
    }

    #[test]
    fn test_euclidean_distance_uses_stable_hypot_accumulation() {
        let result = euclidean_distance(&[1.0e200, 0.0], &[0.0, 1.0e200]).unwrap();
        let expected = 2.0_f64.sqrt() * 1.0e200;

        assert!((result - expected).abs() / expected < 1.0e-15);
    }

    #[test]
    fn test_euclidean_distance_rejects_result_overflow() {
        assert_eq!(euclidean_distance(&[f64::MAX], &[-f64::MAX]), None);
    }
}
