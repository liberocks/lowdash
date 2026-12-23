use std::collections::HashMap;

/// Merges maps into one. Later maps overwrite earlier values for duplicate keys.
///
/// # Arguments
/// * `maps` - Maps to merge, in overwrite order.
///
/// # Returns
/// * `HashMap<K, V>` - The merged map.
///
/// # Examples
/// ```
/// use lowdash::assign;
/// use std::collections::HashMap;
///
/// let mut map1 = HashMap::new();
/// map1.insert("a", 1);
/// let mut map2 = HashMap::new();
/// map2.insert("b", 2);
///
/// let merged = assign(&[map1, map2]);
/// assert_eq!(merged.get("a"), Some(&1));
/// assert_eq!(merged.get("b"), Some(&2));
/// ```
#[cfg(not(verus_only))]
pub fn assign<K, V>(maps: &[HashMap<K, V>]) -> HashMap<K, V>
where
    K: Eq + std::hash::Hash + Clone,
    V: Clone,
{
    let mut out = HashMap::new();
    for map in maps {
        for (k, v) in map {
            out.insert(k.clone(), v.clone());
        }
    }
    out
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    pub open spec fn total_map_entries<K, V>(
        maps: Seq<HashMap<K, V>>,
    ) -> nat
    where
        K: Eq + std::hash::Hash,
        decreases maps.len(),
    {
        if maps.len() == 0 {
            0
        } else {
            let last_index = maps.len() as int - 1;
            total_map_entries(maps.subrange(0, last_index))
                + maps[last_index].len() as nat
        }
    }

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
    pub fn assign<K, V>(maps: &[HashMap<K, V>]) -> (result: HashMap<K, V>)
    where
        K: Eq + std::hash::Hash + Clone,
        V: Clone,
        requires
            vstd::std_specs::hash::obeys_key_model::<K>(),
            vstd::std_specs::hash::builds_valid_hashers::<std::collections::hash_map::RandomState>(),
            forall|i: int|
                0 <= i && i < maps@.len() ==> vstd::std_specs::hash::hash_map_wf(&maps@[i]),
        ensures
            result.len() as nat <= total_map_entries(maps@),
    {
        let mut result: HashMap<K, V> = HashMap::new();
        proof {
            reveal(vstd::std_specs::hash::hash_map_inv);
            broadcast use vstd::std_specs::hash::group_hash_axioms;
            broadcast use vstd::map::group_map_lemmas;
            assert(vstd::std_specs::hash::hash_map_inv(&result));
        }
        let mut map_index = 0usize;
        while map_index < maps.len()
            invariant
                vstd::std_specs::hash::hash_map_inv(&result),
                map_index <= maps.len(),
                result.len() as nat <= total_map_entries(maps@.take(map_index as int)),
            decreases maps.len() - map_index,
        {
            assert(map_index < maps.len());
            let map = &maps[map_index];
            let previous_result_len = result.len();
            let mut processed = 0usize;
            for (key, value) in iter: map.iter()
                invariant
                    vstd::std_specs::hash::hash_map_inv(&result),
                    processed == iter.index(),
                    iter.seq().len() == map.len(),
                    processed <= map.len(),
                    result.len() as nat <= previous_result_len as nat + processed as nat,
            {
                assert(processed < map.len());
                insert_at_most_one(&mut result, key.clone(), value.clone());
                assert(result.len() as nat
                    <= previous_result_len as nat + processed as nat + 1);
                processed += 1;
            }

            assert(processed == map.len());
            assert(result.len() as nat
                <= previous_result_len as nat + map.len() as nat);
            assert(map.len() == maps@[map_index as int].len());
            proof {
                let previous_prefix = maps@.take(map_index as int);
                let current_prefix = maps@.take(map_index as int + 1);
                assert(current_prefix.len() == map_index as nat + 1);
                assert(current_prefix.len() as int - 1 == map_index as int);
                assert(current_prefix.subrange(0, map_index as int) == previous_prefix);
                assert(current_prefix[map_index as int].len() == map.len());
                reveal(total_map_entries);
                assert(total_map_entries(current_prefix)
                    == total_map_entries(current_prefix.subrange(0, map_index as int))
                        + current_prefix[map_index as int].len() as nat);
                assert(total_map_entries(current_prefix)
                    == total_map_entries(previous_prefix) + map.len() as nat);
            }
            assert(result.len() as nat
                <= total_map_entries(maps@.take(map_index as int + 1)));
            map_index += 1;
        }

        assert(map_index == maps.len());
        assert(maps@.take(map_index as int) == maps@);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_assign() {
        let mut map1 = HashMap::new();
        map1.insert("a", 1);
        let mut map2 = HashMap::new();
        map2.insert("b", 2);
        // Updated function call to pass a slice of maps
        let merged = assign(&[map1, map2]);
        assert_eq!(merged.get("a"), Some(&1));
        assert_eq!(merged.get("b"), Some(&2));
    }

    #[test]
    fn test_assign_overlapping_keys() {
        let mut map1 = HashMap::new();
        map1.insert("a", 1);
        let mut map2 = HashMap::new();
        map2.insert("a", 2);
        // Updated function call to pass a slice of maps
        let merged = assign(&[map1, map2]);
        assert_eq!(merged.get("a"), Some(&2));
    }

    #[test]
    fn test_assign_empty() {
        // Updated function call to pass an empty slice
        let merged: HashMap<&str, i32> = assign(&[]);
        assert!(merged.is_empty());
    }
}
