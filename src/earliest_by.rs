/// Returns the item with the earliest time from `iteratee`, or `None` if empty.
///
/// # Arguments
///
/// * `collection` - Items to compare.
/// * `iteratee` - Function returning an item's comparison time.
///
/// # Returns
///
/// * `Option<T>` - The earliest item, if any.
///
/// # Examples
/// ```rust
/// use std::time::{SystemTime, Duration};
/// use lowdash::earliest_by;
///
/// let t1 = SystemTime::UNIX_EPOCH;
/// let t2 = t1 + Duration::new(60, 0);
/// let t3 = t1 + Duration::new(120, 0);
/// let times = vec![t2, t1, t3];
/// let earliest_time = earliest_by(&times, |&t| t);
/// assert_eq!(earliest_time, Some(t1));
///
/// #[derive(Debug, PartialEq, Clone)]
/// struct Event {
///     name: String,
///     timestamp: SystemTime,
/// }
///
/// let events = vec![
///     Event {
///         name: "Event1".to_string(),
///         timestamp: t2,
///     },
///     Event {
///         name: "Event2".to_string(),
///         timestamp: t1,
///     },
///     Event {
///         name: "Event3".to_string(),
///         timestamp: t3,
///     },
/// ];
///
/// let earliest_event = earliest_by(&events, |e| e.timestamp);
/// assert_eq!(
///     earliest_event,
///     Some(Event {
///         name: "Event2".to_string(),
///         timestamp: t1,
///     })
/// );
/// ```
#[cfg(not(verus_only))]
pub fn earliest_by<T, K, F>(collection: &[T], iteratee: F) -> Option<T>
where
    T: Clone,
    K: Copy + PartialOrd,
    F: Fn(&T) -> K,
{
    if collection.is_empty() {
        return None;
    }

    let first = collection[0].clone();
    let mut earliest_time = iteratee(&collection[0]);
    let mut earliest = &collection[0];
    let mut found_later = false;

    for item in &collection[1..] {
        let item_time = iteratee(item);
        if item_time < earliest_time {
            earliest = item;
            found_later = true;
            earliest_time = item_time;
        }
    }

    if found_later {
        Some(earliest.clone())
    } else {
        Some(first)
    }
}


#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    pub fn earliest_by<T, K, F>(collection: &[T], iteratee: F) -> (result: Option<T>)
    where
        T: Clone,
        K: Copy + PartialOrd,
        F: Fn(&T) -> K,
        requires
            forall|i: int| 0 <= i < collection.len()
                ==> call_requires(iteratee, (&collection[i],)),
        ensures
            result.is_some() == (collection.len() > 0),
    {
        if collection.len() == 0 {
            return None;
        }

        let first = collection[0].clone();
        let mut best_time = iteratee(&collection[0]);
        let mut best_index = 0usize;
        let length = collection.len();
        let mut index = 1usize;
        while index < length
            invariant
                1 <= index,
                index <= length,
                length == collection.len(),
                best_index < index,
                forall|i: int| 0 <= i < collection.len()
                    ==> call_requires(iteratee, (&collection[i],)),
            decreases length - index
        {
            let current_time = iteratee(&collection[index]);
            if current_time < best_time {
                best_index = index;
                best_time = current_time;
            }
            index += 1;
        }
        if best_index == 0 {
            Some(first)
        } else {
            Some(collection[best_index].clone())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, SystemTime};

    #[derive(Debug, PartialEq, Clone)]
    struct Event {
        name: String,
        timestamp: SystemTime,
    }

    #[test]
    fn test_earliest_by_with_multiple_items() {
        let t1 = SystemTime::UNIX_EPOCH;
        let t2 = t1 + Duration::new(60, 0);
        let t3 = t1 + Duration::new(120, 0);
        let times = vec![t2, t1, t3];
        let result = earliest_by(&times, |&t| t);
        assert_eq!(result, Some(t1));
    }

    #[test]
    fn test_earliest_by_with_single_item() {
        let t = SystemTime::now();
        let times = vec![t];
        let result = earliest_by(&times, |&t| t);
        assert_eq!(result, Some(t));
    }

    #[test]
    fn test_earliest_by_empty_collection() {
        let times: Vec<SystemTime> = vec![];
        let result = earliest_by(&times, |&t| t);
        assert_eq!(result, None);
    }

    #[test]
    fn test_earliest_by_all_same_times() {
        let t = SystemTime::now();
        let times = vec![t, t, t];
        let result = earliest_by(&times, |&t| t);
        assert_eq!(result, Some(t));
    }

    #[test]
    fn test_earliest_by_custom_struct() {
        let t1 = SystemTime::UNIX_EPOCH;
        let t2 = t1 + Duration::new(30, 0);
        let t3 = t1 + Duration::new(60, 0);
        let t4 = t1 + Duration::new(90, 0);

        let events = vec![
            Event {
                name: "Event1".to_string(),
                timestamp: t2,
            },
            Event {
                name: "Event2".to_string(),
                timestamp: t1,
            },
            Event {
                name: "Event3".to_string(),
                timestamp: t4,
            },
            Event {
                name: "Event4".to_string(),
                timestamp: t3,
            },
        ];

        let result = earliest_by(&events, |e| e.timestamp);
        assert_eq!(
            result,
            Some(Event {
                name: "Event2".to_string(),
                timestamp: t1,
            })
        );
    }

    #[test]
    fn test_earliest_by_varied_times() {
        let t1 = SystemTime::UNIX_EPOCH;
        let t2 = t1 + Duration::new(15, 0);
        let t3 = t1 + Duration::new(45, 0);
        let t4 = t1 + Duration::new(30, 0);
        let t5 = t1 + Duration::new(60, 0);
        let times = vec![t3, t2, t5, t1, t4];
        let result = earliest_by(&times, |&t| t);
        assert_eq!(result, Some(t1));
    }
}
