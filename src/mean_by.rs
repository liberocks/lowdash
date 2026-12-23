/// Returns the mean of values produced by `iteratee`, or `0.0` if empty.
///
/// # Arguments
/// * `collection` - Items to average.
/// * `iteratee` - Function mapping an item to `f64`.
///
/// # Returns
/// * `f64` - The mapped mean.
///
/// # Examples
/// ```rust
/// use lowdash::mean_by;
///
/// let objects = vec![(1, 4), (2, 6), (3, 8)];
/// let mean = mean_by(&objects, |&(x, _)| x as f64);
/// assert!((mean - 2.0).abs() < f64::EPSILON);
///
/// // Calculate mean of y coordinates
/// let mean_y = mean_by(&objects, |&(_, y)| y as f64);
/// assert!((mean_y - 6.0).abs() < f64::EPSILON);
/// ```
#[cfg(not(verus_only))]
pub fn mean_by<T, F>(collection: &[T], iteratee: F) -> f64
where
    F: Fn(&T) -> f64,
{
    let length = collection.len();
    if length == 0 {
        return 0.0;
    }

    let sum = collection
        .iter()
        .fold(0.0, |acc, item| acc + iteratee(item));

    sum / length as f64
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    pub fn mean_by<T, F>(
        collection: &[T],
        iteratee: F,
    ) -> (result: f64)
    where
        F: Fn(&T) -> f64,
        requires
            forall|i: int|
                0 <= i && i < collection.len()
                    ==> call_requires(iteratee, (&collection[i],)),
        ensures
            collection.len() == 0 ==> result == 0.0_f64,
    {
        let length = collection.len();
        if length == 0 {
            return 0.0;
        }

        let mut index = 0usize;
        let mut sum = 0.0_f64;
        while index < length
            invariant
                index <= length,
                length == collection.len(),
                forall|i: int|
                    0 <= i && i < collection.len()
                        ==> call_requires(iteratee, (&collection[i],)),
            decreases length - index,
        {
            let value = iteratee(&collection[index]);
            sum += value;
            index += 1;
        }

        sum / length as f64
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mean_by_numbers() {
        let numbers = vec![(1, 10), (2, 20), (3, 30)];

        // Test x coordinates
        let mean_x = mean_by(&numbers, |&(x, _)| x as f64);
        assert!((mean_x - 2.0).abs() < f64::EPSILON);

        // Test y coordinates
        let mean_y = mean_by(&numbers, |&(_, y)| y as f64);
        assert!((mean_y - 20.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_mean_by_empty() {
        let empty: Vec<(i32, i32)> = vec![];
        let mean = mean_by(&empty, |&(x, _)| x as f64);
        assert_eq!(mean, 0.0);
    }

    #[test]
    fn test_mean_by_single_element() {
        let numbers = vec![(5, 10)];
        let mean = mean_by(&numbers, |&(x, _)| x as f64);
        assert!((mean - 5.0).abs() < f64::EPSILON);
    }
}
