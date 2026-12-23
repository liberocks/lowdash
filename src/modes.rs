use std::collections::hash_map::Entry;
use std::collections::HashMap;
use std::hash::Hash;

/// Returns the most frequent values in first-appearance order.
///
/// Every value tied for the highest frequency is returned once. An empty
/// collection returns an empty vector.
///
/// **Time Complexity:** O(n) expected for `n` items, with O(n) extra space for
/// counts and first-appearance tracking.
///
/// # Examples
/// ```rust
/// use lowdash::modes;
///
/// assert_eq!(modes(&[1, 2, 2, 3, 3, 4]), vec![2, 3]);
/// ```
#[cfg(not(verus_only))]
pub fn modes<T>(collection: &[T]) -> Vec<T>
where
    T: Eq + Hash + Clone,
{
    if std::mem::size_of::<T>() <= std::mem::size_of::<usize>() {
        return modes_owned(collection);
    }

    modes_borrowed(collection)
}

fn modes_owned<T>(collection: &[T]) -> Vec<T>
where
    T: Eq + Hash + Clone,
{
    let mut counts = HashMap::with_capacity(collection.len());
    let mut order = Vec::with_capacity(collection.len());
    let mut max_count = usize::from(!collection.is_empty());

    for item in collection {
        match counts.entry(item.clone()) {
            Entry::Occupied(mut entry) => {
                *entry.get_mut() += 1;
                max_count = max_count.max(*entry.get());
            }
            Entry::Vacant(entry) => {
                entry.insert(1);
                order.push(item);
            }
        }
    }

    order
        .into_iter()
        .filter(|item| counts.get(*item).copied() == Some(max_count))
        .cloned()
        .collect()
}

fn modes_borrowed<T>(collection: &[T]) -> Vec<T>
where
    T: Eq + Hash + Clone,
{
    let mut counts = HashMap::with_capacity(collection.len());
    let mut order = Vec::with_capacity(collection.len());
    let mut max_count = usize::from(!collection.is_empty());

    for item in collection {
        match counts.entry(item) {
            Entry::Occupied(mut entry) => {
                *entry.get_mut() += 1;
                max_count = max_count.max(*entry.get());
            }
            Entry::Vacant(entry) => {
                entry.insert(1);
                order.push(item);
            }
        }
    }

    order
        .into_iter()
        .filter(|item| counts.get(*item).copied() == Some(max_count))
        .cloned()
        .collect()
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    #[verifier::loop_isolation(false)]
    #[verifier::reject_recursive_types(T)]
    pub fn modes<T>(collection: &[T]) -> (result: Vec<T>)
    where
        T: Eq + Hash + Clone,
        requires
            vstd::std_specs::hash::obeys_key_model::<&T>(),
            vstd::std_specs::hash::builds_valid_hashers::<std::collections::hash_map::RandomState>(),
        ensures
            result.len() as nat <= collection.len() as nat,
    {
        let mut counts: HashMap<&T, usize> = HashMap::new();
        let mut order: Vec<&T> = Vec::new();
        proof {
            reveal(vstd::std_specs::hash::hash_map_inv);
            broadcast use vstd::std_specs::hash::group_hash_axioms;
            assert(vstd::std_specs::hash::hash_map_inv(&counts));
        }

        let mut index = 0usize;
        while index < collection.len()
            invariant
                index <= collection.len(),
                vstd::std_specs::hash::hash_map_inv(&counts),
                counts.len() as nat <= index as nat,
                order.len() <= index,
            decreases collection.len() - index,
        {
            match counts.entry(&collection[index]) {
                Entry::Occupied(mut entry) => {
                    *entry.get_mut() = entry.get().saturating_add(1);
                }
                Entry::Vacant(entry) => {
                    entry.insert(1);
                    order.push(&collection[index]);
                }
            }
            assert(counts.len() as nat <= index as nat + 1);
            assert(order.len() <= index + 1);
            index += 1;
        }

        let mut max_count = 0usize;
        let mut count_index = 0usize;
        while count_index < order.len()
            invariant
                count_index <= order.len(),
                order.len() <= collection.len(),
                vstd::std_specs::hash::hash_map_inv(&counts),
            decreases order.len() - count_index,
        {
            let item = order[count_index];
            if let Some(count) = counts.get(&item) {
                max_count = max_count.max(*count);
            }
            count_index += 1;
        }

        let mut result: Vec<T> = Vec::new();
        let mut output_index = 0usize;
        while output_index < order.len()
            invariant
                output_index <= order.len(),
                order.len() <= collection.len(),
                result.len() <= output_index,
                vstd::std_specs::hash::hash_map_inv(&counts),
            decreases order.len() - output_index,
        {
            let item = order[output_index];
            if counts.get(&item).copied() == Some(max_count) {
                result.push(item.clone());
            }
            output_index += 1;
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_all_most_frequent_values() {
        assert_eq!(modes(&[1, 2, 2, 3, 3, 4]), vec![2, 3]);
    }

    #[test]
    fn keeps_ties_in_first_appearance_order() {
        assert_eq!(modes(&[3, 1, 2, 3, 2, 1]), vec![3, 1, 2]);
    }

    #[test]
    fn handles_empty_and_single_value_inputs() {
        let empty: [i32; 0] = [];

        assert_eq!(modes(&empty), Vec::<i32>::new());
        assert_eq!(modes(&[7]), vec![7]);
        assert_eq!(modes(&[1, 2, 3]), vec![1, 2, 3]);
    }

    #[test]
    fn returns_a_value_once_even_when_it_repeats() {
        assert_eq!(modes(&[4, 4, 4, 2, 2]), vec![4]);
    }

    #[test]
    fn works_with_custom_hashable_types() {
        #[derive(Debug, PartialEq, Eq, Hash, Clone)]
        struct Tag {
            name: &'static str,
        }

        let tags = [
            Tag { name: "red" },
            Tag { name: "blue" },
            Tag { name: "blue" },
            Tag { name: "red" },
            Tag { name: "green" },
        ];

        assert_eq!(
            modes(&tags),
            vec![Tag { name: "red" }, Tag { name: "blue" }]
        );
    }
}
