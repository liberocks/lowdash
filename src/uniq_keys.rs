/// Collects unique keys from one or more maps.
///
/// # Arguments
/// * `maps` - Maps to collect.
///
/// # Returns
/// * `Vec<K>` - The unique keys.
///
/// # Examples
/// ```
/// use lowdash::uniq_keys;
/// use std::collections::HashMap;
///
/// let mut map1 = HashMap::new();
/// map1.insert("a", 1);
/// map1.insert("b", 2);
///
/// let mut map2 = HashMap::new();
/// map2.insert("b", 3);
/// map2.insert("c", 4);
///
/// let result = uniq_keys(&[&map1, &map2]);
/// assert_eq!(result.len(), 3);
/// assert!(result.contains(&"a"));
/// assert!(result.contains(&"b"));
/// assert!(result.contains(&"c"));
/// ```
#[cfg(not(verus_only))]
pub fn uniq_keys<K, V>(maps: &[&std::collections::HashMap<K, V>]) -> Vec<K>
where
    K: Clone + std::cmp::Eq + std::hash::Hash,
{
    let mut seen = std::collections::HashSet::new();
    let mut result = Vec::new();

    for map in maps {
        for key in map.keys() {
            if seen.insert(key) {
                result.push(key.clone());
            }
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
    pub open spec fn total_map_key_entries<K, V>(
        maps: Seq<&std::collections::HashMap<K, V>>,
    ) -> nat
    where
        K: std::cmp::Eq + std::hash::Hash,
        decreases maps.len(),
    {
        if maps.len() == 0 {
            0
        } else {
            let last_index = maps.len() as int - 1;
            total_map_key_entries(maps.subrange(0, last_index))
                + maps[last_index].len() as nat
        }
    }

    #[verifier::loop_isolation(false)]
    #[verifier::reject_recursive_types(K)]
    #[verifier::reject_recursive_types(V)]
    pub fn uniq_keys<K, V>(
        maps: &[&std::collections::HashMap<K, V>],
    ) -> (result: Vec<K>)
    where
        K: Clone + std::cmp::Eq + std::hash::Hash,
        requires
            vstd::std_specs::hash::obeys_key_model::<K>(),
            vstd::std_specs::hash::builds_valid_hashers::<std::collections::hash_map::RandomState>(),
            forall|i: int|
                0 <= i && i < maps@.len() ==> vstd::std_specs::hash::hash_map_wf(maps@[i]),
        ensures
            result.len() as nat <= total_map_key_entries(maps@),
    {
        let mut seen: std::collections::HashSet<&K> = std::collections::HashSet::new();
        let mut result: Vec<K> = Vec::new();
        let mut map_index = 0usize;

        while map_index < maps.len()
            invariant
                map_index <= maps.len(),
                result.len() as nat
                    <= total_map_key_entries(maps@.take(map_index as int)),
            decreases maps.len() - map_index,
        {
            let map = maps[map_index];
            let previous_result_len = result.len();
            let mut key_index = 0usize;
            for key in iter: map.keys()
                invariant
                    key_index == iter.index(),
                    iter.seq().len() == map.len(),
                    key_index <= map.len(),
                    result.len() as nat
                        <= previous_result_len as nat + key_index as nat,
            {
                assert(key_index < map.len());
                if seen.insert(key) {
                    result.push(key.clone());
                }
                key_index += 1;
            }

            assert(key_index == map.len());
            assert(result.len() as nat
                <= previous_result_len as nat + map.len() as nat);
            proof {
                assert(maps@[map_index as int] == map);
                let previous_prefix = maps@.take(map_index as int);
                let current_prefix = maps@.take(map_index as int + 1);
                assert(current_prefix.len() == map_index as nat + 1);
                assert(current_prefix.len() as int - 1 == map_index as int);
                assert(current_prefix.subrange(0, map_index as int) == previous_prefix);
                assert(current_prefix[map_index as int] == map);
                reveal(total_map_key_entries);
                assert(total_map_key_entries(current_prefix)
                    == total_map_key_entries(current_prefix.subrange(0, map_index as int))
                        + current_prefix[map_index as int].len() as nat);
                assert(total_map_key_entries(current_prefix)
                    == total_map_key_entries(previous_prefix) + map.len() as nat);
            }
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
    use std::collections::HashMap;

    #[test]
    fn test_uniq_keys_single_map() {
        let mut map = HashMap::new();
        map.insert("a", 1);
        map.insert("b", 2);

        let result = uniq_keys(&[&map]);
        assert_eq!(result.len(), 2);
        assert!(result.contains(&"a"));
        assert!(result.contains(&"b"));
    }

    #[test]
    fn test_uniq_keys_multiple_maps() {
        let mut map1 = HashMap::new();
        map1.insert("a", 1);
        map1.insert("b", 2);

        let mut map2 = HashMap::new();
        map2.insert("b", 3);
        map2.insert("c", 4);

        let result = uniq_keys(&[&map1, &map2]);
        assert_eq!(result.len(), 3);
        assert!(result.contains(&"a"));
        assert!(result.contains(&"b"));
        assert!(result.contains(&"c"));
    }

    #[test]
    fn test_uniq_keys_empty_maps() {
        let map1: HashMap<&str, i32> = HashMap::new();
        let map2: HashMap<&str, i32> = HashMap::new();

        let result = uniq_keys(&[&map1, &map2]);
        assert_eq!(result.len(), 0);
    }

    #[test]
    fn test_uniq_keys_with_integers() {
        let mut map1 = HashMap::new();
        map1.insert(1, "a");
        map1.insert(2, "b");

        let mut map2 = HashMap::new();
        map2.insert(2, "c");
        map2.insert(3, "d");

        let result = uniq_keys(&[&map1, &map2]);
        assert_eq!(result.len(), 3);
        assert!(result.contains(&1));
        assert!(result.contains(&2));
        assert!(result.contains(&3));
    }

    #[test]
    fn test_uniq_keys_with_mixed_types() {
        let mut map1 = HashMap::new();
        map1.insert("a", 1);
        map1.insert("b", 2);

        let mut map2 = HashMap::new();
        map2.insert("b", 3);
        map2.insert("c", 4);

        let result = uniq_keys(&[&map1, &map2]);
        assert_eq!(result.len(), 3);
        assert!(result.contains(&"a"));
        assert!(result.contains(&"b"));
        assert!(result.contains(&"c"));
    }
}
