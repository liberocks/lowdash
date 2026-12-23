use std::ops::{Add, Div};

/// Returns the arithmetic mean, or zero for an empty collection.
///
/// # Arguments
/// * `collection` - Numbers to average.
///
/// # Returns
/// * `T` - The arithmetic mean.
///
/// # Examples
/// ```rust
/// use lowdash::mean;
/// let numbers = vec![1.0, 2.0, 3.0, 4.0, 5.0];
/// let result = mean(&numbers);
/// assert_eq!(result, 3.0);
/// ```
///
/// ```rust
/// use lowdash::mean;
/// let numbers = vec![1, 2, 3, 4, 5];
/// let result = mean(&numbers);
/// assert_eq!(result, 3);
/// ```
///
/// ```rust
/// use lowdash::mean;
/// let empty: Vec<f64> = vec![];
/// let result = mean(&empty);
/// assert_eq!(result, 0.0);
/// ```
#[cfg(not(verus_only))]
pub fn mean<T>(collection: &[T]) -> T
where
    T: Add<Output = T> + Div<Output = T> + From<u8> + Copy,
{
    let length = collection.len();
    if length == 0 {
        return T::from(0);
    }

    let sum = collection.iter().fold(T::from(0), |acc, &x| acc + x);

    // Build the divisor from bits so large lengths do not truncate to u8.
    let mut divisor = T::from(0);
    let mut power = T::from(1);
    let mut remaining = length;
    while remaining > 0 {
        if remaining % 2 == 1 {
            divisor = divisor + power;
        }
        remaining /= 2;
        if remaining > 0 {
            power = power + power;
        }
    }

    sum / divisor
}

#[cfg(verus_only)]
use vstd::prelude::*;
#[cfg(verus_only)]
use vstd::std_specs::convert::FromSpec;
#[cfg(verus_only)]
use vstd::std_specs::ops::{AddSpec, DivSpec};

