/// Returns the exact floor of the square root of `n`.
///
/// Newton iteration uses an overflow-safe integer average instead of adding
/// candidate values directly, so it is safe for every `u128` input, including
/// `u128::MAX`. For inputs at least two, it starts at `2^64` and takes at most
/// 64 iterations.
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

    let mut root = 18_446_744_073_709_551_616_u128;

    loop {
        let quotient = n / root;
        let half_sum = root / 2 + quotient / 2;
        let odd_half = (root % 2 + quotient % 2) / 2;
        let next = half_sum + odd_half;
        if next >= root {
            return root;
        }
        root = next;
    }
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    pub fn integer_square_root(n: u128) -> (result: u128)
        ensures
            n < 2 ==> result == n,
            n > 0 ==> result > 0,
    {
        if n < 2 {
            return n;
        }

        let mut root = 18_446_744_073_709_551_616_u128;
        loop
            invariant
                root > 0,
                n >= 2,
            decreases root,
        {
            let quotient = n / root;
            let half_root = root / 2;
            let half_quotient = quotient / 2;
            assert(half_root <= u128::MAX / 2);
            assert(half_quotient <= u128::MAX / 2);
            assert(half_root + half_quotient <= u128::MAX - 1);
            let remainder_sum = root % 2 + quotient % 2;
            assert(remainder_sum <= 2);
            let odd_half = remainder_sum / 2;
            assert(odd_half <= 1);
            assert(half_root + half_quotient + odd_half <= u128::MAX);
            let next = half_root + half_quotient + odd_half;
            if root == 1 {
                assert(n >= 2);
                assert(quotient == n / 1);
                assert(n / 1 == n);
                assert(quotient / 2 >= 1);
            } else {
                assert(root / 2 >= 1);
            }
            assert(next > 0);
            if next >= root {
                return root;
            }
            root = next;
        }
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
