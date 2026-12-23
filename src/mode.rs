use std::collections::HashMap;
use std::hash::Hash;

#[cfg(verus_only)]
use std::collections::hash_map::Entry;

/// Returns the first encountered value with the highest frequency.
///
/// Ties follow first appearance order, matching [`crate::modes`]. Empty input
/// returns `None`.
///
/// **Time Complexity:** O(n) expected time and O(n) additional space.
///
/// # Examples
/// ```rust
/// use lowdash::mode;
///
/// assert_eq!(mode(&[1, 2, 2, 3, 3]), Some(2));
/// assert_eq!(mode::<i32>(&[]), None);
/// ```
#[cfg(not(verus_only))]
pub fn mode<T>(values: &[T]) -> Option<T>
where
    T: Eq + Hash + Clone,
{
    if std::mem::size_of::<T>() <= std::mem::size_of::<usize>() {
        return mode_owned(values);
    }

    mode_borrowed(values)
}

fn mode_owned<T>(values: &[T]) -> Option<T>
where
    T: Eq + Hash + Clone,
{
    let mut counts = HashMap::with_capacity(values.len());
    for value in values {
        *counts.entry(value.clone()).or_insert(0) += 1;
    }

    let max_count = counts.values().copied().max()?;
    values
        .iter()
        .find(|value| counts.get(*value) == Some(&max_count))
        .cloned()
}

fn mode_borrowed<T>(values: &[T]) -> Option<T>
where
    T: Eq + Hash + Clone,
{
    let mut counts: HashMap<&T, usize> = HashMap::with_capacity(values.len());
    for value in values {
        *counts.entry(value).or_insert(0) += 1;
    }

    let max_count = counts.values().copied().max()?;
    values
        .iter()
        .find(|value| counts.get(*value) == Some(&max_count))
        .cloned()
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    #[verifier::loop_isolation(false)]
    #[verifier::reject_recursive_types(T)]
    pub fn mode<T>(values: &[T]) -> (result: Option<T>)
    where
        T: Eq + Hash + Clone,
        requires
            vstd::std_specs::hash::obeys_key_model::<&T>(),
            vstd::std_specs::hash::builds_valid_hashers::<std::collections::hash_map::RandomState>(),
        ensures
            match result {
                Some(_) => values.len() > 0,
                None => values.len() == 0,
            },
    {
        if values.len() == 0 {
            return None;
        }

        let mut counts: HashMap<&T, usize> = HashMap::new();
        proof {
            reveal(vstd::std_specs::hash::hash_map_inv);
            broadcast use vstd::std_specs::hash::group_hash_axioms;
            assert(vstd::std_specs::hash::hash_map_inv(&counts));
        }

        let first_count = counts.entry(&values[0]).or_insert(0usize);
        *first_count = 1;
        let mut index = 1usize;
        let mut max_count = 1usize;
        let mut best: Option<&T> = Some(&values[0]);
        while index < values.len()
            invariant
                1 <= index <= values.len(),
                vstd::std_specs::hash::hash_map_inv(&counts),
                counts.len() as nat <= index as nat,
                best.is_some(),
            decreases values.len() - index,
        {
            match counts.entry(&values[index]) {
                Entry::Occupied(mut entry) => {
                    let next_count = entry.get().saturating_add(1);
                    *entry.get_mut() = next_count;
                    if next_count > max_count {
                        max_count = next_count;
                        best = Some(&values[index]);
                    }
                }
                Entry::Vacant(entry) => {
                    entry.insert(1);
                }
            }
            assert(counts.len() as nat <= index as nat + 1);
            index += 1;
        }

        match best {
            Some(item) => Some((*item).clone()),
            None => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_the_most_common_value() {
        assert_eq!(mode(&[1, 2, 2, 3, 3, 3]), Some(3));
    }

    #[test]
    fn returns_the_first_value_on_a_tie() {
        assert_eq!(mode(&[3, 1, 2, 3, 2, 1]), Some(3));
    }

    #[test]
    fn handles_empty_singleton_and_unique_inputs() {
        assert_eq!(mode::<i32>(&[]), None);
        assert_eq!(mode(&[7]), Some(7));
        assert_eq!(mode(&[1, 2, 3]), Some(1));
    }

    #[test]
    fn preserves_duplicate_counting() {
        assert_eq!(mode(&[4, 4, 2, 2, 2]), Some(2));
    }

    #[test]
    fn supports_custom_hashable_types() {
        #[derive(Debug, PartialEq, Eq, Hash, Clone)]
        struct Tag(&'static str);

        let tags = [Tag("red"), Tag("blue"), Tag("blue"), Tag("red"), Tag("red")];

        assert_eq!(mode(&tags), Some(Tag("red")));
    }
}
