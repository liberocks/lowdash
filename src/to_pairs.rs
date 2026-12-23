use crate::entries;
use crate::entries::Entry;
use std::collections::HashMap;

/// Collects map entries into a vector. HashMap iteration order is not specified.
/// This is an alias for [`entries`].
///
/// # Arguments
/// * `map` - Map to collect.
///
/// # Returns
/// * `Vec<Entry<K, V>>` - The map entries.
///
/// # Examples
/// ```rust
/// use lowdash::{Entry, to_pairs};
/// use std::collections::HashMap;
///
/// let mut map = HashMap::new();
/// map.insert("a", 1);
/// map.insert("b", 2);
///
/// let result = to_pairs(&map);
/// let expected = vec![
///     Entry { key: "a", value: 1 },
///     Entry { key: "b", value: 2 },
/// ];
///
/// let mut sorted_result = result.clone();
/// sorted_result.sort_by(|a, b| a.key.cmp(&b.key));
///
/// let mut sorted_expected = expected.clone();
/// sorted_expected.sort_by(|a, b| a.key.cmp(&b.key));
///
/// assert_eq!(sorted_result, sorted_expected);
/// ```
#[cfg(not(verus_only))]
#[cfg(not(verus_only))]
pub fn to_pairs<K, V>(map: &HashMap<K, V>) -> Vec<Entry<K, V>>
where
    K: Clone + std::cmp::Eq + std::hash::Hash,
    V: Clone,
{
    entries::entries(map)
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    pub fn to_pairs<K, V>(map: &HashMap<K, V>) -> (result: Vec<Entry<K, V>>)
    where
        K: Clone + std::cmp::Eq + std::hash::Hash,
        V: Clone,
        requires
            vstd::std_specs::hash::obeys_key_model::<K>(),
            vstd::std_specs::hash::builds_valid_hashers::<std::collections::hash_map::RandomState>(),
            vstd::std_specs::hash::hash_map_wf(map),
        ensures
            result.len() == map.len(),
    {
        entries::entries(map)
    }
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    #[verifier::reject_recursive_types(K)]
    #[verifier::reject_recursive_types(V)]
    #[verifier::external_type_specification]
    pub struct ExEntry<K, V>(Entry<K, V>);

    #[verifier::loop_isolation(false)]
    #[verifier::reject_recursive_types(K)]
    #[verifier::reject_recursive_types(V)]
    pub fn to_pairs<K, V>(map: &HashMap<K, V>) -> (result: Vec<Entry<K, V>>)
    where
        K: Clone + std::cmp::Eq + std::hash::Hash,
        V: Clone,
        requires
            vstd::std_specs::hash::obeys_key_model::<K>(),
            vstd::std_specs::hash::builds_valid_hashers::<std::collections::hash_map::RandomState>(),
            vstd::std_specs::hash::hash_map_wf(map),
        ensures
            result.len() == map.len(),
    {
        let mut result: Vec<Entry<K, V>> = Vec::new();
        let mut processed = 0usize;
        for (key, value) in iter: map.iter()
            invariant
                processed == iter.index(),
                iter.seq().len() == map.len(),
                processed <= map.len(),
                result.len() == processed,
        {
            assert(processed < map.len());
            result.push(Entry {
                key: key.clone(),
                value: value.clone(),
            });
            processed += 1;
        }
        assert(processed == map.len());
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entries::Entry;
    use std::collections::HashMap;

    #[test]
    fn test_to_pairs_single_entry() {
        let mut map = HashMap::new();
        map.insert("a", 1);

        let result = to_pairs(&map);
        let expected = vec![Entry { key: "a", value: 1 }];

        assert_eq!(result, expected);
    }

    #[test]
    fn test_to_pairs_multiple_entries() {
        let mut map = HashMap::new();
        map.insert("a", 1);
        map.insert("b", 2);
        map.insert("c", 3);

        let result = to_pairs(&map);
        let expected = vec![
            Entry { key: "a", value: 1 },
            Entry { key: "b", value: 2 },
            Entry { key: "c", value: 3 },
        ];

        // Since HashMap does not guarantee order, sort both vectors before comparison
        let mut sorted_result = result.clone();
        sorted_result.sort_by(|a, b| a.key.cmp(b.key));

        let mut sorted_expected = expected.clone();
        sorted_expected.sort_by(|a, b| a.key.cmp(b.key));

        assert_eq!(sorted_result, sorted_expected);
    }

    #[test]
    fn test_to_pairs_empty_map() {
        let map: HashMap<&str, i32> = HashMap::new();

        let result = to_pairs(&map);
        let expected: Vec<Entry<&str, i32>> = vec![];

        assert_eq!(result, expected);
    }

    #[test]
    fn test_to_pairs_with_integers() {
        let mut map = HashMap::new();
        map.insert(1, "one");
        map.insert(2, "two");

        let result = to_pairs(&map);
        let expected = vec![
            Entry {
                key: 1,
                value: "one",
            },
            Entry {
                key: 2,
                value: "two",
            },
        ];

        // Sort for comparison
        let mut sorted_result = result.clone();
        sorted_result.sort_by_key(|a| a.key);

        let mut sorted_expected = expected.clone();
        sorted_expected.sort_by_key(|a| a.key);

        assert_eq!(sorted_result, sorted_expected);
    }

    #[test]
    fn test_to_pairs_with_complex_values() {
        let mut map = HashMap::new();
        map.insert("a", vec![1, 2, 3]);
        map.insert("b", vec![4, 5]);
        map.insert("c", vec![6]);

        let result = to_pairs(&map);
        let expected = vec![
            Entry {
                key: "a",
                value: vec![1, 2, 3],
            },
            Entry {
                key: "b",
                value: vec![4, 5],
            },
            Entry {
                key: "c",
                value: vec![6],
            },
        ];

        // Since HashMap does not guarantee order, sort before comparison
        let mut sorted_result = result.clone();
        sorted_result.sort_by(|a, b| a.key.cmp(b.key));

        let mut sorted_expected = expected.clone();
        sorted_expected.sort_by(|a, b| a.key.cmp(b.key));

        assert_eq!(sorted_result, sorted_expected);
    }
}
