/// Generates `0..element_num`, or a descending range from `0` for a negative
/// `element_num`.
///
/// # Arguments
/// * `element_num` - Number of elements and direction.
///
/// # Returns
/// * `Vec<i32>` - The generated range.
///
/// # Examples
/// ```rust
/// use lowdash::range;
/// let result = range(5);
/// assert_eq!(result, vec![0, 1, 2, 3, 4]);
/// ```
///
/// ```rust
/// use lowdash::range;
/// let result = range(-5);
/// assert_eq!(result, vec![0, -1, -2, -3, -4]);
/// ```
#[cfg(not(verus_only))]
pub fn range(element_num: i32) -> Vec<i32> {
    let length = (element_num as i64).abs() as usize;
    let step = if element_num < 0 { -1_i64 } else { 1_i64 };
    let mut result = Vec::with_capacity(length);

    for index in 0..length {
        result.push(((index as i64) * step) as i32);
    }

    result
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    pub fn range(element_num: i32) -> (result: Vec<i32>)
        ensures
            result.len() == if element_num < 0 {
                (-(element_num as i64)) as usize
            } else {
                element_num as usize
            },
    {
        let length = if element_num < 0 {
            (-(element_num as i64)) as usize
        } else {
            element_num as usize
        };
        let mut index = 0usize;
        let mut result: Vec<i32> = Vec::new();

        while index < length
            invariant
                index <= length,
                length <= i32::MAX as usize + 1,
                result.len() == index,
            decreases length - index
        {
            assert(index <= i32::MAX as usize);
            let signed_index = index as i64;
            assert(signed_index <= i32::MAX as i64);
            let value = if element_num < 0 {
                -signed_index
            } else {
                signed_index
            };
            assert(value >= i32::MIN as i64 && value <= i32::MAX as i64);
            result.push(value as i32);
            index += 1;
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_range_positive() {
        let result = range(5);
        assert_eq!(result, vec![0, 1, 2, 3, 4]);
    }

    #[test]
    fn test_range_negative() {
        let result = range(-5);
        assert_eq!(result, vec![0, -1, -2, -3, -4]);
    }

    #[test]
    fn test_range_zero() {
        let result = range(0);
        assert_eq!(result, Vec::<i32>::new());
    }
}
