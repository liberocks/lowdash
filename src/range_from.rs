/// Generates `element_num` values starting at `start`, stepping by `1` or `-1`.
///
/// # Arguments
/// * `start` - First value.
/// * `element_num` - Number of values; negative means descending.
///
/// # Returns
/// * `Vec<T>` - The generated range.
///
/// # Examples
/// ```rust
/// use lowdash::range_from;
/// let result = range_from(5, 3);
/// assert_eq!(result, vec![5, 6, 7]);
/// ```
///
/// ```rust
/// use lowdash::range_from;
/// let result = range_from(5, -3);
/// assert_eq!(result, vec![5, 4, 3]);
/// ```
#[cfg(not(verus_only))]
pub fn range_from<T>(start: T, element_num: i32) -> Vec<T>
where
    T: Copy + std::ops::Add<Output = T> + std::ops::Sub<Output = T> + From<i32>,
{
    let wide_element_num = element_num as i64;
    let length = if wide_element_num < 0 {
        (-wide_element_num) as usize
    } else {
        wide_element_num as usize
    };
    let step: T = if element_num < 0 {
        (-1).into()
    } else {
        1.into()
    };
    let mut result = Vec::with_capacity(length);
    let mut current = start;

    for index in 0..length {
        result.push(current);
        if index + 1 < length {
            current = current + step;
        }
    }
    result
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    pub fn range_from<T>(start: T, element_num: i32) -> (result: Vec<T>)
    where
        T: Copy + std::ops::Add<Output = T> + std::ops::Sub<Output = T> + From<i32>,
        ensures
            result.len() == if element_num < 0 {
                (-(element_num as i64)) as usize
            } else {
                element_num as usize
            },
    {
        let wide_element_num = element_num as i64;
        let length = if wide_element_num < 0 {
            (-wide_element_num) as usize
        } else {
            wide_element_num as usize
        };
        assert(length <= i32::MAX as usize + 1);

        let step: T = if element_num < 0 {
            (-1).into()
        } else {
            1.into()
        };
        let mut result: Vec<T> = Vec::new();
        let mut current = start;
        let mut index = 0usize;

        while index < length
            invariant
                index <= length,
                length <= i32::MAX as usize + 1,
                result.len() == index,
            decreases length - index,
        {
            result.push(current);
            index += 1;
            if index < length {
                current = current + step;
            }
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_range_from_positive() {
        let result = range_from(5, 3);
        assert_eq!(result, vec![5, 6, 7]);
    }

    #[test]
    fn test_range_from_negative() {
        let result = range_from(5, -3);
        assert_eq!(result, vec![5, 4, 3]);
    }

    #[test]
    fn test_range_from_zero() {
        let result: Vec<i32> = range_from(5, 0);
        assert_eq!(result, Vec::new());
    }

    #[test]
    fn test_range_from_float() {
        let result = range_from(1.0, 3);
        assert_eq!(result, vec![1.0, 2.0, 3.0]);
    }

    #[test]
    fn test_range_from_float_negative() {
        let result = range_from(3.0, -3);
        assert_eq!(result, vec![3.0, 2.0, 1.0]);
    }

    #[test]
    fn test_range_from_large() {
        let result = range_from(998, 3);
        assert_eq!(result, vec![998, 999, 1000]);
    }

    #[test]
    fn test_range_from_large_negative() {
        let result = range_from(1000, -3);
        assert_eq!(result, vec![1000, 999, 998]);
    }
}
