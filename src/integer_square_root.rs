/// Returns the exact floor of the square root of `n`.
///
/// Binary search keeps the candidate range within `u128`, and compares each
/// candidate with `n / candidate` to avoid overflowing a square. It takes at
/// most 64 iterations and uses `O(1)` space.
///
/// # Complexity
///
/// Runs in at most 64 iterations and uses `O(1)` space.
///
/// # Examples
///
/// ```rust
/// use lowdash::integer_square_root;
///
/// assert_eq!(integer_square_root(0), 0);
/// assert_eq!(integer_square_root(16), 4);
/// assert_eq!(integer_square_root(17), 4);
/// ```
#[cfg(not(verus_only))]
pub fn integer_square_root(n: u128) -> u128 {
    if n < 2 {
        return n;
    }

    let mut low = 0_u128;
    let mut high = 18_446_744_073_709_551_616_u128;

    while high - low > 1 {
        let mid = low + (high - low) / 2;
        if mid <= n / mid {
            low = mid;
        } else {
            high = mid;
        }
    }

    low
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    pub fn integer_square_root(n: u128) -> (result: u128)
        ensures
            n < 2 ==> result == n,
            n >= 2 ==> result > 0
                && result < 18_446_744_073_709_551_616_u128
                && result <= n / result
                && (n as int) / (result as int + 1) < result as int + 1,
    {
        if n < 2 {
            return n;
        }

        let mut low = 0_u128;
        let mut high = 18_446_744_073_709_551_616_u128;
        assert(n >= 2);
        assert(high > n / high);
        while high - low > 1
            invariant
                n >= 2,
                low < high,
                high <= 18_446_744_073_709_551_616_u128,
                low == 0 || low <= n / low,
                high > n / high,
            decreases high - low,
        {
            let mid = low + (high - low) / 2;
            assert(mid > low);
            assert(mid < high);
            if mid <= n / mid {
                low = mid;
            } else {
                high = mid;
            }
        }

        assert(high - low == 1);
        assert(high == low + 1);
        if low == 0 {
            assert(high == 1);
            assert(n / high == n);
            assert(high > n / high);
            assert(1 > n);
            assert(false);
        }
        assert(low > 0);
        assert(low < 18_446_744_073_709_551_616_u128);
        assert(low <= n / low);
        assert((n as int) / (low as int + 1) < low as int + 1);
        low
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_integer_square_root_zero_and_one() {
        assert_eq!(integer_square_root(0), 0);
        assert_eq!(integer_square_root(1), 1);
    }

    #[test]
    fn test_integer_square_root_between_squares() {
        assert_eq!(integer_square_root(2), 1);
        assert_eq!(integer_square_root(3), 1);
        assert_eq!(integer_square_root(15), 3);
        assert_eq!(integer_square_root(17), 4);
    }

    #[test]
    fn test_integer_square_root_exact_squares() {
        assert_eq!(integer_square_root(4), 2);
        assert_eq!(integer_square_root(16), 4);
        assert_eq!(integer_square_root(10_000), 100);
    }

    #[test]
    fn test_integer_square_root_u128_boundary() {
        assert_eq!(integer_square_root(u128::MAX), u64::MAX as u128);
        assert_eq!(integer_square_root(u128::MAX - 1), u64::MAX as u128);
    }
}
