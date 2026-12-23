/// Omits entries whose values occur in `values`.
///
/// # Arguments
/// * `map` - Map to filter.
/// * `values` - Values to omit.
///
/// # Returns
/// * `HashMap<K, V>` - The entries not omitted.
///
/// # Examples
/// ```rust
/// use lowdash::omit_by_values;
/// use std::collections::HashMap;
///
/// let mut map = HashMap::new();
/// map.insert("a", 1);
/// map.insert("b", 2);
/// map.insert("c", 3);
///
/// let values = vec![2, 4];
/// let result = omit_by_values(&map, &values);
/// assert_eq!(result.len(), 2);
/// assert!(result.contains_key("a"));
/// assert!(result.contains_key("c"));
/// assert!(!result.contains_key("b"));
/// ```
use std::collections::{HashMap, HashSet};
use std::hash::Hash;

#[cfg(not(verus_only))]
pub fn omit_by_values<K, V>(map: &HashMap<K, V>, values: &[V]) -> HashMap<K, V>
where
    K: Eq + Hash + Clone,
    V: Eq + Hash + Clone,
{
    let value_set: HashSet<V> = values.iter().cloned().collect();
    let mut result = HashMap::with_capacity(map.len());
    for (k, v) in map.iter() {
        if !value_set.contains(value) {
            result.insert(k.clone(), v.clone());
        }
    }
    result
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    fn insert_set_preserving_inv<V>(
        set: &mut std::collections::HashSet<V>,
        value: V,
    )
    where
        V: std::cmp::Eq + std::hash::Hash,
        requires
            vstd::std_specs::hash::obeys_key_model::<V>(),
            vstd::std_specs::hash::builds_valid_hashers::<std::collections::hash_map::RandomState>(),
            vstd::std_specs::hash::hash_set_inv(set),
        ensures
            vstd::std_specs::hash::hash_set_inv(final(set)),
    {
        let _inserted = set.insert(value);
        proof {
            broadcast use vstd::std_specs::hash::group_hash_axioms;
            reveal(vstd::std_specs::hash::hash_set_insert_ensures);
            assert(vstd::std_specs::hash::hash_set_inv(final(set)));
        }
    }

    fn insert_map_at_most_one<K, V>(
        map: &mut std::collections::HashMap<K, V>,
        key: K,
        value: V,
    )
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
    #[verifier::reject_recursive_types(K)]
    #[verifier::reject_recursive_types(V)]
    pub fn omit_by_values<K, V>(
        map: &std::collections::HashMap<K, V>,
        values: &[V],
    ) -> (result: std::collections::HashMap<K, V>)
    where
        K: std::cmp::Eq + std::hash::Hash + Clone,
        V: std::cmp::Eq + std::hash::Hash + Clone,
        requires
            vstd::std_specs::hash::obeys_key_model::<K>(),
            vstd::std_specs::hash::obeys_key_model::<V>(),
            vstd::std_specs::hash::builds_valid_hashers::<std::collections::hash_map::RandomState>(),
            vstd::std_specs::hash::borrowed_key_hashing_matches::<V, V>(),
            vstd::std_specs::hash::hash_map_wf(map),
        ensures
            result.len() <= map.len(),
    {
        let mut value_set: std::collections::HashSet<V> = std::collections::HashSet::new();
        proof {
            reveal(vstd::std_specs::hash::hash_set_inv);
            assert(vstd::std_specs::hash::hash_set_inv(&value_set));
        }

        let mut value_index = 0usize;
        for value in iter: values.iter()
            invariant
                vstd::std_specs::hash::hash_set_inv(&value_set),
                value_index == iter.index(),
                iter.seq().len() == values.len(),
                value_index <= values.len(),
        {
            insert_set_preserving_inv(&mut value_set, value.clone());
            value_index += 1;
        }

        let mut result: std::collections::HashMap<K, V> = std::collections::HashMap::new();
        proof {
            reveal(vstd::std_specs::hash::hash_map_inv);
            broadcast use vstd::std_specs::hash::group_hash_axioms;
            assert(vstd::std_specs::hash::hash_map_inv(&result));
        }

        let mut processed = 0usize;
        for (key, value) in iter: map.iter()
            invariant
                vstd::std_specs::hash::hash_map_inv(&result),
                vstd::std_specs::hash::hash_set_inv(&value_set),
                processed == iter.index(),
                iter.seq().len() == map.len(),
                processed <= map.len(),
                result.len() as nat <= processed as nat,
        {
            assert(processed < map.len());
            if !value_set.contains(value) {
                insert_map_at_most_one(&mut result, key.clone(), value.clone());
            }
            assert(result.len() as nat <= processed as nat + 1);
            processed += 1;
        }

        assert(processed == map.len());
        assert(result.len() <= map.len());
        result
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_omit_by_values_existing_values() {
        let mut map = HashMap::new();
        map.insert("a", 1);
        map.insert("b", 2);
        map.insert("c", 3);

        let values = vec![2, 4];
        let result = omit_by_values(&map, &values);
        assert_eq!(result.len(), 2);
        assert!(result.contains_key("a"));
        assert!(result.contains_key("c"));
        assert!(!result.contains_key("b"));
    }

    #[test]
    fn test_omit_by_values_some_missing_values() {
        let mut map = HashMap::new();
        map.insert("a", 1);
        map.insert("b", 2);

        let values = vec![1, 3];
        let result = omit_by_values(&map, &values);
        assert_eq!(result.len(), 1);
        assert!(!result.contains_key("a"));
        assert!(result.contains_key("b"));
    }

    #[test]
    fn test_omit_by_values_all_missing_values() {
        let mut map = HashMap::new();
        map.insert("a", 1);
        map.insert("b", 2);

        let values = vec![3, 4];
        let result = omit_by_values(&map, &values);
        assert_eq!(result.len(), 2);
        assert!(result.contains_key("a"));
        assert!(result.contains_key("b"));
    }

    #[test]
    fn test_omit_by_values_empty_values() {
        let mut map = HashMap::new();
        map.insert("a", 1);
        map.insert("b", 2);

        let values: Vec<i32> = vec![];
        let result = omit_by_values(&map, &values);
        assert_eq!(result.len(), 2);
        assert!(result.contains_key("a"));
        assert!(result.contains_key("b"));
    }

    #[test]
    fn test_omit_by_values_empty_map() {
        let map: HashMap<&str, i32> = HashMap::new();
        let values = vec![1, 2];
        let result = omit_by_values(&map, &values);
        assert_eq!(result.len(), 0);
    }

    #[test]
    fn test_omit_by_values_with_strings() {
        let mut map = HashMap::new();
        map.insert("apple", "red");
        map.insert("banana", "yellow");
        map.insert("grape", "purple");

        let values = vec!["yellow", "blue"];
        let result = omit_by_values(&map, &values);
        assert_eq!(result.len(), 2);
        assert!(result.contains_key("apple"));
        assert!(result.contains_key("grape"));
        assert!(!result.contains_key("banana"));
    }

    #[test]
    fn test_omit_by_values_with_mixed_types() {
        let mut map = HashMap::new();
        map.insert(1, "one");
        map.insert(2, "two");
        map.insert(3, "three");

        let values = vec!["one", "three", "four"];
        let result = omit_by_values(&map, &values);
        assert_eq!(result.len(), 1);
        assert!(!result.contains_key(&1));
        assert!(result.contains_key(&2));
        assert!(!result.contains_key(&3));
    }
}
