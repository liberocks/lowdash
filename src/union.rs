/// Returns the unique values from all collections.
///
/// Values are returned in the order of their first appearance across the collections.
///
/// **Time Complexity:** O(n²), where `n` is the total number of input values.
///
/// # Arguments
///
/// * `collections` - The collections to combine.
///
/// # Returns
///
/// * `Vec<T>` - A new vector containing each value once.
///
/// # Examples
///
/// ```rust
/// use lowdash::union;
///
/// let collections = vec![vec![1, 2, 2], vec![2, 3], vec![3, 4]];
/// let result = union(&collections);
///
/// assert_eq!(result, vec![1, 2, 3, 4]);
/// ```
#[cfg(not(verus_only))]
pub fn union<T, Slice>(collections: &[Slice]) -> Vec<T>
where
    T: PartialEq + Clone,
    Slice: AsRef<[T]>,
{
    let capacity = collections
        .iter()
        .map(|collection| collection.as_ref().len())
        .sum();
    let mut result = Vec::with_capacity(capacity);

    for collection in collections {
        for item in collection.as_ref() {
            if !result.contains(item) {
                result.push(item.clone());
            }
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

    pub fn union<T, Slice>(collections: &[Slice]) -> (result: Vec<T>)
    where
        T: PartialEq + Clone,
        Slice: AsRef<[T]>,
    {
        let mut collection_index = 0usize;
        let mut result: Vec<T> = Vec::new();
        while collection_index < collections.len()
            invariant
                collection_index <= collections.len(),
            decreases collections.len() - collection_index
        {
            let current = collections[collection_index].as_ref();
            let mut item_index = 0usize;
            while item_index < current.len()
                invariant
                    item_index <= current.len(),
                    collection_index < collections.len(),
                decreases current.len() - item_index
            {
                let mut result_index = 0usize;
                let mut already_present = false;
                while result_index < result.len() && !already_present
                    invariant
                        result_index <= result.len(),
                        item_index < current.len(),
                    decreases result.len() - result_index
                {
                    if result[result_index] == current[item_index] {
                        already_present = true;
                    }
                    result_index += 1;
                }

                if !already_present {
                    result.push(current[item_index].clone());
                }
                item_index += 1;
            }
            collection_index += 1;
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
    fn combines_collections_without_duplicates() {
        let collections = vec![vec![1, 2, 2], vec![2, 3], vec![3, 4]];

        assert_eq!(union(&collections), vec![1, 2, 3, 4]);
    }

    #[test]
    fn preserves_first_appearance_order() {
        let collections = vec![vec![3, 1, 3], vec![2, 1], vec![4, 2]];

        assert_eq!(union(&collections), vec![3, 1, 2, 4]);
    }

    #[test]
    fn handles_empty_collections() {
        let numbers = vec![1, 2, 3];
        let empty: Vec<i32> = Vec::new();

        assert_eq!(union::<i32, Vec<i32>>(&[]), Vec::new());
        assert_eq!(union(&[empty.clone(), numbers.clone()]), numbers);
        assert_eq!(union(&[numbers, empty]), vec![1, 2, 3]);
    }

    #[test]
    fn removes_duplicates_from_one_collection() {
        let collections = vec![vec![3, 1, 3, 2, 1]];

        assert_eq!(union(&collections), vec![3, 1, 2]);
    }

    #[test]
    fn works_with_custom_types() {
        let collections = vec![
            vec![Item { id: 1, name: "one" }, Item { id: 2, name: "two" }],
            vec![
                Item { id: 2, name: "two" },
                Item {
                    id: 3,
                    name: "three",
                },
            ],
        ];

        assert_eq!(
            union(&collections),
            vec![
                Item { id: 1, name: "one" },
                Item { id: 2, name: "two" },
                Item {
                    id: 3,
                    name: "three",
                },
            ]
        );
    }

    #[test]
    fn supports_floating_point_values() {
        let collections = vec![vec![1.5, 2.5], vec![2.5, 3.5]];

        assert_eq!(union(&collections), vec![1.5, 2.5, 3.5]);
    }
}
