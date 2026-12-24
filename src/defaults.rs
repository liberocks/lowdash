#[cfg(verus_only)]
use std::collections::hash_map::Entry;
use std::collections::HashMap;
use std::hash::Hash;

/// Merges maps while keeping the first value for duplicate keys.
///
/// Later maps only provide keys that are not already present. Map iteration
/// order does not affect the result for distinct keys.
///
/// **Time Complexity:** O(n) expected, where `n` is the total number of map
/// entries, with O(n) result space.
///
/// # Examples
/// ```rust
/// use lowdash::defaults;
/// use std::collections::HashMap;
///
/// let mut primary = HashMap::new();
/// primary.insert("color", "blue");
/// let mut fallback = HashMap::new();
/// fallback.insert("color", "red");
/// fallback.insert("size", "large");
///
/// let result = defaults(&[primary, fallback]);
/// assert_eq!(result["color"], "blue");
/// assert_eq!(result["size"], "large");
/// ```
#[cfg(not(verus_only))]
pub fn defaults<K, V>(maps: &[HashMap<K, V>]) -> HashMap<K, V>
where
    K: Eq + Hash + Clone,
    V: Clone,
{
    let capacity = maps
        .iter()
        .fold(0usize, |total, map| total.saturating_add(map.len()));
    let mut result = HashMap::with_capacity(capacity);

    for map in maps {
        for (key, value) in map {
            result.entry(key.clone()).or_insert_with(|| value.clone());
        }
    }

    result
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    #[verifier::reject_recursive_types(K)]
    #[verifier::reject_recursive_types(V)]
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

    fn insert_default_at_most_one<K, V>(
        result: &mut HashMap<K, V>,
        key: &K,
        value: &V,
    )
    where
        K: Eq + std::hash::Hash + Clone,
        V: Clone,
        requires
            vstd::std_specs::hash::obeys_key_model::<K>(),
            vstd::std_specs::hash::builds_valid_hashers::<std::collections::hash_map::RandomState>(),
            vstd::std_specs::hash::hash_map_inv(result),
        ensures
            vstd::std_specs::hash::hash_map_inv(final(result)),
            final(result).len() <= old(result).len() + 1,
    {
        match result.entry(key.clone()) {
            Entry::Occupied(_) => {},
            Entry::Vacant(entry) => {
                entry.insert(value.clone());
            },
        }
        proof {
            broadcast use vstd::std_specs::hash::group_hash_axioms;
            assert(vstd::std_specs::hash::hash_map_inv(result));
            assert(result.len() <= old(result).len() + 1);
        }
    }

    #[verifier::loop_isolation(false)]
    pub fn defaults<K, V>(
        maps: &[HashMap<K, V>],
    ) -> (result: HashMap<K, V>)
    where
        K: Eq + std::hash::Hash + Clone,
        V: Clone,
        requires
            vstd::std_specs::hash::obeys_key_model::<K>(),
            vstd::std_specs::hash::builds_valid_hashers::<std::collections::hash_map::RandomState>(),
            forall|i: int|
                0 <= i && i < maps@.len()
                    ==> vstd::std_specs::hash::hash_map_wf(&maps@[i]),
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
                result.len() as nat
                    <= total_map_entries(maps@.take(map_index as int)),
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
                    result.len() as nat
                        <= previous_result_len as nat + processed as nat,
            {
                assert(processed < map.len());
                insert_default_at_most_one(&mut result, key, value);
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
    fn keeps_the_first_value_for_duplicate_keys() {
        let mut first = HashMap::new();
        first.insert("a", 1);
        let mut second = HashMap::new();
        second.insert("a", 2);
        second.insert("b", 3);

        let result = defaults(&[first, second]);

        assert_eq!(result.get("a"), Some(&1));
        assert_eq!(result.get("b"), Some(&3));
    }

    #[test]
    fn fills_missing_keys_from_later_maps() {
        let mut first = HashMap::new();
        first.insert("a", 1);
        let mut second = HashMap::new();
        second.insert("b", 2);
        let mut third = HashMap::new();
        third.insert("c", 3);

        let result = defaults(&[first, second, third]);

        assert_eq!(result.len(), 3);
        assert_eq!(result.get("a"), Some(&1));
        assert_eq!(result.get("b"), Some(&2));
        assert_eq!(result.get("c"), Some(&3));
    }

    #[test]
    fn handles_empty_map_lists_and_maps() {
        let empty_maps: Vec<HashMap<&str, i32>> = Vec::new();
        assert!(defaults(&empty_maps).is_empty());

        let empty: HashMap<&str, i32> = HashMap::new();
        assert!(defaults(&[empty]).is_empty());
    }

    #[test]
    fn works_with_custom_keys_and_values() {
        #[derive(Debug, Clone, PartialEq, Eq, Hash)]
        struct Key(u8);

        #[derive(Debug, Clone, PartialEq)]
        struct Value {
            name: &'static str,
        }

        let mut first = HashMap::new();
        first.insert(Key(1), Value { name: "first" });
        let mut second = HashMap::new();
        second.insert(Key(1), Value { name: "second" });
        second.insert(Key(2), Value { name: "other" });

        let result = defaults(&[first, second]);

        assert_eq!(result.get(&Key(1)), Some(&Value { name: "first" }));
        assert_eq!(result.get(&Key(2)), Some(&Value { name: "other" }));
    }
}
