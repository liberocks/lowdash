use crate::entries::Entry;
use std::collections::HashMap;

/// Builds a `HashMap` from entries. Later entries overwrite earlier values
/// for duplicate keys.
///
/// # Arguments
/// * `entries` - Entries to insert in order.
///
/// # Returns
/// * `HashMap<K, V>` - The resulting map.
///
/// # Examples
/// ```rust
/// use lowdash::{Entry, from_entries};
/// use std::collections::HashMap;
///
/// let entries = vec![
///     Entry { key: "a", value: 1 },
///     Entry { key: "b", value: 2 },
/// ];
///
/// let result = from_entries(&entries);
/// let mut expected = HashMap::new();
/// expected.insert("a", 1);
/// expected.insert("b", 2);
///
/// assert_eq!(result.len(), expected.len());
/// for (key, value) in &expected {
///    assert_eq!(result.get(key), Some(value));
/// }
/// ```
#[cfg(not(verus_only))]
pub fn from_entries<K, V>(entries: &[Entry<K, V>]) -> HashMap<K, V>
where
    K: Clone + std::cmp::Eq + std::hash::Hash,
    V: Clone,
{
    let mut map = HashMap::with_capacity(entries.len());
    for entry in entries {
        map.insert(entry.key.clone(), entry.value.clone());
    }
    map
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    #[verifier::reject_recursive_types(K)]
    #[verifier::reject_recursive_types(V)]
    #[verifier::external_type_specification]
    pub struct ExEntry<K, V>(Entry<K, V>);

    fn insert_at_most_one<K, V>(map: &mut HashMap<K, V>, key: K, value: V)
    where
        K: std::cmp::Eq + std::hash::Hash,
        requires
            vstd::std_specs::hash::obeys_key_model::<K>(),
            vstd::std_specs::hash::builds_valid_hashers::<std::collections::hash_map::RandomState>(),
            vstd::std_specs::hash::hash_map_inv(map),
        ensures
            vstd::std_specs::hash::hash_map_inv(final(map)),
            final(map).len() <= old(map).len() + 1,
    {
        let _previous = map.insert(key, value);
        proof {
            broadcast use vstd::std_specs::hash::group_hash_axioms;
            broadcast use vstd::map::group_map_lemmas;
            broadcast use vstd::set::group_set_lemmas;
            reveal(vstd::std_specs::hash::hash_map_insert_ensures);
            assert forall|inserted_key: K, inserted_value: V|
                old(map)@.insert(inserted_key, inserted_value).len() <= old(map)@.len() + 1 by {
                vstd::map::lemma_map_insert_domain(old(map)@, inserted_key, inserted_value);
                vstd::set::lemma_set_insert_len(old(map)@.dom(), inserted_key);
            }
            assert(final(map)@.len() <= old(map)@.len() + 1);
            assert(final(map).len() <= old(map).len() + 1);
        }
    }

    #[verifier::loop_isolation(false)]
    pub fn from_entries<K, V>(entries: &[Entry<K, V>]) -> (result: HashMap<K, V>)
    where
        K: Clone + std::cmp::Eq + std::hash::Hash,
        V: Clone,
        requires
            vstd::std_specs::hash::obeys_key_model::<K>(),
            vstd::std_specs::hash::builds_valid_hashers::<std::collections::hash_map::RandomState>(),
        ensures
            result.len() <= entries.len(),
    {
        let mut result: HashMap<K, V> = HashMap::with_capacity(entries.len());
        proof {
            reveal(vstd::std_specs::hash::hash_map_inv);
            broadcast use vstd::std_specs::hash::group_hash_axioms;
            broadcast use vstd::map::group_map_lemmas;
            assert(vstd::std_specs::hash::hash_map_inv(&result));
        }
        let mut processed = 0usize;
        while processed < entries.len()
            invariant
                vstd::std_specs::hash::hash_map_inv(&result),
                processed <= entries.len(),
                result.len() <= processed,
            decreases entries.len() - processed,
        {
            assert(processed < entries.len());
            let entry = &entries[processed];
            insert_at_most_one(&mut result, entry.key.clone(), entry.value.clone());
            assert(result.len() <= processed + 1);
            processed += 1;
        }

        assert(processed == entries.len());
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entries::Entry;

    #[test]
    fn test_from_entries_single_entry() {
        let entries = vec![Entry { key: "a", value: 1 }];
        let result = from_entries(&entries);
        let mut expected = HashMap::new();
        expected.insert("a", 1);
        assert_eq!(result.len(), expected.len());
        for (key, value) in &expected {
            assert_eq!(result.get(key), Some(value));
        }

        assert_eq!(result, expected);
    }

    #[test]
    fn test_from_entries_multiple_entries() {
        let entries = vec![
            Entry { key: "a", value: 1 },
            Entry { key: "b", value: 2 },
            Entry { key: "c", value: 3 },
        ];
        let result = from_entries(&entries);
        let mut expected = HashMap::new();
        expected.insert("a", 1);
        expected.insert("b", 2);
        expected.insert("c", 3);

        assert_eq!(result, expected);
    }

    #[test]
    fn test_from_entries_empty_entries() {
        let entries: Vec<Entry<&str, i32>> = vec![];
        let result = from_entries(&entries);
        let expected: HashMap<&str, i32> = HashMap::new();

        assert_eq!(result, expected);
    }

    #[test]
    fn test_from_entries_with_integers() {
        let entries = vec![
            Entry {
                key: 1,
                value: "one",
            },
            Entry {
                key: 2,
                value: "two",
            },
        ];
        let result = from_entries(&entries);
        let mut expected = HashMap::new();
        expected.insert(1, "one");
        expected.insert(2, "two");

        assert_eq!(result, expected);
    }

    #[test]
    fn test_from_entries_with_complex_values() {
        let entries = vec![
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
        let result = from_entries(&entries);
        let mut expected: HashMap<&str, Vec<i32>> = HashMap::new();
        expected.insert("a", vec![1, 2, 3]);
        expected.insert("b", vec![4, 5]);
        expected.insert("c", vec![6]);

        assert_eq!(result, expected);
    }

    #[test]
    fn test_from_entries_with_duplicate_keys() {
        let entries = vec![
            Entry { key: "a", value: 1 },
            Entry { key: "b", value: 2 },
            Entry { key: "a", value: 3 }, // Duplicate key "a"
        ];
        let result = from_entries(&entries);
        let mut expected = HashMap::new();
        expected.insert("a", 3); // Expect the last value for key "a"
        expected.insert("b", 2);

        assert_eq!(result, expected);
    }
}
