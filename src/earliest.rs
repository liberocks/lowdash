#[cfg(not(verus_only))]
use std::time::SystemTime;

/// Returns the earliest time, or `None` for an empty collection.
///
/// # Arguments
///
/// * `times` - Times to compare.
///
/// # Returns
///
/// * `Option<SystemTime>` - The earliest time, if any.
///
/// # Examples
///
/// ```rust
/// use std::time::{SystemTime, Duration};
/// use lowdash::earliest;
///
/// let t1 = SystemTime::UNIX_EPOCH;
/// let t2 = t1 + Duration::new(60, 0);
/// let t3 = t1 + Duration::new(120, 0);
/// let times = vec![t2, t1, t3];
/// let earliest_time = earliest(&times);
/// assert_eq!(earliest_time, Some(t1));
/// ```
#[cfg(not(verus_only))]
fn earliest_impl<T: Copy + PartialOrd>(times: &[T]) -> Option<T> {
    if times.is_empty() {
        return None;
    }
    let length = times.len();
    let mut index = 1usize;
    let mut best = times[0];
    while index < length {
        let current = times[index];
        if current < best {
            best = current;
        }
        index += 1;
    }
    Some(best)
}

#[cfg(verus_only)]
verus! {
    fn earliest_impl<T: Copy + PartialOrd>(times: &[T]) -> Option<T> {
        if times.is_empty() { return None; }
        let length = times.len();
        let mut index = 1usize;
        let mut best = times[0];
        while index < length
            invariant
                1 <= index,
                index <= length,
                length == times.len(),
            decreases length - index,
        {
            let current = times[index];
            if current < best { best = current; }
            index += 1;
        }
        Some(best)
    }

    pub fn earliest<T: Copy + PartialOrd>(times: &[T]) -> Option<T> {
        earliest_impl(times)
    }
}

#[cfg(not(verus_only))]
pub fn earliest(times: &[SystemTime]) -> Option<SystemTime> {
    earliest_impl(times)
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, SystemTime};

    #[test]
    fn test_earliest_with_multiple_times() {
        let t1 = SystemTime::UNIX_EPOCH;
        let t2 = t1 + Duration::new(60, 0);
        let t3 = t1 + Duration::new(120, 0);
        let times = vec![t2, t1, t3];
        let result = earliest(&times);
        assert_eq!(result, Some(t1));
    }

    #[test]
    fn test_earliest_with_single_time() {
        let t = SystemTime::now();
        let times = vec![t];
        let result = earliest(&times);
        assert_eq!(result, Some(t));
    }

    #[test]
    fn test_earliest_with_empty_collection() {
        let times: Vec<SystemTime> = vec![];
        let result = earliest(&times);
        assert_eq!(result, None);
    }

    #[test]
    fn test_earliest_with_all_same_times() {
        let t = SystemTime::now();
        let times = vec![t, t, t];
        let result = earliest(&times);
        assert_eq!(result, Some(t));
    }

    #[test]
    fn test_earliest_with_varied_times() {
        let t1 = SystemTime::UNIX_EPOCH;
        let t2 = t1 + Duration::new(30, 0);
        let t3 = t1 + Duration::new(60, 0);
        let t4 = t1 + Duration::new(90, 0);
        let times = vec![t4, t2, t3, t1];
        let result = earliest(&times);
        assert_eq!(result, Some(t1));
    }
}
