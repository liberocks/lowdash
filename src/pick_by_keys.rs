/// Keeps entries whose keys occur in `keys`.
///
/// # Arguments
/// * `map` - Map to filter.
/// * `keys` - Keys to select.
///
/// # Returns
/// * `HashMap<K, V>` - The selected entries.
///
/// # Examples
/// ```rust
/// use lowdash::pick_by_keys;
/// use std::collections::HashMap;
///
/// let mut map = HashMap::new();
/// map.insert("a", 1);
/// map.insert("b", 2);
/// map.insert("c", 3);
///
/// let keys = vec!["a", "c", "d"];
/// let result = pick_by_keys(&map, &keys);
/// assert_eq!(result.len(), 2);
/// assert!(result.contains_key("a"));
/// assert!(result.contains_key("c"));
/// ```
#[cfg(not(verus_only))]
pub fn pick_by_keys<K, V>(
    map: &std::collections::HashMap<K, V>,
    keys: &[K],
) -> std::collections::HashMap<K, V>
where
    K: std::cmp::Eq + std::hash::Hash + Clone,
    V: Clone,
{
    let mut result = std::collections::HashMap::with_capacity(keys.len().min(map.len()));
    for key in keys {
        if let Some(value) = map.get(key) {
            result.insert(key.clone(), value.clone());
        }
    }
    result
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    fn insert_at_most_one<K, V>(
        result: &mut std::collections::HashMap<K, V>,
        key: K,
        value: V,
    )
    where
        K: std::cmp::Eq + std::hash::Hash,
        requires
            vstd::std_specs::hash::obeys_key_model::<K>(),
            vstd::std_specs::hash::builds_valid_hashers::<std::collections::hash_map::RandomState>(),
            vstd::std_specs::hash::hash_map_inv(result),
        ensures
            vstd::std_specs::hash::hash_map_inv(final(result)),
            final(result).len() <= old(result).len() + 1,
    {
        let _previous = result.insert(key, value);
        proof {
            broadcast use vstd::std_specs::hash::group_hash_axioms;
            broadcast use vstd::map::group_map_lemmas;
            broadcast use vstd::set::group_set_lemmas;
            reveal(vstd::std_specs::hash::hash_map_insert_ensures);
            assert forall|inserted_key: K, inserted_value: V|
                old(result)@.insert(inserted_key, inserted_value).len() <= old(result)@.len() + 1 by {
                vstd::map::lemma_map_insert_domain(old(result)@, inserted_key, inserted_value);
                vstd::set::lemma_set_insert_len(old(result)@.dom(), inserted_key);
            }
            assert(final(result)@.len() <= old(result)@.len() + 1);
            assert(final(result).len() <= old(result).len() + 1);
        }
    }

    #[verifier::loop_isolation(false)]
    #[verifier::reject_recursive_types(K)]
    #[verifier::reject_recursive_types(V)]
    pub fn pick_by_keys<K, V>(
        map: &std::collections::HashMap<K, V>,
        keys: &[K],
    ) -> (result: std::collections::HashMap<K, V>)
    where
        K: std::cmp::Eq + std::hash::Hash + Clone,
        V: Clone,
        requires
            vstd::std_specs::hash::obeys_key_model::<K>(),
            vstd::std_specs::hash::builds_valid_hashers::<std::collections::hash_map::RandomState>(),
            vstd::std_specs::hash::hash_map_wf(map),
        ensures
            result.len() <= map.len(),
    {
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
                processed == iter.index(),
                iter.seq().len() == map.len(),
                processed <= map.len(),
                result.len() as nat <= processed as nat,
        {
            let mut key_index = 0usize;
            let mut found = false;
            while key_index < keys.len()
                invariant
                    key_index <= keys.len(),
                decreases keys.len() - key_index,
            {
                if &keys[key_index] == key {
                    found = true;
                    break;
                }
                key_index += 1;
            }

            if found {
                insert_at_most_one(&mut result, key.clone(), value.clone());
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
    fn test_pick_by_keys_existing_keys() {
        let mut map = HashMap::new();
        map.insert("a", 1);
        map.insert("b", 2);
        map.insert("c", 3);

        let keys = vec!["a", "c"];
        let result = pick_by_keys(&map, &keys);
        assert_eq!(result.len(), 2);
        assert!(result.contains_key("a"));
        assert!(result.contains_key("c"));
    }

    #[test]
    fn test_pick_by_keys_some_missing_keys() {
        let mut map = HashMap::new();
        map.insert("a", 1);
        map.insert("b", 2);

        let keys = vec!["a", "c"];
        let result = pick_by_keys(&map, &keys);
        assert_eq!(result.len(), 1);
        assert!(result.contains_key("a"));
        assert!(!result.contains_key("c"));
    }

    #[test]
    fn test_pick_by_keys_all_missing_keys() {
        let mut map = HashMap::new();
        map.insert("a", 1);
        map.insert("b", 2);

        let keys = vec!["c", "d"];
        let result = pick_by_keys(&map, &keys);
        assert_eq!(result.len(), 0);
    }

    #[test]
    fn test_pick_by_keys_empty_keys() {
        let mut map = HashMap::new();
        map.insert("a", 1);
        map.insert("b", 2);

        let keys: Vec<&str> = vec![];
        let result = pick_by_keys(&map, &keys);
        assert_eq!(result.len(), 0);
    }

    #[test]
    fn test_pick_by_keys_empty_map() {
        let map: HashMap<&str, i32> = HashMap::new();
        let keys = vec!["a", "b"];
        let result = pick_by_keys(&map, &keys);
        assert_eq!(result.len(), 0);
    }

    #[test]
    fn test_pick_by_keys_with_integers() {
        let mut map = HashMap::new();
        map.insert(1, "one");
        map.insert(2, "two");
        map.insert(3, "three");

        let keys = vec![1, 3, 4];
        let result = pick_by_keys(&map, &keys);
        assert_eq!(result.len(), 2);
        assert!(result.contains_key(&1));
        assert!(result.contains_key(&3));
        assert!(!result.contains_key(&4));
    }

    #[test]
    fn test_pick_by_keys_with_mixed_types() {
        let mut map = HashMap::new();
        map.insert("a", "one");
        map.insert("b", "two");
        map.insert("c", "three");

        let keys = vec!["a", "b"];
        let result = pick_by_keys(&map, &keys);
        assert_eq!(result.len(), 2);
        assert!(result.contains_key("a"));
        assert!(result.contains_key("b"));
    }
}
