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
use vstd::std_specs::convert::FromSpec;
#[cfg(verus_only)]
use vstd::std_specs::ops::AddSpec;

#[cfg(verus_only)]
verus! {
    pub open spec fn range_from_addition_count(element_num: i32) -> nat {
        let length = if element_num < 0 {
            (-(element_num as int)) as nat
        } else {
            element_num as nat
        };
        if length == 0 { 0 } else { (length - 1) as nat }
    }

    pub open spec fn range_from_adds_valid<T: AddSpec<Output = T>>(
        current: T,
        step: T,
        remaining: nat,
    ) -> bool
        decreases remaining,
    {
        if remaining == 0 {
            true
        } else {
            current.add_req(step)
                && range_from_adds_valid(
                    current.add_spec(step),
                    step,
                    (remaining - 1) as nat,
                )
        }
    }

    pub fn range_from<T>(start: T, element_num: i32) -> (result: Vec<T>)
    where
        T: Copy
            + std::ops::Add<Output = T>
            + AddSpec<Output = T>
            + std::ops::Sub<Output = T>
            + From<i32>
            + FromSpec<i32>,
        requires
            T::obeys_add_spec(),
            T::obeys_from_spec(),
            forall|step: T|
                call_ensures(
                    T::from,
                    (if element_num < 0 { -1i32 } else { 1i32 },),
                    step,
                ) ==> range_from_adds_valid(
                    start,
                    step,
                    range_from_addition_count(element_num),
                ),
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
        assert(length == if element_num < 0 {
            (-(element_num as i64)) as usize
        } else {
            element_num as usize
        });

        let direction: i32 = if element_num < 0 { -1 } else { 1 };
        let step: T = T::from(direction);
        assert(call_ensures(T::from, (direction,), step));
        assert(range_from_adds_valid(
            start,
            step,
            range_from_addition_count(element_num),
        ));

        let mut result: Vec<T> = Vec::new();
        let mut current = start;
        let mut index = 0usize;

        while index < length
            invariant
                index <= length,
                length <= i32::MAX as usize + 1,
                result.len() == index,
                T::obeys_add_spec(),
                range_from_adds_valid(
                    current,
                    step,
                    if index < length {
                        (length - index - 1) as nat
                    } else {
                        0
                    },
                ),
            decreases length - index,
        {
            let previous_index = index;
            result.push(current);
            index += 1;
            if index < length {
                assert(previous_index < length);
                assert(length - previous_index - 1 == length - index);
                assert(range_from_adds_valid(current, step, (length - index) as nat));
                assert(current.add_req(step));
                let previous = current;
                let next = std::ops::Add::add(previous, step);
                assert(next == previous.add_spec(step));
                assert(range_from_adds_valid(
                    next,
                    step,
                    (length - index - 1) as nat,
                ));
                current = next;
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
