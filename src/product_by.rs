/// Returns the product of values from `iteratee`, or `1` for an empty collection.
///
/// # Arguments
/// * `collection` - Items to map.
/// * `iteratee` - Function returning a multiplicand.
///
/// # Returns
/// * `T` - The product of mapped values.
///
/// # Examples
/// ```rust
/// use lowdash::product_by;
///
/// let numbers = vec![1, 2, 3, 4];
/// let result = product_by(&numbers, |x| x * 2);
/// assert_eq!(result, 384); // (1*2) * (2*2) * (3*2) * (4*2)
/// ```
///
/// ```rust
/// use lowdash::product_by;
///
/// #[derive(Debug)]
/// struct Rectangle {
///     width: f64,
///     height: f64,
/// }
///
/// let rectangles = vec![
///     Rectangle { width: 2.0, height: 3.0 },
///     Rectangle { width: 4.0, height: 5.0 },
/// ];
///
/// let total_area = product_by(&rectangles, |r| r.width * r.height);
/// assert_eq!(total_area, 120.0); // (2*3) * (4*5)
/// ```
#[cfg(not(verus_only))]
pub fn product_by<T, R>(collection: &[T], iteratee: impl Fn(&T) -> R) -> R
where
    R: std::ops::Mul<Output = R> + From<u8> + Copy,
{
    if collection.is_empty() {
        return R::from(1);
    }

    collection
        .iter()
        .fold(R::from(1), |acc, item| acc * iteratee(item))
}

#[cfg(verus_only)]
use vstd::prelude::*;
#[cfg(verus_only)]
use vstd::std_specs::ops::MulSpec;
#[cfg(verus_only)]
use vstd::std_specs::convert::FromSpec;

#[cfg(verus_only)]
verus! {
    #[verifier::prophetic]
    pub open spec fn product_by_mults_valid<T, R, F>(
        values: Seq<T>,
        index: nat,
        accumulator: R,
        iteratee: F,
    ) -> bool
    where
        R: MulSpec<Output = R> + Copy,
        F: Fn(&T) -> R,
        decreases if index < values.len() { values.len() - index } else { 0 },
    {
        if index >= values.len() {
            true
        } else {
            call_requires(iteratee, (&values[index as int],))
                && forall|mapped: R|
                    #[trigger] call_ensures(iteratee, (&values[index as int],), mapped)
                        ==> (accumulator.mul_req(mapped)
                            && product_by_mults_valid(
                                values,
                                index + 1,
                                accumulator.mul_spec(mapped),
                                iteratee,
                            ))
        }
    }

    pub fn product_by<T, R, F>(collection: &[T], iteratee: F) -> R
    where
        F: Fn(&T) -> R,
        R: std::ops::Mul<Output = R>
            + MulSpec<Output = R>
            + From<u8>
            + FromSpec<u8>
            + Copy,
        requires
            R::obeys_mul_spec(),
            R::obeys_from_spec(),
            forall|initial: R|
                call_ensures(R::from, (1u8,), initial)
                    ==> product_by_mults_valid(collection@, 0, initial, iteratee),
    {
        let length = collection.len();
        let mut index = 0usize;
        let mut result = R::from(1);
        assert(call_ensures(R::from, (1u8,), result));
        while index < length
            invariant
                index <= length,
                length == collection.len(),
                R::obeys_mul_spec(),
                product_by_mults_valid(collection@, index as nat, result, iteratee),
            decreases length - index,
        {
            let item = &collection[index];
            assert(call_requires(iteratee, (item,)));
            let mapped = iteratee(item);
            assert(call_ensures(iteratee, (item,), mapped));
            let previous = result;
            assert(previous.mul_req(mapped));
            let next = std::ops::Mul::mul(previous, mapped);
            assert(next == previous.mul_spec(mapped));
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
    fn test_product_by_integers() {
        let numbers = vec![1, 2, 3, 4];
        let result = product_by(&numbers, |x| x * 2);
        assert_eq!(result, 384);
    }

    #[test]
    fn test_product_by_floats() {
        let numbers = vec![1.5, 2.0, 3.0];
        let result = product_by(&numbers, |x| x * 2.0);
        assert_eq!(result, 72.0);
    }

    #[test]
    fn test_product_by_empty() {
        let empty: Vec<i32> = vec![];
        let result = product_by(&empty, |x| x * 2);
        assert_eq!(result, 1);
    }

    #[test]
    fn test_product_by_with_struct() {
        #[derive(Debug)]
        struct Rectangle {
            width: f64,
            height: f64,
        }

        let rectangles = vec![
            Rectangle {
                width: 2.0,
                height: 3.0,
            },
            Rectangle {
                width: 4.0,
                height: 5.0,
            },
        ];

        let total_area = product_by(&rectangles, |r| r.width * r.height);
        assert_eq!(total_area, 120.0);
    }

    #[test]
    fn test_product_by_with_zeros() {
        let numbers = vec![1, 2, 0, 4];
        let result = product_by(&numbers, |x| x * 2);
        assert_eq!(result, 0);
    }

    #[test]
    fn test_product_by_with_negative_numbers() {
        let numbers = vec![-2, 3, -4];
        let result = product_by(&numbers, |x| *x);
        assert_eq!(result, 24);
    }

    #[test]
    fn test_product_by_complex_transformation() {
        let numbers = vec![1, 2, 3, 4];
        let result = product_by(&numbers, |x| x * x);
        assert_eq!(result, 576); // 1*1 * 2*2 * 3*3 * 4*4
    }
}
