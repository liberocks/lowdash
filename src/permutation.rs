/// Finds all permutations of k elements from a collection.
///
/// # Arguments
/// * `items` - Items to permute.
/// * `k` - Length of each permutation.
///
/// # Returns
/// * `Vec<Vec<T>>` - All length-`k` permutations, or an empty vector when `k` exceeds the input length.
///
/// # Examples
/// ```rust
/// use lowdash::permutation;
///
/// let items = vec![1, 2, 3];
/// let result = permutation(&items, 2);
/// // Expected permutations: [ [1,2], [1,3], [2,1], [2,3], [3,1], [3,2] ]
/// assert_eq!(result.len(), 6);
/// assert!(result.contains(&vec![2, 1]));
/// ```
#[cfg(not(verus_only))]
pub fn permutation<T: Clone>(items: &[T], k: usize) -> Vec<Vec<T>> {
    fn backtrack<T: Clone>(
        items: &[T],
        k: usize,
        buffer: &mut Vec<T>,
        used: &mut Vec<bool>,
        result: &mut Vec<Vec<T>>,
    ) {
        if buffer.len() == k {
            result.push(buffer.clone());
            return;
        }
        for i in 0..items.len() {
            if used[i] {
                continue;
            }
            used[i] = true;
            buffer.push(items[i].clone());
            backtrack(items, k, buffer, used, result);
            buffer.pop();
            used[i] = false;
        }
    }

    if k == 0 {
        return vec![vec![]];
    }
    if k > items.len() {
        return vec![];
    }

    let n = items.len();
    let count = (n - k + 1..=n).try_fold(1usize, |count, factor| count.checked_mul(factor));
    let mut result = count.map_or_else(Vec::new, Vec::with_capacity);
    let mut buffer = Vec::with_capacity(k);
    let mut used = vec![false; n];
    backtrack(items, k, &mut buffer, &mut used, &mut result);
    result
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    fn backtrack<T: Clone>(
        items: &[T],
        k: usize,
        buffer: &mut Vec<T>,
        used: &mut Vec<bool>,
        result: &mut Vec<Vec<T>>,
    )
        requires
            k <= items.len(),
            buffer.len() <= k,
            used.len() == items.len(),
        ensures
            final(buffer).len() == old(buffer).len(),
            final(used)@ == old(used)@,
        decreases k - buffer.len(),
    {
        if buffer.len() == k {
            result.push(buffer.clone());
            return;
        }

        let original_buffer_len = buffer.len();
        let ghost original_used = used@;
        let mut index = 0usize;
        while index < items.len()
            invariant
                index <= items.len(),
                buffer.len() == original_buffer_len,
                original_buffer_len < k,
                k <= items.len(),
                used.len() == items.len(),
                used@ == original_used,
            decreases items.len() - index,
        {
            if used[index] {
                index += 1;
                continue;
            }

            used[index] = true;
            assert(buffer.len() == original_buffer_len);
            assert(buffer.len() < k);
            buffer.push(items[index].clone());
            assert(buffer.len() == original_buffer_len + 1);
            assert(buffer.len() <= k);
            assert(k <= items.len());
            assert(used.len() == items.len());
            assert(k - buffer.len() < k - original_buffer_len);
            backtrack(items, k, buffer, used, result);
            buffer.pop();
            used[index] = false;
            assert(buffer.len() == original_buffer_len);
            assert(used@ == original_used);
            index += 1;
        }
    }

    pub fn permutation<T: Clone>(
        items: &[T],
        k: usize,
    ) -> (result: Vec<Vec<T>>)
        ensures
            k == 0 ==> result.len() == 1,
            k > items.len() ==> result.len() == 0,
    {
        if k == 0 {
            return vec![vec![]];
        }
        if k > items.len() {
            return Vec::new();
        }

        let mut buffer: Vec<T> = Vec::new();
        let mut used: Vec<bool> = vec![false; items.len()];
        let mut result: Vec<Vec<T>> = Vec::new();
        backtrack(items, k, &mut buffer, &mut used, &mut result);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_permutation_k_zero() {
        let items: Vec<i32> = vec![];
        assert_eq!(permutation(&items, 0), vec![vec![]]);
    }

    #[test]
    fn test_permutation_k_greater_than_len() {
        let items = vec![42];
        assert_eq!(permutation(&items, 2), Vec::<Vec<i32>>::new());
    }

    #[test]
    fn test_permutation_single_element() {
        let items = vec![42];
        assert_eq!(permutation(&items, 1), vec![vec![42]]);
    }

    #[test]
    fn test_permutation_multiple() {
        let items = vec![1, 2, 3];
        let perms = permutation(&items, 2);
        assert_eq!(perms.len(), 6);
        assert!(perms.contains(&vec![2, 1]));
    }
}
