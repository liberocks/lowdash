use std::collections::HashMap;

/// Maps each map entry to a value. HashMap iteration order is not specified.
///
/// # Arguments
/// * `map` - Map to transform.
/// * `iteratee` - Function called as `(key, value)`.
///
/// # Returns
/// * `Vec<R>` - The transformed values.
///
/// # Examples
/// ```rust
/// use lowdash::map_to_slice;
/// use std::collections::HashMap;
///
/// let mut map = HashMap::new();
/// map.insert("a", 1);
/// map.insert("b", 2);
///
/// let transformed = map_to_slice(&map, |k, v| format!("{}:{}", k, v));
/// assert!(transformed.contains(&"a:1".to_string()));
/// assert!(transformed.contains(&"b:2".to_string()));
/// ```
#[cfg(not(verus_only))]
pub fn map_to_slice<K, V, R, F>(map: &HashMap<K, V>, iteratee: F) -> Vec<R>
where
    K: Eq + std::hash::Hash,
    F: Fn(&K, &V) -> R,
{
    let mut result = Vec::with_capacity(map.len());
    for (k, v) in map {
        result.push(iteratee(k, v));
    }
    result
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    #[verifier::loop_isolation(false)]
    pub fn map_to_slice<K, V, R, F>(map: &HashMap<K, V>, iteratee: F) -> (result: Vec<R>)
    where
        K: Eq + std::hash::Hash,
        F: Fn(&K, &V) -> R,
        requires
            vstd::std_specs::hash::obeys_key_model::<K>(),
            vstd::std_specs::hash::builds_valid_hashers::<std::collections::hash_map::RandomState>(),
            vstd::std_specs::hash::hash_map_wf(map),
            forall|key: &K, value: &V| call_requires(iteratee, (key, value)),
        ensures
            result.len() == map.len(),
    {
        let mut result: Vec<R> = Vec::new();
        for (key, value) in iter: map.iter()
            invariant
                result.len() == iter.index(),
        {
            assert(call_requires(iteratee, (key, value)));
            let transformed = iteratee(key, value);
            result.push(transformed);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_map_to_slice_basic() {
        let mut map = HashMap::new();
        map.insert("a", 1);
        map.insert("b", 2);
        let transformed = map_to_slice(&map, |k, v| format!("{}:{}", k, v));
        assert!(transformed.contains(&"a:1".to_string()));
        assert!(transformed.contains(&"b:2".to_string()));
    }

    #[test]
    fn test_map_to_slice_empty() {
        let map: HashMap<&str, i32> = HashMap::new();
        let transformed: Vec<String> = map_to_slice(&map, |k, v| format!("{}:{}", k, v));
        assert!(transformed.is_empty());
    }

    #[test]
    fn test_map_to_slice_transform_values() {
        let mut map = HashMap::new();
        map.insert(1, "one");
        map.insert(2, "two");
        let transformed = map_to_slice(&map, |_, v| v.len());
        assert!(transformed.contains(&3));
        assert!(transformed.contains(&3));
    }

    #[test]
    fn test_map_to_slice_with_numbers() {
        let mut map = HashMap::new();
        map.insert(10, 100);
        map.insert(20, 200);
        let transformed: Vec<i32> = map_to_slice(&map, |k, v| k + v);
        assert!(transformed.contains(&110));
        assert!(transformed.contains(&220));
    }
}
