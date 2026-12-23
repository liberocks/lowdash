use std::collections::HashMap;

/// Swaps keys and values in a map.
/// If values repeat, later HashMap iteration overwrites earlier keys; iteration
/// order is unspecified.
///
/// # Arguments
/// * `input` - Map to invert.
///
/// # Returns
/// * `HashMap<V, K>` - The inverted map.
///
/// # Examples
/// ```rust
/// use lowdash::{invert, Entry};
/// use std::collections::HashMap;
///
/// let mut map = HashMap::new();
/// map.insert("a", 1);
/// map.insert("b", 2);
/// map.insert("c", 3);
///
/// let result = invert(&map);
/// let mut expected = HashMap::new();
/// expected.insert(1, "a");
/// expected.insert(2, "b");
/// expected.insert(3, "c");
///
/// assert_eq!(result.len(), expected.len());
/// for (key, value) in &expected {
///    assert_eq!(result.get(key), Some(value));
/// }
/// ```
#[cfg(not(verus_only))]
pub fn invert<K, V>(input: &HashMap<K, V>) -> HashMap<V, K>
where
    K: Clone + std::cmp::Eq + std::hash::Hash,
    V: Clone + std::cmp::Eq + std::hash::Hash,
{
    let mut inverted = HashMap::with_capacity(input.len());
    for (k, v) in input {
        inverted.insert(v.clone(), k.clone());
    }
    inverted
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    fn insert_at_most_one<K, V>(map: &mut HashMap<K, V>, key: K, value: V)
    where
        K: Eq + std::hash::Hash,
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
    pub fn invert<K, V>(input: &HashMap<K, V>) -> (result: HashMap<V, K>)
    where
        K: Clone + std::cmp::Eq + std::hash::Hash,
        V: Clone + std::cmp::Eq + std::hash::Hash,
        requires
            vstd::std_specs::hash::obeys_key_model::<K>(),
            vstd::std_specs::hash::obeys_key_model::<V>(),
            vstd::std_specs::hash::builds_valid_hashers::<std::collections::hash_map::RandomState>(),
            vstd::std_specs::hash::hash_map_wf(input),
        ensures
            result.len() <= input.len(),
    {
        let mut result: HashMap<V, K> = HashMap::new();
        proof {
            reveal(vstd::std_specs::hash::hash_map_inv);
            broadcast use vstd::std_specs::hash::group_hash_axioms;
            broadcast use vstd::map::group_map_lemmas;
            assert(vstd::std_specs::hash::hash_map_inv(&result));
        }
        let mut processed = 0usize;
        for (key, value) in iter: input.iter()
            invariant
                vstd::std_specs::hash::hash_map_inv(&result),
                processed == iter.index(),
                result.len() <= processed,
        {
            assert(processed < input.len());
            insert_at_most_one(&mut result, value.clone(), key.clone());
            processed += 1;
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_invert_single_entry() {
        let mut map = HashMap::new();
        map.insert("a", 1);

        let result = invert(&map);
        let mut expected = HashMap::new();
        expected.insert(1, "a");

        assert_eq!(result.len(), expected.len());
        for (key, value) in &expected {
            assert_eq!(result.get(key), Some(value));
        }
    }

    #[test]
    fn test_invert_multiple_entries() {
        let mut map = HashMap::new();
        map.insert("a", 1);
        map.insert("b", 2);
        map.insert("c", 3);

        let result = invert(&map);
        let mut expected = HashMap::new();
        expected.insert(1, "a");
        expected.insert(2, "b");
        expected.insert(3, "c");

        assert_eq!(result.len(), expected.len());
        for (key, value) in &expected {
            assert_eq!(result.get(key), Some(value));
        }
    }

    #[test]
    fn test_invert_empty_map() {
        let map: HashMap<&str, i32> = HashMap::new();

        let result = invert(&map);
        assert!(result.is_empty());
    }

    #[test]
    fn test_invert_with_integers() {
        let mut map = HashMap::new();
        map.insert(1, "one");
        map.insert(2, "two");

        let result = invert(&map);
        let mut expected = HashMap::new();
        expected.insert("one", 1);
        expected.insert("two", 2);

        assert_eq!(result.len(), expected.len());
        for (key, value) in &expected {
            assert_eq!(result.get(key), Some(value));
        }
    }

    #[test]
    fn test_invert_with_complex_values() {
        let mut map = HashMap::new();
        map.insert("a", vec![1, 2, 3]);
        map.insert("b", vec![4, 5]);
        map.insert("c", vec![6]);

        let result = invert(&map);
        let mut expected: HashMap<Vec<i32>, &str> = HashMap::new();
        expected.insert(vec![1, 2, 3], "a");
        expected.insert(vec![4, 5], "b");
        expected.insert(vec![6], "c");

        assert_eq!(result.len(), expected.len());
        for (key, value) in &expected {
            assert_eq!(result.get(key), Some(value));
        }
    }
}
