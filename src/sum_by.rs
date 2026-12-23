use std::ops::Add;

/// Returns the sum of values produced by `iteratee`.
///
/// # Arguments
/// * `collection` - Items to map.
/// * `iteratee` - Function returning a value to add.
///
/// # Returns
/// * `R` - The sum, or `R::default()` for an empty collection.
///
/// # Examples
/// ```rust
/// use lowdash::sum_by;
///
/// let numbers = vec![1, 2, 3, 4];
/// let result = sum_by(&numbers, |x| x * 2);
/// assert_eq!(result, 20); // (1*2 + 2*2 + 3*2 + 4*2)
/// ```
#[cfg(not(verus_only))]
pub fn sum_by<T, R, F>(collection: &[T], iteratee: F) -> R
where
    F: Fn(&T) -> R,
    R: Add<Output = R> + Default + Copy,
{
    collection
        .iter()
        .fold(R::default(), |acc, item| acc + iteratee(item))
}

#[cfg(verus_only)]
use vstd::prelude::*;
#[cfg(verus_only)]
use vstd::std_specs::ops::AddSpec;

#[cfg(verus_only)]
verus! {
    #[verifier::prophetic]
    pub open spec fn sum_by_adds_valid<T, R, F>(
        values: Seq<T>,
        index: nat,
        accumulator: R,
        iteratee: F,
    ) -> bool
    where
        R: AddSpec<Output = R> + Copy,
        F: Fn(&T) -> R,
        decreases if index < values.len() { values.len() - index } else { 0 },
    {
        if index >= values.len() {
            true
        } else {
            call_requires(iteratee, (&values[index as int],))
                && forall|mapped: R|
                    #[trigger] call_ensures(iteratee, (&values[index as int],), mapped)
                        ==> (accumulator.add_req(mapped)
                            && sum_by_adds_valid(
                                values,
                                index + 1,
                                accumulator.add_spec(mapped),
                                iteratee,
                            ))
        }
    }

    pub fn sum_by<T, R, F>(collection: &[T], iteratee: F) -> R
    where
        F: Fn(&T) -> R,
        R: Add<Output = R> + AddSpec<Output = R> + Default + Copy,
        requires
            R::obeys_add_spec(),
            forall|initial: R|
                call_ensures(R::default, (), initial)
                    ==> sum_by_adds_valid(collection@, 0, initial, iteratee),
    {
        let length = collection.len();
        let mut index = 0usize;
        let mut result = R::default();
        while index < length
            invariant
                index <= length,
                R::obeys_add_spec(),
                length == collection.len(),
                sum_by_adds_valid(collection@, index as nat, result, iteratee),
            decreases length - index,
        {
            let item = &collection[index];
            assert(call_requires(iteratee, (item,)));
            let value = iteratee(item);
            assert(call_ensures(iteratee, (item,), value));
            let previous = result;
            assert(R::obeys_add_spec());
            assert(previous.add_req(value));
            let next = std::ops::Add::add(previous, value);
            assert(next == previous.add_spec(value));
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
    fn test_sum_by_integers() {
        let numbers = vec![1, 2, 3, 4, 5];
        let result = sum_by(&numbers, |&x| x * 2);
        assert_eq!(result, 30);
    }

    #[test]
    fn test_sum_by_empty() {
        let numbers: Vec<i32> = vec![];
        let result = sum_by(&numbers, |&x| x * 2);
        assert_eq!(result, 0);
    }

    #[test]
    fn test_sum_by_floats() {
        let numbers: Vec<f64> = vec![1.5, 2.5, 3.5];
        let result = sum_by(&numbers, |&x| x * 2.0);
        assert!((result - 15.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_sum_by_with_struct() {
        struct Person {
            age: u32,
            score: f64,
        }

        let people = vec![
            Person {
                age: 25,
                score: 4.5,
            },
            Person {
                age: 30,
                score: 3.7,
            },
            Person {
                age: 35,
                score: 4.2,
            },
        ];

        let total_age = sum_by(&people, |p| p.age);
        assert_eq!(total_age, 90);

        let total_score = sum_by(&people, |p| p.score);
        assert!((total_score - 12.4).abs() < 1e-10);
    }

    #[test]
    fn test_sum_by_with_type_conversion() {
        let numbers = vec![1, 2, 3, 4, 5];
        let result = sum_by(&numbers, |&x| x as f64 / 2.0);
        assert!((result - 7.5).abs() < f64::EPSILON);
    }

    #[test]
    fn test_sum_by_with_complex_calculation() {
        struct Item {
            quantity: i32,
            price: f64,
        }

        let items = vec![
            Item {
                quantity: 2,
                price: 10.5,
            },
            Item {
                quantity: 3,
                price: 8.75,
            },
            Item {
                quantity: 1,
                price: 15.0,
            },
        ];

        let total_cost = sum_by(&items, |item| item.quantity as f64 * item.price);

        println!("Total cost: {}", total_cost);
        assert!((total_cost - 62.25).abs() < f64::EPSILON);
    }
}
