/// Returns all overlapping windows of `size` items.
///
/// A zero size panics with the same message as [`crate::chunk`]. Empty inputs
/// and sizes larger than the collection return an empty vector.
///
/// **Time Complexity:** O((n - size + 1) * size) to clone the windows, with
/// O((n - size + 1) * size) output space.
///
/// # Panics
/// Panics if `size` is zero.
///
/// # Examples
/// ```rust
/// use lowdash::windows;
///
/// assert_eq!(windows(&[1, 2, 3, 4], 3), vec![
///     vec![1, 2, 3],
///     vec![2, 3, 4],
/// ]);
/// ```
#[cfg(not(verus_only))]
pub fn windows<T>(collection: &[T], size: usize) -> Vec<Vec<T>>
where
    T: Clone,
{
    if size == 0 {
        panic!("Chunk size must be greater than 0");
    }

    if size > collection.len() {
        return Vec::new();
    }

    let count = collection.len() - size + 1;
    let mut result = Vec::with_capacity(count);

    for start in 0..count {
        result.push(collection[start..start + size].to_vec());
    }

    result
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    pub fn windows<T: Clone>(collection: &[T], size: usize) -> (result: Vec<Vec<T>>)
        requires size > 0,
        ensures result.len() == if size <= collection.len() {
            collection.len() - size + 1
        } else {
            0
        },
    {
        if size == 0 || size > collection.len() {
            return Vec::new();
        }

        let last_start = collection.len() - size;
        let count = last_start + 1;
        assert(last_start + size == collection.len());
        assert(count <= collection.len());
        let mut start = 0usize;
        let mut result: Vec<Vec<T>> = Vec::new();

        while start <= last_start
            invariant
                start <= count,
                count == last_start + 1,
                count <= collection.len(),
                last_start + size == collection.len(),
                result.len() == start,
            decreases count - start
        {
            assert(start + size <= collection.len());

            let mut window: Vec<T> = Vec::new();
            let mut offset = 0usize;

            while offset < size
                invariant
                    offset <= size,
                    window.len() == offset,
                    start + size <= collection.len(),
                    start + offset <= collection.len(),
                decreases size - offset
            {
                window.push(collection[start + offset].clone());
                offset += 1;
            }

            result.push(window);
            start += 1;
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_overlapping_windows() {
        assert_eq!(
            windows(&[1, 2, 3, 4], 3),
            vec![vec![1, 2, 3], vec![2, 3, 4]]
        );
    }

    #[test]
    fn returns_one_window_when_size_matches_length() {
        assert_eq!(windows(&[1, 2, 3], 3), vec![vec![1, 2, 3]]);
    }

    #[test]
    fn returns_empty_for_empty_or_oversized_inputs() {
        let empty: [i32; 0] = [];

        assert_eq!(windows(&empty, 2), Vec::<Vec<i32>>::new());
        assert_eq!(windows(&[1, 2], 3), Vec::<Vec<i32>>::new());
    }

    #[test]
    #[should_panic(expected = "Chunk size must be greater than 0")]
    fn panics_for_zero_size_like_chunk() {
        let _ = windows(&[1, 2, 3], 0);
    }

    #[test]
    fn works_with_custom_types() {
        #[derive(Debug, PartialEq, Clone)]
        struct Point {
            x: i32,
        }

        let points = [Point { x: 1 }, Point { x: 2 }, Point { x: 3 }];

        assert_eq!(
            windows(&points, 2),
            vec![
                vec![Point { x: 1 }, Point { x: 2 }],
                vec![Point { x: 2 }, Point { x: 3 }],
            ]
        );
    }
}
