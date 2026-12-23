use std::collections::HashMap;

/// Transforms map values, preserving keys.
/// The callback receives `(value, key)`.
///
/// # Arguments
/// * `map` - Map to transform.
/// * `iteratee` - Function returning a value for `(value, key)`.
///
/// # Returns
/// * `HashMap<K, R>` - The transformed map.
///
/// # Examples
/// ```
/// use lowdash::map_values;
/// use std::collections::HashMap;
///
/// let mut map = HashMap::new();
/// map.insert("a", 1);
/// map.insert("b", 2);
///
/// let transformed = map_values(&map, |&v, _k| v * 10);
/// assert_eq!(transformed.get("a"), Some(&10));
/// assert_eq!(transformed.get("b"), Some(&20));
/// ```
#[cfg(not(verus_only))]
pub fn map_values<K, V, R, F>(map: &HashMap<K, V>, iteratee: F) -> HashMap<K, R>
where
    K: Eq + std::hash::Hash + Clone,
    F: Fn(&V, &K) -> R,
{
    let mut result = HashMap::with_capacity(map.len());
    for (k, v) in map {
        let new_value = iteratee(v, k);
        result.insert(k.clone(), new_value);
    }
    result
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
    pub fn map_values<K, V, R, F>(map: &HashMap<K, V>, iteratee: F) -> (result: HashMap<K, R>)
    where
        K: Eq + std::hash::Hash + Clone,
        F: Fn(&V, &K) -> R,
        requires
            vstd::std_specs::hash::obeys_key_model::<K>(),
            vstd::std_specs::hash::builds_valid_hashers::<std::collections::hash_map::RandomState>(),
            vstd::std_specs::hash::hash_map_wf(map),
            forall|value: &V, key: &K| call_requires(iteratee, (value, key)),
        ensures
            result.len() <= map.len(),
    {
        let mut result: HashMap<K, R> = HashMap::new();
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
                result.len() <= processed,
        {
            assert(processed < map.len());
            assert(call_requires(iteratee, (value, key)));
            let new_value = iteratee(value, key);
            insert_at_most_one(&mut result, key.clone(), new_value);
            processed += 1;
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_map_values() {
        let mut map = HashMap::new();
        map.insert("a", 1);
        map.insert("b", 2);
        let transformed = map_values(&map, |&v, _k| v * 10);
        assert_eq!(transformed.get("a"), Some(&10));
        assert_eq!(transformed.get("b"), Some(&20));
    }

    #[test]
    fn test_map_values_empty() {
        let map: HashMap<&str, i32> = HashMap::new();
        let transformed = map_values(&map, |&v, _k| v * 10);
        assert!(transformed.is_empty());
    }

    #[test]
    fn test_map_values_with_keys() {
        let mut map = HashMap::new();
        map.insert("x", 5);
        map.insert("y", 10);
        let transformed = map_values(&map, |&v, k| if k == &"x" { v + 1 } else { v * 2 });
        assert_eq!(transformed.get("x"), Some(&6));
        assert_eq!(transformed.get("y"), Some(&20));
    }
}
