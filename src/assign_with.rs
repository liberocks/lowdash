use std::collections::{hash_map::Entry, HashMap};
use std::hash::Hash;

/// Merges maps with a resolver for duplicate keys.
///
/// The resolver receives the incoming key, the value already in the result,
/// and the incoming value. Returning the incoming value gives ordinary
/// later-map-wins behavior. The key already stored in the result is retained.
///
/// **Time Complexity:** O(n) expected, where `n` is the total number of map
/// entries, with O(n) result space.
///
/// # Examples
/// ```rust
/// use lowdash::assign_with;
/// use std::collections::HashMap;
///
/// let mut first = HashMap::new();
/// first.insert("a", 1);
/// let mut second = HashMap::new();
/// second.insert("a", 2);
/// second.insert("b", 3);
///
/// let merged = assign_with(&[first, second], |_, existing, incoming| {
///     existing + incoming
/// });
/// assert_eq!(merged.get("a"), Some(&3));
/// assert_eq!(merged.get("b"), Some(&3));
/// ```
#[cfg(not(verus_only))]
pub fn assign_with<K, V, F>(maps: &[HashMap<K, V>], mut resolver: F) -> HashMap<K, V>
where
    K: Eq + Hash + Clone,
    V: Clone,
    F: FnMut(&K, &V, &V) -> V,
{
    let capacity = maps.iter().map(HashMap::len).sum();
    let mut result = HashMap::with_capacity(capacity);

    for map in maps {
        for (key, incoming) in map {
            match result.entry(key.clone()) {
                Entry::Occupied(mut entry) => {
                    let resolved = resolver(entry.key(), entry.get(), incoming);
                    entry.insert(resolved);
                }
                Entry::Vacant(entry) => {
                    entry.insert(incoming.clone());
                }
            }
        }
    }

    result
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    #[verifier::loop_isolation(false)]
    pub fn assign_with<K, V, F>(maps: &[HashMap<K, V>], mut resolver: F)
        -> (result: HashMap<K, V>)
    where
        K: Eq + Hash + Clone,
        V: Clone,
        F: FnMut(&K, &V, &V) -> V,
        requires
            vstd::std_specs::hash::obeys_key_model::<K>(),
            vstd::std_specs::hash::builds_valid_hashers::<std::collections::hash_map::RandomState>(),
            forall|i: int|
                0 <= i && i < maps@.len()
                    ==> vstd::std_specs::hash::hash_map_wf(&maps@[i]),
            forall|key: &K, existing: &V, incoming: &V|
                call_requires(resolver, (key, existing, incoming)),
        ensures
            result.len() as nat <= crate::assign::total_map_entries(maps@),
    {
        let mut result: HashMap<K, V> = HashMap::new();
        proof {
            reveal(vstd::std_specs::hash::hash_map_inv);
            broadcast use vstd::std_specs::hash::group_hash_axioms;
            assert(vstd::std_specs::hash::hash_map_inv(&result));
        }
        let mut map_index = 0usize;
        while map_index < maps.len()
            invariant
                vstd::std_specs::hash::hash_map_inv(&result),
                map_index <= maps.len(),
                result.len() as nat
                    <= crate::assign::total_map_entries(maps@.take(map_index as int)),
                forall|i: int|
                    0 <= i && i < maps@.len()
                        ==> vstd::std_specs::hash::hash_map_wf(&maps@[i]),
                forall|key: &K, existing: &V, incoming: &V|
                    call_requires(resolver, (key, existing, incoming)),
            decreases maps.len() - map_index,
        {
            assert(map_index < maps.len());
            let map = &maps[map_index];
            let previous_result_len = result.len();
            let mut processed = 0usize;
            for (key, incoming) in iter: map.iter()
                invariant
                    vstd::std_specs::hash::hash_map_inv(&result),
                    processed == iter.index(),
                    iter.seq().len() == map.len(),
                    processed <= map.len(),
                    result.len() as nat
                        <= previous_result_len as nat + processed as nat,
                    forall|key: &K, existing: &V, incoming: &V|
                        call_requires(resolver, (key, existing, incoming)),
            {
                assert(processed < map.len());
                let before_entry_len = result.len();
                match result.entry(key.clone()) {
                    std::collections::hash_map::Entry::Occupied(mut entry) => {
                        let stored_key = entry.key();
                        let stored_value = entry.get();
                        assert(call_requires(
                            resolver,
                            (stored_key, stored_value, incoming),
                        ));
                        let resolved = resolver(stored_key, stored_value, incoming);
                        let _old_value = entry.insert(resolved);
                    }
                    std::collections::hash_map::Entry::Vacant(entry) => {
                        entry.insert(incoming.clone());
                    }
                }
                assert(result.len() as nat <= before_entry_len as nat + 1);
                assert(result.len() as nat
                    <= previous_result_len as nat + processed as nat + 1);
                processed += 1;
            }

            assert(processed == map.len());
            assert(map.len() == maps@[map_index as int].len());
            assert(result.len() as nat
                <= previous_result_len as nat + map.len() as nat);
            proof {
                let previous_prefix = maps@.take(map_index as int);
                let current_prefix = maps@.take(map_index as int + 1);
                assert(current_prefix.len() == map_index as nat + 1);
                assert(current_prefix.len() as int - 1 == map_index as int);
                assert(current_prefix.subrange(0, map_index as int) == previous_prefix);
                assert(current_prefix[map_index as int].len() == map.len());
                reveal(crate::assign::total_map_entries);
                assert(crate::assign::total_map_entries(current_prefix)
                    == crate::assign::total_map_entries(
                        current_prefix.subrange(0, map_index as int),
                    ) + current_prefix[map_index as int].len() as nat);
                assert(crate::assign::total_map_entries(current_prefix)
                    == crate::assign::total_map_entries(previous_prefix) + map.len() as nat);
            }
            assert(result.len() as nat
                <= crate::assign::total_map_entries(maps@.take(map_index as int + 1)));
            map_index += 1;
        }

        assert(map_index == maps.len());
        assert(maps@.take(map_index as int) == maps@);
        assert(result.len() as nat <= crate::assign::total_map_entries(maps@.take(map_index as int)));
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combines_collisions_with_the_resolver() {
        let mut first = HashMap::new();
        first.insert("a", 1);
        let mut second = HashMap::new();
        second.insert("a", 2);
        second.insert("b", 3);

        let merged = assign_with(&[first, second], |_, existing, incoming| {
            existing + incoming
        });

        assert_eq!(merged.get("a"), Some(&3));
        assert_eq!(merged.get("b"), Some(&3));
    }

    #[test]
    fn can_implement_later_map_wins() {
        let mut first = HashMap::new();
        first.insert("a", 1);
        let mut second = HashMap::new();
        second.insert("a", 2);

        let merged = assign_with(&[first, second], |_, _, incoming| *incoming);

        assert_eq!(merged.get("a"), Some(&2));
    }

    #[test]
    fn passes_the_key_and_both_values_to_the_resolver() {
        let mut first = HashMap::new();
        first.insert("a", 1);
        let mut second = HashMap::new();
        second.insert("a", 2);

        let merged = assign_with(&[first, second], |key, existing, incoming| {
            assert_eq!(*key, "a");
            assert_eq!(*existing, 1);
            assert_eq!(*incoming, 2);
            existing + incoming
        });

        assert_eq!(merged.get("a"), Some(&3));
    }

    #[test]
    fn handles_empty_and_non_overlapping_maps() {
        let empty: Vec<HashMap<&str, i32>> = Vec::new();
        assert!(assign_with(&empty, |_, _, incoming| *incoming).is_empty());

        let mut first = HashMap::new();
        first.insert("a", 1);
        let mut second = HashMap::new();
        second.insert("b", 2);

        let merged = assign_with(&[first, second], |_, _, incoming| *incoming);
        assert_eq!(merged.len(), 2);
        assert_eq!(merged.get("a"), Some(&1));
        assert_eq!(merged.get("b"), Some(&2));
    }

    #[test]
    fn works_with_custom_keys_and_values() {
        #[derive(Debug, Clone, PartialEq, Eq, Hash)]
        struct Key(u8);

        #[derive(Debug, Clone, PartialEq)]
        struct Value {
            amount: i32,
        }

        let mut first = HashMap::new();
        first.insert(Key(1), Value { amount: 4 });
        let mut second = HashMap::new();
        second.insert(Key(1), Value { amount: 5 });

        let merged = assign_with(&[first, second], |_, existing, incoming| Value {
            amount: existing.amount + incoming.amount,
        });

        assert_eq!(merged.get(&Key(1)), Some(&Value { amount: 9 }));
    }
}
