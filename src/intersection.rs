/// Returns the unique values present in every collection.
///
/// Values are returned in the order of their first appearance in the first collection.
/// An empty collection list or an empty input collection returns an empty vector.
///
/// **Time Complexity:** O(n * m), where `n` is the first collection length and `m` is the total
/// length of the other collections.
///
/// # Arguments
///
/// * `collections` - The collections to compare.
///
/// # Returns
///
/// * `Vec<T>` - A new vector containing unique values found in every collection.
///
/// # Examples
///
/// ```rust
/// use lowdash::intersection;
///
/// let collections = vec![vec![1, 2, 2, 3], vec![2, 3, 4], vec![0, 2, 3]];
/// let result = intersection(&collections);
///
/// assert_eq!(result, vec![2, 3]);
/// ```
#[cfg(not(verus_only))]
pub fn intersection<T, Slice>(collections: &[Slice]) -> Vec<T>
where
    T: PartialEq + Clone,
    Slice: AsRef<[T]>,
{
    if collections.is_empty() {
        return Vec::new();
    }

    let first = collections[0].as_ref();
    if first.is_empty() {
        return Vec::new();
    }

    let capacity = collections[1..]
        .iter()
        .fold(first.len(), |capacity, collection| {
            capacity.min(collection.as_ref().len())
        });
    let mut result = Vec::with_capacity(capacity);
    for item in first {
        if result.contains(item) {
            continue;
        }

        if collections[1..]
            .iter()
            .all(|collection| collection.as_ref().contains(item))
        {
            result.push(item.clone());
        }
    }

    result
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    #[verifier::external_trait_specification]
    pub trait ExAsRef<T: std::marker::PointeeSized>: std::marker::PointeeSized {
        type ExternalTraitSpecificationFor: std::convert::AsRef<T>;

        fn as_ref(&self) -> &T;
    }

    pub fn intersection<T, Slice>(collections: &[Slice]) -> (result: Vec<T>)
    where
        T: PartialEq + Clone,
        Slice: AsRef<[T]>,
    {
        if collections.len() == 0 {
            return Vec::new();
        }

        let first = collections[0].as_ref();
        let mut item_index = 0usize;
        let mut result: Vec<T> = Vec::new();
        while item_index < first.len()
            invariant
                item_index <= first.len(),
            decreases first.len() - item_index
        {
            let mut result_index = 0usize;
            let mut already_output = false;
            while result_index < result.len() && !already_output
                invariant
                    result_index <= result.len(),
                    item_index < first.len(),
                decreases result.len() - result_index
            {
                if result[result_index] == first[item_index] {
                    already_output = true;
                }
                result_index += 1;
            }

            if !already_output {
                let mut collection_index = 1usize;
                let mut present_in_all = true;
                while collection_index < collections.len() && present_in_all
                    invariant
                        collection_index <= collections.len(),
                        item_index < first.len(),
                    decreases collections.len() - collection_index
                {
                    let current = collections[collection_index].as_ref();
                    let mut current_index = 0usize;
                    let mut found = false;
                    while current_index < current.len() && !found
                        invariant
                            current_index <= current.len(),
                            collection_index < collections.len(),
                            item_index < first.len(),
                        decreases current.len() - current_index
                    {
                        if current[current_index] == first[item_index] {
                            found = true;
                        }
                        current_index += 1;
                    }
                    if !found {
                        present_in_all = false;
                    }
                    collection_index += 1;
                }

                if present_in_all {
                    result.push(first[item_index].clone());
                }
            }
            item_index += 1;
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq, Clone)]
    struct Item {
        id: u32,
        name: &'static str,
    }

    #[test]
    fn returns_values_present_in_every_collection() {
        let collections = vec![vec![1, 2, 2, 3], vec![2, 3, 4], vec![0, 2, 3]];

        assert_eq!(intersection(&collections), vec![2, 3]);
    }

    #[test]
    fn keeps_first_collection_order() {
        let collections = vec![vec![3, 1, 2, 1], vec![2, 3, 1], vec![1, 2, 3]];

        assert_eq!(intersection(&collections), vec![3, 1, 2]);
    }

    #[test]
    fn returns_empty_when_no_value_is_shared() {
        let collections = vec![vec![1, 2], vec![3, 4]];

        assert_eq!(intersection(&collections), Vec::<i32>::new());
    }

    #[test]
    fn handles_empty_collections() {
        let empty: Vec<i32> = Vec::new();
        let numbers = vec![1, 2, 3];

        assert_eq!(intersection::<i32, Vec<i32>>(&[]), Vec::new());
        assert_eq!(intersection(&[empty.clone(), numbers.clone()]), Vec::new());
        assert_eq!(intersection(&[numbers, empty]), Vec::new());
    }

    #[test]
    fn removes_duplicates_with_one_collection() {
        let collections = vec![vec![3, 1, 3, 2, 1]];

        assert_eq!(intersection(&collections), vec![3, 1, 2]);
    }

    #[test]
    fn works_with_custom_types() {
        let first = vec![Item { id: 1, name: "one" }, Item { id: 2, name: "two" }];
        let second = vec![
            Item { id: 2, name: "two" },
            Item {
                id: 3,
                name: "three",
            },
        ];

        assert_eq!(
            intersection(&[first, second]),
            vec![Item { id: 2, name: "two" }]
        );
    }

    #[test]
    fn supports_floating_point_values() {
        let collections = vec![vec![1.5, 2.5, 3.5], vec![2.5, 4.5]];

        assert_eq!(intersection(&collections), vec![2.5]);
    }
}
