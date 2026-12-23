/// Returns the least common multiple of all values.
///
/// An empty collection returns `Some(1)`, the multiplicative identity. If any
/// value is zero, the result is `Some(0)`. Returns `None` when the nonzero
/// result cannot be represented by `u64`.
///
/// The calculation divides by the greatest common divisor before multiplying,
/// minimizing the chance of checked overflow.
///
/// # Complexity
///
/// Runs in `O(values.len() * log(max(values)))` time and `O(1)` space.
///
/// # Examples
///
/// ```rust
/// use lowdash::least_common_multiple;
///
/// assert_eq!(least_common_multiple(&[4, 6, 8]), Some(24));
/// assert_eq!(least_common_multiple(&[]), Some(1));
/// assert_eq!(least_common_multiple(&[0, 12]), Some(0));
/// ```
#[cfg(not(verus_only))]
pub fn least_common_multiple(values: &[u64]) -> Option<u64> {
    if values.contains(&0) {
        return Some(0);
    }

    let mut result = 1_u64;
    for &value in values {
        let divisor = crate::greatest_common_divisor(&[result, value]);
        if divisor == 0 {
            return None;
        }
        result = (result / divisor).checked_mul(value)?;
    }

    Some(result)
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    pub fn least_common_multiple(values: &[u64]) -> Option<u64> {
        let mut scan = 0usize;
        while scan < values.len()
            invariant
                scan <= values.len(),
                forall|i: int| 0 <= i && i < scan ==> values[i] > 0,
            decreases values.len() - scan,
        {
            if values[scan] == 0 {
                return Some(0);
            }
            assert(values[scan as int] > 0);
            scan += 1;
        }

        let mut result = 1u64;
        let mut index = 0usize;
        while index < values.len()
            invariant
                index <= values.len(),
                result > 0,
                forall|i: int| 0 <= i && i < values.len() ==> values[i] > 0,
            decreases values.len() - index,
        {
            let value = values[index];
            let mut left = result;
            let mut right = value;
            if left < right {
                let smaller = left;
                left = right;
                right = smaller;
            }
            assert(left >= right);
            assert(right <= result);
            while right != 0
                invariant
                    left >= right,
                    right <= result,
                    left <= result || right > 0,
                    left > 0,
                decreases right,
            {
                let remainder = left % right;
                assert(remainder < right);
                left = right;
                right = remainder;
            }
            assert(left <= result);
            assert(left > 0);
            let divisor = left;

            let quotient = result / divisor;
            proof {
                vstd::arithmetic::div_mod::lemma_fundamental_div_mod(
                    result as int,
                    divisor as int,
                );
                assert(quotient as int == (result as int) / (divisor as int));
                assert(0 <= (result as int) % (divisor as int));
                assert((result as int) % (divisor as int) < divisor as int);
                assert(divisor as int <= result as int);
                if quotient == 0 {
                    assert(result as int
                        == (divisor as int) * (quotient as int)
                            + (result as int) % (divisor as int));
                    assert(result as int == (result as int) % (divisor as int));
                    assert((result as int) < (divisor as int));
                    assert(false);
                }
            }
            assert(quotient > 0);
            match quotient.checked_mul(value) {
                Some(next) => {
                    assert(next > 0);
                    result = next;
                },
                None => return None,
            }

            index += 1;
        }

        Some(result)
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_least_common_multiple_empty() {
        assert_eq!(least_common_multiple(&[]), Some(1));
    }

    #[test]
    fn test_least_common_multiple_zero_values() {
        assert_eq!(least_common_multiple(&[0]), Some(0));
        assert_eq!(least_common_multiple(&[0, 12]), Some(0));
        assert_eq!(least_common_multiple(&[u64::MAX, u64::MAX - 1, 0]), Some(0));
    }

    #[test]
    fn test_least_common_multiple_multiple_values() {
        assert_eq!(least_common_multiple(&[4, 6, 8]), Some(24));
        assert_eq!(least_common_multiple(&[21, 6, 14]), Some(42));
    }

    #[test]
    fn test_least_common_multiple_boundary() {
        assert_eq!(least_common_multiple(&[u64::MAX]), Some(u64::MAX));
        assert_eq!(least_common_multiple(&[1, u64::MAX]), Some(u64::MAX));
    }

    #[test]
    fn test_least_common_multiple_overflow() {
        assert_eq!(least_common_multiple(&[u64::MAX, u64::MAX - 1]), None);
    }
}
