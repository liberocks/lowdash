/// Omits entries for which `predicate(key, value)` is `true`.
///
/// # Arguments
/// * `map` - Map to filter.
/// * `predicate` - Function called as `(key, value)`.
///
/// # Returns
/// * `HashMap<K, V>` - The entries not omitted.
///
/// # Examples
/// ```rust
/// use lowdash::omit_by;
/// use std::collections::HashMap;
///
/// let mut map = HashMap::new();
/// map.insert("a", 1);
/// map.insert("b", 2);
/// map.insert("c", 3);
///
/// // Omit entries where the value is greater than 1
/// let result = omit_by(&map, |_, v| *v > 1);
/// assert_eq!(result.len(), 1);
/// assert!(result.contains_key("a"));
/// assert!(!result.contains_key("b"));
/// assert!(!result.contains_key("c"));
/// ```
#[cfg(not(verus_only))]
pub fn omit_by<K, V, F>(
    map: &std::collections::HashMap<K, V>,
    predicate: F,
) -> std::collections::HashMap<K, V>
where
    K: std::cmp::Eq + std::hash::Hash + Clone,
    V: Clone,
    F: Fn(&K, &V) -> bool,
{
    let mut result = std::collections::HashMap::with_capacity(map.len());
    for (k, v) in map.iter() {
        if !predicate(k, v) {
            result.insert(k.clone(), v.clone());
        }
    }
    result
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    fn insert_at_most_one<K, V>(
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
    pub fn omit_by<K, V, F>(
        map: &std::collections::HashMap<K, V>,
        predicate: F,
    ) -> (result: std::collections::HashMap<K, V>)
    where
        K: std::cmp::Eq + std::hash::Hash + Clone,
        V: Clone,
        F: Fn(&K, &V) -> bool,
        requires
            vstd::std_specs::hash::obeys_key_model::<K>(),
            vstd::std_specs::hash::builds_valid_hashers::<std::collections::hash_map::RandomState>(),
            vstd::std_specs::hash::hash_map_wf(map),
            forall|key: &K, value: &V| call_requires(predicate, (key, value)),
        ensures
            result.len() <= map.len(),
    {
        let mut result: std::collections::HashMap<K, V> =
            std::collections::HashMap::with_capacity(map.len());
        proof {
            reveal(vstd::std_specs::hash::hash_map_inv);
            broadcast use vstd::std_specs::hash::group_hash_axioms;
            broadcast use vstd::map::group_map_lemmas;
            assert(vstd::std_specs::hash::hash_map_inv(&result));
        }
        let mut processed = 0usize;
        for (key, value) in iter: map.iter()
            invariant
                vstd::std_specs::hash::hash_map_inv(&result),
                processed == iter.index(),
                iter.seq().len() == map.len(),
                processed <= map.len(),
                result.len() <= processed,
        {
            assert(processed < map.len());
            assert(call_requires(predicate, (key, value)));
            if !predicate(key, value) {
                insert_at_most_one(&mut result, key.clone(), value.clone());
            }
            assert(result.len() <= processed + 1);
            processed += 1;
        }

        assert(processed == map.len());
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_omit_by_some_predicates() {
        let mut map = HashMap::new();
        map.insert("a", 1);
        map.insert("b", 2);
        map.insert("c", 3);

        // Omit entries where the value is greater than 1
        let result = omit_by(&map, |_, v| *v > 1);
        assert_eq!(result.len(), 1);
        assert!(result.contains_key("a"));
        assert!(!result.contains_key("b"));
        assert!(!result.contains_key("c"));
    }

    #[test]
    fn test_omit_by_all_predicates_true() {
        let mut map = HashMap::new();
        map.insert("a", 1);
        map.insert("b", 2);

        // Omit all entries
        let result = omit_by(&map, |_, _| true);
        assert_eq!(result.len(), 0);
    }

    #[test]
    fn test_omit_by_all_predicates_false() {
        let mut map = HashMap::new();
        map.insert("a", 1);
        map.insert("b", 2);

        // Omit no entries
        let result = omit_by(&map, |_, _| false);
        assert_eq!(result.len(), 2);
        assert!(result.contains_key("a"));
        assert!(result.contains_key("b"));
    }

    #[test]
    fn test_omit_by_empty_map() {
        let map: HashMap<&str, i32> = HashMap::new();
        let result = omit_by(&map, |_, _| true);
        assert_eq!(result.len(), 0);
    }

    #[test]
    fn test_omit_by_with_strings() {
        let mut map = HashMap::new();
        map.insert("apple", "red");
        map.insert("banana", "yellow");
        map.insert("grape", "purple");

        // Omit entries where the value starts with 'y'
        let result = omit_by(&map, |_, v| v.starts_with('y'));
        assert_eq!(result.len(), 2);
        assert!(result.contains_key("apple"));
        assert!(!result.contains_key("banana"));
        assert!(result.contains_key("grape"));
    }

    #[test]
    fn test_omit_by_with_mixed_types() {
        let mut map = HashMap::new();
        map.insert(1, "one");
        map.insert(2, "two");
        map.insert(3, "three");

        // Omit entries where the key is even
        let result = omit_by(&map, |k, _| *k % 2 == 0);
        assert_eq!(result.len(), 2);
        assert!(result.contains_key(&1));
        assert!(!result.contains_key(&2));
        assert!(result.contains_key(&3));
    }

    #[test]
    fn test_omit_by_with_complex_predicate() {
        let mut map = HashMap::new();
        map.insert("a", vec![1, 2, 3]);
        map.insert("b", vec![4, 5]);
        map.insert("c", vec![6]);

        // Omit entries where the vector length is less than 3
        let result = omit_by(&map, |_, v| v.len() < 3);
        assert_eq!(result.len(), 1);
        assert!(result.contains_key("a"));
        assert!(!result.contains_key("b"));
        assert!(!result.contains_key("c"));
    }
}
