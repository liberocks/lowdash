use std::ops::Mul;

/// Returns `start` multiplied by every value in `values`.
///
/// Unlike [`product`](crate::product), this function uses the caller-provided
/// starting value and returns it unchanged for empty input.
///
/// # Complexity
///
/// Runs in `O(n)` time and `O(1)` additional space.
///
/// # Examples
///
/// ```rust
/// use lowdash::product_with_start;
///
/// assert_eq!(product_with_start(&[2, 3, 4], 10), 240);
/// assert_eq!(product_with_start::<i32>(&[], 10), 10);
/// ```
#[cfg(not(verus_only))]
pub fn product_with_start<T>(values: &[T], start: T) -> T
where
    T: Copy + Mul<Output = T>,
{
    values
        .iter()
        .copied()
        .fold(start, |result, value| result * value)
}

#[cfg(verus_only)]
use vstd::prelude::*;
#[cfg(verus_only)]
use vstd::std_specs::ops::MulSpec;

#[cfg(verus_only)]
verus! {
    pub open spec fn product_from_valid<T: MulSpec<Output = T> + Copy>(
        values: Seq<T>,
        index: nat,
        accumulator: T,
    ) -> bool
        decreases if index < values.len() { values.len() - index } else { 0 },
    {
        if index >= values.len() {
            true
        } else {
            accumulator.mul_req(values[index as int])
                && product_from_valid(values, index + 1, accumulator.mul_spec(values[index as int]))
        }
    }

    pub fn product_with_start<T>(values: &[T], start: T) -> T
    where
        T: Copy + Mul<Output = T> + MulSpec<Output = T>,
        requires
            T::obeys_mul_spec(),
            product_from_valid(values@, 0, start),
    {
        let length = values.len();
        let mut index = 0usize;
        let mut result = start;
        while index < length
            invariant
                index <= length,
                T::obeys_mul_spec(),
                length == values.len(),
                product_from_valid(values@, index as nat, result),
            decreases length - index,
        {
            let value = values[index];
            let previous = result;
            assert(T::obeys_mul_spec());
            assert(previous.mul_req(value));
            let next = std::ops::Mul::mul(previous, value);
            assert(next == previous.mul_spec(value));
            result = next;
            index += 1;
        }
        result
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_product_with_start_integers() {
        assert_eq!(product_with_start(&[2, 3, 4], 10), 240);
    }

    #[test]
    fn test_product_with_start_empty_returns_start() {
        assert_eq!(product_with_start::<i32>(&[], 10), 10);
        assert_eq!(product_with_start::<f64>(&[], 2.5), 2.5);
    }

    #[test]
    fn test_product_with_start_floats() {
        assert_eq!(product_with_start(&[1.5, 2.0, 3.0], 2.0), 18.0);
    }

    #[test]
    fn test_product_with_start_zero_and_single_value() {
        assert_eq!(product_with_start(&[0, 2, 3], 10), 0);
        assert_eq!(product_with_start(&[7], 3), 21);
    }
}
