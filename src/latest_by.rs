#[cfg(not(verus_only))]
use std::time::SystemTime;

/// Returns the item with the latest time from `iteratee`.
/// Returns `T::default()` when the collection is empty.
///
/// # Arguments
/// * `collection` - Items to compare.
/// * `iteratee` - Function returning an item's comparison time.
///
/// # Returns
/// * `T` - The latest item, or the default value for an empty collection.
///
/// # Examples
///
/// ```rust
/// use std::time::{SystemTime, Duration};
/// use lowdash::latest_by;
///
/// #[derive(Debug, PartialEq, Clone)]
/// struct Record {
///     id: u32,
///     timestamp: SystemTime,
/// }
///
/// impl Default for Record {
///     fn default() -> Self {
///         Record {
///             id: 0,
///             timestamp: SystemTime::UNIX_EPOCH,
///         }
///     }
/// }
///
/// let records = vec![
///     Record {
///         id: 1,
///         timestamp: SystemTime::UNIX_EPOCH + Duration::new(100, 0),
///     },
///     Record {
///         id: 2,
///         timestamp: SystemTime::UNIX_EPOCH + Duration::new(200, 0),
///     },
///     Record {
///         id: 3,
///         timestamp: SystemTime::UNIX_EPOCH + Duration::new(150, 0),
///     },
/// ];
///
/// let latest_record = latest_by(&records, |r| r.timestamp);
/// assert_eq!(latest_record.id, 2);
/// ```
#[cfg(not(verus_only))]
fn latest_by_impl<T, K, F>(collection: &[T], iteratee: F) -> T
where
    T: Clone + Default,
    K: Copy + PartialOrd,
    F: Fn(&T) -> K,
{
    if collection.is_empty() {
        return T::default();
    }
    let first = collection[0].clone();
    let mut best_time = iteratee(&first);
    let mut best_index = 0usize;
    let length = collection.len();
    let mut index = 1usize;
    while index < length {
        let current_time = iteratee(&collection[index]);
        if current_time > best_time {
            best_index = index;
            best_time = current_time;
        }
        index += 1;
    }
    if best_index == 0 {
        first
    } else {
        collection[best_index].clone()
    }
}

#[cfg(verus_only)]
verus! {
    fn latest_by_impl<T, K, F>(collection: &[T], iteratee: F) -> T
    where
        T: Clone + Default,
        K: Copy + PartialOrd,
        F: Fn(&T) -> K,
        requires
            forall|value: &T| #[trigger] call_requires(iteratee, (value,)),
    {
        if collection.is_empty() { return T::default(); }
        let first = collection[0].clone();
        let mut best_time = iteratee(&first);
        let mut best_index = 0usize;
        let length = collection.len();
        let mut index = 1usize;
        while index < length
            invariant
                1 <= index,
                index <= length,
                best_index < index,
                length == collection.len(),
                forall|value: &T| #[trigger] call_requires(iteratee, (value,)),
            decreases length - index,
        {
            let current_time = iteratee(&collection[index]);
            if current_time > best_time {
                best_index = index;
                best_time = current_time;
            }
            index += 1;
        }
        if best_index == 0 { first } else { collection[best_index].clone() }
    }

    pub fn latest_by<T, K, F>(collection: &[T], iteratee: F) -> T
    where
        T: Clone + Default,
        K: Copy + PartialOrd,
        F: Fn(&T) -> K,
        requires
            forall|value: &T| #[trigger] call_requires(iteratee, (value,)),
    {
        latest_by_impl(collection, iteratee)
    }
}

