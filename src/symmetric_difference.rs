/// Returns unique values that occur in exactly one of the two collections.
///
/// Values are emitted in stable first-appearance order while scanning the left
/// collection and then the right collection. Repeated values within one input
/// produce one output item; duplicates do not cancel one another. Membership
/// and uniqueness use `PartialEq` semantics.
///
/// **Time Complexity:** O((n + m)²), where `n` and `m` are the input lengths.
/// Extra space is O(n + m) for the result.
///
/// # Examples
/// ```rust
/// use lowdash::symmetric_difference;
///
/// assert_eq!(
///     symmetric_difference(&[1, 2, 2, 4], &[2, 3, 3, 4]),
///     vec![1, 3]
/// );
/// ```
#[cfg(not(verus_only))]
pub fn symmetric_difference<T>(left: &[T], right: &[T]) -> Vec<T>
where
    T: PartialEq + Clone,
{
    let mut result = Vec::new();

    for item in left.iter().chain(right) {
        if result.contains(item) {
            continue;
        }

        let in_left = left.contains(item);
        let in_right = right.contains(item);
        if in_left != in_right {
            result.push(item.clone());
        }
    }

    result
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    pub fn symmetric_difference<T>(left: &[T], right: &[T]) -> (result: Vec<T>)
    where
        T: PartialEq + Clone,
    {
        let mut result: Vec<T> = Vec::new();
        let mut pass = 0usize;
        while pass < 2
            invariant
                pass <= 2,
            decreases 2 - pass
        {
            let source = if pass == 0 { left } else { right };
            let mut index = 0usize;
            while index < source.len()
                invariant
                    index <= source.len(),
                decreases source.len() - index
            {
                let mut output_index = 0usize;
                let mut already_output = false;
                while output_index < result.len() && !already_output
                    invariant
                        output_index <= result.len(),
                    index < source.len(),
                    decreases result.len() - output_index
                {
                    if result[output_index] == source[index] {
                        already_output = true;
                    }
                    output_index += 1;
                }

                if !already_output {
                    let mut left_index = 0usize;
                    let mut in_left = false;
                    while left_index < left.len()
                        invariant
                            left_index <= left.len(),
                            index < source.len(),
                        decreases left.len() - left_index
                    {
                        if left[left_index] == source[index] {
                            in_left = true;
                        }
                        left_index += 1;
                    }

                    let mut right_index = 0usize;
                    let mut in_right = false;
                    while right_index < right.len()
                        invariant
                            right_index <= right.len(),
                            index < source.len(),
                        decreases right.len() - right_index
                    {
                        if right[right_index] == source[index] {
                            in_right = true;
                        }
                        right_index += 1;
                    }

                    if in_left != in_right {
                        result.push(source[index].clone());
                    }
                }
                index += 1;
            }
            pass += 1;
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_values_present_in_exactly_one_input() {
        assert_eq!(
            symmetric_difference(&[1, 2, 2, 4], &[2, 3, 3, 4]),
            vec![1, 3]
        );
    }

    #[test]
    fn preserves_stable_first_appearance_order() {
        assert_eq!(
            symmetric_difference(&[3, 1, 2], &[2, 4, 3, 5]),
            vec![1, 4, 5]
        );
    }

    #[test]
    fn emits_each_exclusive_duplicate_once() {
        assert_eq!(symmetric_difference(&[1, 1, 1], &[2, 2]), vec![1, 2]);
        assert_eq!(symmetric_difference(&[1, 1], &[1]), Vec::<i32>::new());
    }

    #[test]
    fn handles_empty_inputs() {
        let empty: [i32; 0] = [];

        assert_eq!(symmetric_difference(&empty, &[1, 2]), vec![1, 2]);
        assert_eq!(symmetric_difference(&[1, 2], &empty), vec![1, 2]);
        assert_eq!(symmetric_difference(&empty, &empty), Vec::new());
    }

    #[test]
    fn works_with_custom_types() {
        #[derive(Debug, PartialEq, Clone)]
        struct Item {
            id: u8,
            label: &'static str,
        }

        let left = [
            Item {
                id: 1,
                label: "one",
            },
            Item {
                id: 2,
                label: "left",
            },
        ];
        let right = [
            Item {
                id: 2,
                label: "left",
            },
            Item {
                id: 3,
                label: "three",
            },
        ];

        assert_eq!(
            symmetric_difference(&left, &right),
            vec![
                Item {
                    id: 1,
                    label: "one"
                },
                Item {
                    id: 3,
                    label: "three"
                }
            ]
        );
    }
}