#[cfg(verus_only)]
verus! {
    pub open spec fn mean_sum<T: AddSpec<Output = T> + Copy>(
        values: Seq<T>,
        index: nat,
        accumulator: T,
    ) -> T
        decreases if index < values.len() { values.len() - index } else { 0 },
    {
        if index >= values.len() {
            accumulator
        } else {
            mean_sum(
                values,
                index + 1,
                accumulator.add_spec(values[index as int]),
            )
        }
    }

    pub open spec fn mean_sum_valid<T: AddSpec<Output = T> + Copy>(
        values: Seq<T>,
        index: nat,
        accumulator: T,
    ) -> bool
        decreases if index < values.len() { values.len() - index } else { 0 },
    {
        if index >= values.len() {
            true
        } else {
            accumulator.add_req(values[index as int])
                && mean_sum_valid(
                    values,
                    index + 1,
                    accumulator.add_spec(values[index as int]),
                )
        }
    }

    pub open spec fn mean_divisor<T: AddSpec<Output = T> + Copy>(
        remaining: nat,
        divisor: T,
        power: T,
    ) -> T
        decreases remaining,
    {
        if remaining == 0 {
            divisor
        } else {
            let next_divisor = if remaining % 2 == 1 {
                divisor.add_spec(power)
            } else {
                divisor
            };
            let next_power = if remaining / 2 > 0 {
                power.add_spec(power)
            } else {
                power
            };
            mean_divisor(remaining / 2, next_divisor, next_power)
        }
    }

    pub open spec fn mean_divisor_valid<T: AddSpec<Output = T> + Copy>(
        remaining: nat,
        divisor: T,
        power: T,
    ) -> bool
        decreases remaining,
    {
        if remaining == 0 {
            true
        } else {
            (remaining % 2 != 1 || divisor.add_req(power))
                && (remaining / 2 == 0 || power.add_req(power))
                && mean_divisor_valid(
                    remaining / 2,
                    if remaining % 2 == 1 {
                        divisor.add_spec(power)
                    } else {
                        divisor
                    },
                    if remaining / 2 > 0 {
                        power.add_spec(power)
                    } else {
                        power
                    },
                )
        }
    }

    pub open spec fn mean_value<T: AddSpec<Output = T> + DivSpec<Output = T> + Copy>(
        values: Seq<T>,
        zero: T,
        one: T,
    ) -> T {
        if values.len() == 0 {
            zero
        } else {
            mean_sum(values, 0, zero).div_spec(mean_divisor(values.len(), zero, one))
        }
    }

    pub fn mean<T>(collection: &[T]) -> (result: T)
        where
            T: Add<Output = T>
                + AddSpec<Output = T>
                + Div<Output = T>
                + DivSpec<Output = T>
                + From<u8>
                + FromSpec<u8>
                + Copy,
        requires
            T::obeys_add_spec(),
            T::obeys_div_spec(),
            T::obeys_from_spec(),
            mean_sum_valid(collection@, 0, T::from_spec(0u8)),
            collection.len() > 0 ==> mean_divisor_valid(
                collection.len() as nat,
                T::from_spec(0u8),
                T::from_spec(1u8),
            ),
            collection.len() > 0 ==> #[trigger] mean_sum(collection@, 0, T::from_spec(0u8))
                .div_req(mean_divisor(
                    collection.len() as nat,
                    T::from_spec(0u8),
                    T::from_spec(1u8),
                )),
        ensures
            result == mean_value(
                collection@,
                T::from_spec(0u8),
                T::from_spec(1u8),
            ),
    {
        let length = collection.len();
        let zero = T::from(0);
        assert(call_ensures(T::from, (0u8,), zero));
        assert(zero == T::from_spec(0u8));
        if length == 0 {
            return zero;
        }

        assert(mean_sum_valid(collection@, 0, zero));

        let mut index = 0usize;
        let mut sum = zero;
        while index < length
            invariant
                index <= length,
                length == collection.len(),
                T::obeys_add_spec(),
                mean_sum_valid(collection@, index as nat, sum),
                mean_sum(collection@, index as nat, sum)
                    == mean_sum(collection@, 0, zero),
            decreases length - index,
        {
            let value = collection[index];
            let previous = sum;
            assert(previous.add_req(value));
            let next = std::ops::Add::add(previous, value);
            assert(next == previous.add_spec(value));
            sum = next;
            index += 1;
        }
        assert(index == length);
        assert(mean_sum(collection@, length as nat, sum) == sum);
        assert(sum == mean_sum(collection@, 0, zero));

        let one = T::from(1);
        assert(call_ensures(T::from, (0u8,), zero));
        assert(call_ensures(T::from, (1u8,), one));
        assert(one == T::from_spec(1u8));
        assert(mean_divisor_valid(length as nat, zero, one));
        let mut divisor = zero;
        let mut power = one;
        let mut remaining = length;
        while remaining > 0
            invariant
                T::obeys_add_spec(),
                mean_divisor_valid(remaining as nat, divisor, power),
                mean_divisor(remaining as nat, divisor, power)
                    == mean_divisor(length as nat, zero, one),
            decreases remaining,
        {
            if remaining % 2 == 1 {
                let previous = divisor;
                assert(previous.add_req(power));
                let next = std::ops::Add::add(previous, power);
                assert(next == previous.add_spec(power));
                divisor = next;
            }
            remaining /= 2;
            if remaining > 0 {
                let previous = power;
                assert(previous.add_req(power));
                let next = std::ops::Add::add(previous, power);
                assert(next == previous.add_spec(power));
                power = next;
            }
        }
        assert(mean_divisor(0, divisor, power) == divisor);
        assert(divisor == mean_divisor(length as nat, zero, one));
        assert(mean_sum(collection@, 0, zero).div_req(
            mean_divisor(length as nat, zero, one),
        ));
        assert(sum.div_req(divisor));
        let result = std::ops::Div::div(sum, divisor);
        assert(result == sum.div_spec(divisor));
        assert(result == mean_value(collection@, zero, one));
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mean_integers() {
        let numbers = vec![1, 2, 3, 4, 5];
        assert_eq!(mean(&numbers), 3);
    }

    #[test]
    fn test_mean_floats() {
        let numbers = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        assert_eq!(mean(&numbers), 3.0);
    }

    #[test]
    fn test_mean_empty() {
        let empty: Vec<f64> = vec![];
        assert_eq!(mean(&empty), 0.0);
    }

    #[test]
    fn test_mean_single_element() {
        let numbers = vec![42];
        assert_eq!(mean(&numbers), 42);
    }

    #[test]
    fn test_mean_negative_numbers() {
        let numbers = vec![-1.0, -2.0, -3.0, -4.0, -5.0];
        assert_eq!(mean(&numbers), -3.0);
    }

    #[test]
    fn test_mean_mixed_positive_negative() {
        let numbers = vec![-2, -1, 0, 1, 2];
        assert_eq!(mean(&numbers), 0);
    }

    #[test]
    fn test_mean_decimal_result() {
        let numbers = vec![1.0, 2.0, 3.0];
        assert_eq!(mean(&numbers), 2.0);
    }

    #[test]
    fn test_mean_large_integers() {
        let numbers = vec![1; 256];
        assert_eq!(mean(&numbers), 1);
    }

    #[test]
    fn test_mean_large_floats() {
        let numbers = vec![1.0; 4096];
        assert_eq!(mean(&numbers), 1.0);
    }
}
