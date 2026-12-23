/// Returns the first key for which `predicate(key, value)` is `true`, or `None`.
/// HashMap iteration order determines which key is returned when several match.
///
/// # Arguments
/// * `object` - Map to search.
/// * `predicate` - Function called as `(key, value)`.
///
/// # Returns
/// * `Option<&K>` - A matching key, if any.
///
/// # Examples
/// ```rust
/// use lowdash::find_key_by;
/// let mut map = std::collections::HashMap::new();
/// map.insert("a", 1);
/// map.insert("b", 2);
/// map.insert("c", 3);
/// let result = find_key_by(&map, |k, v| *k == "b" && *v == 2);
/// assert_eq!(result, Some(&"b"));
/// ```
///
/// ```rust
/// use lowdash::find_key_by;
/// let mut map = std::collections::HashMap::new();
/// map.insert("a", 1);
/// map.insert("b", 2);
/// map.insert("c", 3);
/// let result = find_key_by(&map, |_, v| *v > 2);
/// assert_eq!(result, Some(&"c"));
/// ```
#[cfg(not(verus_only))]
pub fn find_key_by<K, V, F>(object: &std::collections::HashMap<K, V>, predicate: F) -> Option<&K>
where
    K: std::cmp::Eq + std::hash::Hash,
    F: Fn(&K, &V) -> bool,
{
    for (k, v) in object {
        if predicate(k, v) {
            return Some(k);
        }
    }
    None
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    #[verifier::loop_isolation(false)]
    pub fn find_key_by<K, V, F>(
        object: &std::collections::HashMap<K, V>,
        predicate: F,
    ) -> Option<&K>
    where
        K: std::cmp::Eq + std::hash::Hash,
        F: Fn(&K, &V) -> bool,
        requires
            vstd::std_specs::hash::obeys_key_model::<K>(),
            vstd::std_specs::hash::builds_valid_hashers::<std::collections::hash_map::RandomState>(),
            vstd::std_specs::hash::hash_map_wf(object),
            forall|key: &K, value: &V| call_requires(predicate, (key, value)),
    {
        for (key, value) in object.iter() {
            if predicate(key, value) {
                return Some(key);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_find_key_by() {
        let mut map = HashMap::new();
        map.insert("a", 1);
        map.insert("b", 2);
        map.insert("c", 3);
        let result = find_key_by(&map, |k, v| *k == "b" && *v == 2);
        assert_eq!(result, Some(&"b"));
    }

    #[test]
    fn test_find_key_by_value_only() {
        let mut map = HashMap::new();
        map.insert("a", 1);
        map.insert("b", 2);
        map.insert("c", 3);
        let result = find_key_by(&map, |_, v| *v > 2);
        assert_eq!(result, Some(&"c"));
    }

    #[test]
    fn test_find_key_by_not_found() {
        let mut map = HashMap::new();
        map.insert("a", 1);
        map.insert("b", 2);
        map.insert("c", 3);
        let result = find_key_by(&map, |_, v| *v > 3);
        assert_eq!(result, None);
    }

    #[test]
    fn test_find_key_by_empty_map() {
        let map: HashMap<&str, i32> = HashMap::new();
        let result = find_key_by(&map, |_, v| *v == 1);
        assert_eq!(result, None);
    }

    #[test]
    fn test_find_key_by_with_struct() {
        #[derive(Debug, PartialEq)]
        struct Person {
            name: String,
            age: u32,
        }

        let mut map = HashMap::new();
        map.insert(
            "dev1",
            Person {
                name: "Alice".to_string(),
                age: 25,
            },
        );
        map.insert(
            "dev2",
            Person {
                name: "Bob".to_string(),
                age: 30,
            },
        );
        map.insert(
            "dev3",
            Person {
                name: "Carol".to_string(),
                age: 35,
            },
        );

        let result = find_key_by(&map, |_, p| p.age > 30);
        assert_eq!(result, Some(&"dev3"));

        let name_result = find_key_by(&map, |k, p| k.starts_with("dev2") && p.name == "Bob");
        assert_eq!(name_result, Some(&"dev2"));

        let not_found = find_key_by(&map, |_, p| p.age > 40);
        assert_eq!(not_found, None);
    }
}
