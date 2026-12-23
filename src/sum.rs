/// Returns the sum of all items, using `T::default()` for an empty collection.
///
/// # Arguments
/// * `collection` - Values to add.
///
/// # Returns
/// * `T` - The sum.
///
/// # Examples
/// ```rust
/// use lowdash::sum;
///
/// // Integer sum
/// assert_eq!(sum(&[1, 2, 3, 4, 5]), 15);
///
/// // Float sum
/// assert_eq!(sum(&[1.1, 2.2, 3.3]), 6.6);
/// ```
#[cfg(not(verus_only))]
pub fn sum<T>(collection: &[T]) -> T
where
    T: std::ops::Add<Output = T> + Copy + Default,
{
    collection.iter().fold(T::default(), |acc, &x| acc + x)
}

#[cfg(verus_only)]
use vstd::prelude::*;
#[cfg(verus_only)]
use vstd::std_specs::ops::AddSpec;

#[cfg(verus_only)]
verus! {
    pub open spec fn sum_adds_valid<T: AddSpec<Output = T> + Copy>(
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
                && sum_adds_valid(values, index + 1, accumulator.add_spec(values[index as int]))
        }
    }

    pub fn sum<T>(collection: &[T]) -> T
    where
        T: std::ops::Add<Output = T> + AddSpec<Output = T> + Copy + Default,
        requires
            T::obeys_add_spec(),
            forall|initial: T|
                call_ensures(T::default, (), initial)
                    ==> sum_adds_valid(collection@, 0, initial),
    {
        let length = collection.len();
        let mut index = 0usize;
        let mut result = T::default();
        while index < length
            invariant
                index <= length,
                T::obeys_add_spec(),
                length == collection.len(),
                sum_adds_valid(collection@, index as nat, result),
            decreases length - index,
        {
            let value = collection[index];
            let previous = result;
            assert(T::obeys_add_spec());
            assert(previous.add_req(value));
            let next = std::ops::Add::add(previous, value);
            assert(next == previous.add_spec(value));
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
    fn test_sum_integers() {
        assert_eq!(sum(&[1, 2, 3, 4, 5]), 15);
        assert_eq!(sum(&[-1, -2, -3]), -6);
        assert_eq!(sum(&[0, 0, 0]), 0);
    }

    #[test]
    fn test_sum_floats() {
        let result: f64 = sum(&[1.1, 2.2, 3.3]);
        assert!((result - 6.6).abs() < f64::EPSILON);

        let result: f64 = sum(&[-1.5, 2.5, -3.5]);
        assert!((result - (-2.5)).abs() < f64::EPSILON);
    }

    #[test]
    fn test_sum_empty() {
        assert_eq!(sum::<i32>(&[]), 0);
        assert_eq!(sum::<f64>(&[]), 0.0);
    }

    #[test]
    #[allow(clippy::approx_constant)]
    fn test_sum_single_element() {
        assert_eq!(sum(&[42]), 42);
        assert_eq!(sum(&[3.14]), 3.14);
    }
}
