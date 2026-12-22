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
verus! {
    pub fn sum<T>(collection: &[T]) -> T
    where
        T: std::ops::Add<Output = T> + Copy + Default,
    {
        let length = collection.len();
        let mut index = 0usize;
        let mut result = T::default();
        while index < length
            invariant
                index <= length,
                length == collection.len(),
            decreases length - index
        {
            result = result + collection[index];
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
