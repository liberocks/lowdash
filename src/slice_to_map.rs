use std::collections::HashMap;
use std::hash::Hash;

/// Builds a `HashMap` from transformed items. Later items overwrite earlier
/// values when keys collide.
///
/// **Time Complexity:**  
/// O(n), where `n` is the collection length.
///
/// # Arguments
///
/// * `collection` - Items to transform.
/// * `transform` - Function returning `(key, value)`.
///
/// # Type Parameters
///
/// * `T` - Item type.
/// * `K` - Key type.
/// * `V` - Value type.
/// * `F` - Transform type.
///
/// # Returns
///
/// * `HashMap<K, V>` - The resulting map.
///
/// # Examples
///
/// ```rust
/// use lowdash::slice_to_map;
/// use std::collections::HashMap;
///
/// let numbers = vec![1, 2, 3, 4, 5];
/// let map = slice_to_map(&numbers, |&x| (x, x * x));
/// let mut expected = HashMap::new();
/// expected.insert(1, 1);
/// expected.insert(2, 4);
/// expected.insert(3, 9);
/// expected.insert(4, 16);
/// expected.insert(5, 25);
/// assert_eq!(map, expected);
/// ```
///
/// ```rust
/// use lowdash::slice_to_map;
/// use std::collections::HashMap;
///
/// #[derive(Debug, PartialEq, Clone)]
/// struct Person {
///     name: String,
///     age: u32,
/// }
///
/// let people = vec![
///     Person { name: "Alice".to_string(), age: 25 },
///     Person { name: "Bob".to_string(), age: 30 },
///     Person { name: "Charlie".to_string(), age: 35 },
/// ];
///
/// let map = slice_to_map(&people, |person| (person.name.clone(), person.age));
/// let mut expected = HashMap::new();
/// expected.insert("Alice".to_string(), 25);
/// expected.insert("Bob".to_string(), 30);
/// expected.insert("Charlie".to_string(), 35);
/// assert_eq!(map, expected);
/// ```
///
/// ```rust
/// use lowdash::slice_to_map;
/// use std::collections::HashMap;
///
/// let strings = vec!["apple", "banana", "apricot", "blueberry"];
/// let map = slice_to_map(&strings, |s| (s.chars().next().unwrap(), s.len()));
/// let mut expected = HashMap::new();
/// expected.insert('a', 7); // "apricot" has 7 characters
/// expected.insert('b', 9); // "blueberry" has 9 characters
/// assert_eq!(map, expected);
/// ```
#[cfg(not(verus_only))]
pub fn slice_to_map<T, K, V, F>(collection: &[T], transform: F) -> HashMap<K, V>
where
    K: Eq + Hash,
    F: Fn(&T) -> (K, V),
{
    let mut result = HashMap::with_capacity(collection.len());

    for item in collection {
        let (key, value) = transform(item);
        result.insert(key, value);
    }

    result
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    fn insert_at_most_one<K, V>(map: &mut HashMap<K, V>, key: K, value: V)
    where
        K: Eq + Hash,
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
    pub fn slice_to_map<T, K, V, F>(collection: &[T], transform: F) -> (result: HashMap<K, V>)
    where
        K: Eq + Hash,
        F: Fn(&T) -> (K, V),
        requires
            vstd::std_specs::hash::obeys_key_model::<K>(),
            vstd::std_specs::hash::builds_valid_hashers::<std::collections::hash_map::RandomState>(),
            forall|item: &T| call_requires(transform, (item,)),
        ensures
            result.len() <= collection.len(),
    {
        let mut result: HashMap<K, V> = HashMap::with_capacity(collection.len());
        proof {
            reveal(vstd::std_specs::hash::hash_map_inv);
            broadcast use vstd::std_specs::hash::group_hash_axioms;
            broadcast use vstd::map::group_map_lemmas;
            assert(vstd::std_specs::hash::hash_map_inv(&result));
        }
        let mut processed = 0usize;
        while processed < collection.len()
            invariant
                vstd::std_specs::hash::hash_map_inv(&result),
                processed <= collection.len(),
                result.len() <= processed,
            decreases collection.len() - processed,
        {
            assert(processed < collection.len());
            let item = &collection[processed];
            assert(call_requires(transform, (item,)));
            let (key, value) = transform(item);
            insert_at_most_one(&mut result, key, value);
            assert(result.len() <= processed + 1);
            processed += 1;
        }

        assert(processed == collection.len());
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[derive(Debug, PartialEq, Clone)]
    struct Person {
        name: String,
        age: u32,
    }

    #[test]
    fn test_slice_to_map_integers() {
        let numbers = vec![1, 2, 3, 4, 5];
        let map = slice_to_map(&numbers, |&x| (x, x * x));
        let mut expected = HashMap::new();
        expected.insert(1, 1);
        expected.insert(2, 4);
        expected.insert(3, 9);
        expected.insert(4, 16);
        expected.insert(5, 25);
        assert_eq!(map, expected);
    }

    #[test]
    fn test_slice_to_map_strings() {
        let strings = vec!["apple", "banana", "apricot", "blueberry"];
        let map = slice_to_map(&strings, |s| (s.chars().next().unwrap(), s.len()));
        let mut expected = HashMap::new();
        expected.insert('a', 7); // "apricot" has 7 characters
        expected.insert('b', 9); // "blueberry" has 9 characters
        assert_eq!(map, expected);
    }

    #[test]
    fn test_slice_to_map_with_structs() {
        let people = vec![
            Person {
                name: "Alice".to_string(),
                age: 25,
            },
            Person {
                name: "Bob".to_string(),
                age: 30,
            },
            Person {
                name: "Charlie".to_string(),
                age: 35,
            },
        ];

        let map = slice_to_map(&people, |person| (person.name.clone(), person.age));
        let mut expected = HashMap::new();
        expected.insert("Alice".to_string(), 25);
        expected.insert("Bob".to_string(), 30);
        expected.insert("Charlie".to_string(), 35);
        assert_eq!(map, expected);
    }

    #[test]
    fn test_slice_to_map_with_duplicate_keys() {
        let numbers = vec![1, 2, 3, 2, 4, 3, 5];
        let map = slice_to_map(&numbers, |&x| (x % 2, x));
        let mut expected = HashMap::new();
        expected.insert(1, 5); // Last odd number
        expected.insert(0, 4); // Last even number
        assert_eq!(map, expected);
    }

    #[test]
    fn test_slice_to_map_with_empty_collection() {
        let empty: Vec<i32> = vec![];
        let map: HashMap<i32, i32> = slice_to_map(&empty, |&x| (x, x));
        let expected: HashMap<i32, i32> = HashMap::new();
        assert_eq!(map, expected);
    }

    #[test]
    fn test_slice_to_map_with_single_element() {
        let single = vec![42];
        let map = slice_to_map(&single, |&x| (x, x));
        let mut expected = HashMap::new();
        expected.insert(42, 42);
        assert_eq!(map, expected);
    }

    #[test]
    fn test_slice_to_map_preserves_latest_value() {
        let numbers = vec![10, 20, 30, 20, 10];
        let map = slice_to_map(&numbers, |&x| (x / 10, x));
        let mut expected = HashMap::new();
        expected.insert(1, 10); // Last occurrence
        expected.insert(2, 20); // Last occurrence
        expected.insert(3, 30);
        assert_eq!(map, expected);
    }

    #[test]
    fn test_slice_to_map_with_optionals() {
        let collection = vec![Some(1), None, Some(2), Some(1), None, Some(3), Some(2)];
        let map = slice_to_map(&collection, |&x| (x, x.map(|v| v * 2)));
        let mut expected = HashMap::new();
        expected.insert(Some(1), Some(2)); // Last occurrence
        expected.insert(None, None); // Last occurrence
        expected.insert(Some(2), Some(4)); // Last occurrence
        expected.insert(Some(3), Some(6));
        assert_eq!(map, expected);
    }

    #[test]
    fn test_slice_to_map_with_custom_key() {
        let people = vec![
            Person {
                name: "Alice".to_string(),
                age: 25,
            },
            Person {
                name: "Bob".to_string(),
                age: 30,
            },
            Person {
                name: "Charlie".to_string(),
                age: 35,
            },
            Person {
                name: "Alice".to_string(),
                age: 28,
            },
        ];

        let map = slice_to_map(&people, |person| (person.name.clone(), person.age));
        let mut expected = HashMap::new();
        expected.insert("Alice".to_string(), 28); // Last Alice
        expected.insert("Bob".to_string(), 30);
        expected.insert("Charlie".to_string(), 35);
        assert_eq!(map, expected);
    }

    #[test]
    fn test_slice_to_map_with_hashmap_keys() {
        let collection = vec![("a", 1), ("b", 2), ("a", 3), ("c", 4)];
        let map = slice_to_map(&collection, |&(k, v)| (k.to_string(), v * 2));
        let mut expected = HashMap::new();
        expected.insert("a".to_string(), 6);
        expected.insert("b".to_string(), 4);
        expected.insert("c".to_string(), 8);
        assert_eq!(map, expected);
    }

    #[test]
    fn test_slice_to_map_with_vectors_as_values() {
        let collection = vec![vec![1], vec![2, 2], vec![1], vec![3, 3, 3]];
        let map = slice_to_map(&collection, |v| (v.len(), v.clone()));
        let mut expected = HashMap::new();
        expected.insert(1, vec![1]); // Last vector with length 1
        expected.insert(2, vec![2, 2]); // Last vector with length 2
        expected.insert(3, vec![3, 3, 3]); // Last vector with length 3
        assert_eq!(map, expected);
    }
}