#[cfg(not(verus_only))]
pub fn latest_by<T, F>(collection: &[T], iteratee: F) -> T
where
    T: Clone + Default,
    F: Fn(&T) -> SystemTime,
{
    latest_by_impl(collection, iteratee)
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    #[derive(Debug, PartialEq, Clone)]
    struct Event {
        name: String,
        time: SystemTime,
    }

    impl Default for Event {
        fn default() -> Self {
            Self {
                name: "".to_string(),
                time: UNIX_EPOCH,
            }
        }
    }

    #[test]
    fn test_latest_by() {
        let event1 = Event {
            name: "Event 1".to_string(),
            time: UNIX_EPOCH + Duration::new(100, 0),
        };
        let event2 = Event {
            name: "Event 2".to_string(),
            time: UNIX_EPOCH + Duration::new(200, 0),
        };
        let event3 = Event {
            name: "Event 3".to_string(),
            time: UNIX_EPOCH + Duration::new(150, 0),
        };
        let events = vec![event1.clone(), event2.clone(), event3.clone()];

        let latest_event = latest_by(&events, |e| e.time);
        assert_eq!(latest_event, event2);
    }

    #[test]
    fn test_latest_by_single_item() {
        let event = Event {
            name: "Only Event".to_string(),
            time: UNIX_EPOCH + Duration::new(100, 0),
        };
        let events = vec![event.clone()];

        let latest_event = latest_by(&events, |e| e.time);
        assert_eq!(latest_event, event);
    }

    #[test]
    fn test_latest_by_empty_collection() {
        let events: Vec<Event> = vec![];
        let latest_event = latest_by(&events, |e| e.time);
        assert_eq!(latest_event, Event::default());
    }

    #[test]
    fn test_latest_by_with_duplicates() {
        let event1 = Event {
            name: "Event 1".to_string(),
            time: UNIX_EPOCH + Duration::new(100, 0),
        };
        let event2 = Event {
            name: "Event 2".to_string(),
            time: UNIX_EPOCH + Duration::new(200, 0),
        };
        let event3 = Event {
            name: "Event 3".to_string(),
            time: UNIX_EPOCH + Duration::new(200, 0),
        };
        let events = vec![event1.clone(), event2.clone(), event3.clone()];

        let latest_event = latest_by(&events, |e| e.time);
        assert_eq!(latest_event, event2);
    }

    #[test]
    fn test_latest_by_mixed_order() {
        let event1 = Event {
            name: "Event 1".to_string(),
            time: UNIX_EPOCH + Duration::new(300, 0),
        };
        let event2 = Event {
            name: "Event 2".to_string(),
            time: UNIX_EPOCH + Duration::new(100, 0),
        };
        let event3 = Event {
            name: "Event 3".to_string(),
            time: UNIX_EPOCH + Duration::new(200, 0),
        };
        let events = vec![event1.clone(), event2.clone(), event3.clone()];

        let latest_event = latest_by(&events, |e| e.time);
        assert_eq!(latest_event, event1);
    }

    #[test]
    fn test_latest_by_all_same() {
        let event = Event {
            name: "Same Event".to_string(),
            time: UNIX_EPOCH + Duration::new(150, 0),
        };
        let events = vec![event.clone(), event.clone(), event.clone()];

        let latest_event = latest_by(&events, |e| e.time);
        assert_eq!(latest_event, event);
    }

    #[test]
    fn test_latest_by_with_future_times() {
        let now = SystemTime::now();
        let future1 = Event {
            name: "Future 1".to_string(),
            time: now + Duration::new(1000, 0),
        };
        let future2 = Event {
            name: "Future 2".to_string(),
            time: now + Duration::new(2000, 0),
        };
        let future3 = Event {
            name: "Future 3".to_string(),
            time: now + Duration::new(3000, 0),
        };
        let events = vec![future1.clone(), future2.clone(), future3.clone()];

        let latest_event = latest_by(&events, |e| e.time);
        assert_eq!(latest_event, future3);
    }

    #[test]
    fn test_latest_by_with_past_times() {
        let now = SystemTime::now();
        let past1 = Event {
            name: "Past 1".to_string(),
            time: now - Duration::new(3000, 0),
        };
        let past2 = Event {
            name: "Past 2".to_string(),
            time: now - Duration::new(2000, 0),
        };
        let past3 = Event {
            name: "Past 3".to_string(),
            time: now - Duration::new(1000, 0),
        };
        let events = vec![past1.clone(), past2.clone(), past3.clone()];

        let latest_event = latest_by(&events, |e| e.time);
        assert_eq!(latest_event, past3);
    }

    #[test]
    fn test_latest_by_with_structs() {
        let event1 = Event {
            name: "Alpha".to_string(),
            time: UNIX_EPOCH + Duration::new(100, 0),
        };
        let event2 = Event {
            name: "Beta".to_string(),
            time: UNIX_EPOCH + Duration::new(200, 0),
        };
        let event3 = Event {
            name: "Gamma".to_string(),
            time: UNIX_EPOCH + Duration::new(300, 0),
        };
        let events = vec![event1.clone(), event2.clone(), event3.clone()];

        let latest_event = latest_by(&events, |e| e.time);
        assert_eq!(latest_event, event3);
    }

    #[test]
    fn test_latest_by_iteratee_receives_first_item_clone() {
        #[derive(Clone)]
        struct MutableEvent {
            id: u32,
            time: SystemTime,
            touched: Cell<bool>,
        }

        impl Default for MutableEvent {
            fn default() -> Self {
                Self {
                    id: 0,
                    time: UNIX_EPOCH,
                    touched: Cell::new(false),
                }
            }
        }

        let default_event = MutableEvent::default();
        assert_eq!(default_event.time, UNIX_EPOCH);

        let events = vec![
            MutableEvent {
                id: 1,
                time: UNIX_EPOCH + Duration::new(100, 0),
                touched: Cell::new(false),
            },
            MutableEvent {
                id: 2,
                time: UNIX_EPOCH + Duration::new(200, 0),
                touched: Cell::new(false),
            },
        ];

        let latest_event = latest_by(&events, |event| {
            event.touched.set(true);
            event.time
        });

        assert_eq!(latest_event.id, 2);
        assert!(!events[0].touched.get());
        assert!(events[1].touched.get());
    }
}
