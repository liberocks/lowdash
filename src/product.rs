/// Returns the product of all items, or `1` for an empty collection.
///
/// # Arguments
/// * `collection` - Numbers to multiply.
///
/// # Returns
/// * `T` - The product.
///
/// # Examples
/// ```rust
/// use lowdash::product;
///
/// // Integer product
/// let numbers = vec![1, 2, 3, 4, 5];
/// assert_eq!(product(&numbers), 120);
/// ```
///
/// ```rust
/// use lowdash::product;
///
/// // Float product
/// let numbers = vec![1.5, 2.0, 3.0];
/// assert_eq!(product(&numbers), 9.0);
/// ```
///
/// ```rust
/// use lowdash::product;
///
/// // Empty collection returns 1
/// let empty: Vec<i32> = vec![];
/// assert_eq!(product(&empty), 1);
/// ```
#[cfg(not(verus_only))]
pub fn product<T>(collection: &[T]) -> T
where
    T: std::ops::Mul<Output = T> + Copy + From<u8>,
{
    if collection.is_empty() {
        return T::from(1);
    }

    collection.iter().fold(T::from(1), |acc, &x| acc * x)
}

#[cfg(verus_only)]
use vstd::prelude::*;
#[cfg(verus_only)]
use vstd::std_specs::ops::MulSpec;
#[cfg(verus_only)]
use vstd::std_specs::convert::FromSpec;

#[cfg(verus_only)]
verus! {
    pub open spec fn product_mults_valid<T: MulSpec<Output = T> + Copy>(
        values: Seq<T>,
        index: nat,
        accumulator: T,
    ) -> bool
        decreases if index < values.len() { values.len() - index } else { 0 },
    {
        if index >= values.len() {
            true
        } else {
            accumulator.mul_req(values[index as int])
                && product_mults_valid(values, index + 1, accumulator.mul_spec(values[index as int]))
        }
    }

    pub fn product<T>(collection: &[T]) -> T
    where
        T: std::ops::Mul<Output = T> + MulSpec<Output = T> + Copy + From<u8> + FromSpec<u8>,
        requires
            T::obeys_mul_spec(),
            T::obeys_from_spec(),
            forall|initial: T|
                call_ensures(T::from, (1u8,), initial)
                    ==> product_mults_valid(collection@, 0, initial),
    {
        let length = collection.len();
        let mut index = 0usize;
        let mut result = T::from(1);
        while index < length
            invariant
                index <= length,
                T::obeys_mul_spec(),
                length == collection.len(),
                product_mults_valid(collection@, index as nat, result),
            decreases length - index,
        {
            let value = collection[index];
            let previous = result;
            assert(T::obeys_mul_spec());
            assert(previous.mul_req(value));
            let next = std::ops::Mul::mul(previous, value);
            assert(next == previous.mul_spec(value));
            result = next;
            index += 1;
        }
        result
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_product_integers() {
        let numbers = vec![1, 2, 3, 4, 5];
        assert_eq!(product(&numbers), 120);
    }

    #[test]
    fn test_product_floats() {
        let numbers = vec![1.5, 2.0, 3.0];
        assert_eq!(product(&numbers), 9.0);
    }

    #[test]
    fn test_product_empty() {
        let empty: Vec<i32> = vec![];
        assert_eq!(product(&empty), 1);
    }

    #[test]
    fn test_product_single_element() {
        let numbers = vec![42];
        assert_eq!(product(&numbers), 42);
    }

    #[test]
    fn test_product_with_zero() {
        let numbers = vec![1, 2, 0, 4, 5];
        assert_eq!(product(&numbers), 0);
    }

    #[test]
    fn test_product_negative_numbers() {
        let numbers = vec![-2, 3, -4];
        assert_eq!(product(&numbers), 24);
    }

    #[test]
    fn test_product_complex_floats() {
        let numbers = vec![0.5, 2.5, -1.5];
        assert_eq!(product(&numbers), -1.875);
    }
}
