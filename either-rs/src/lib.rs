#![doc = include_str!("../../README.md")]

mod tests;

/// This macro is used to generate duplicate functions for each specified type, allowing easy declarations of a similar function that may accept multiple different types. Attach [gen_either] to a function as follows
/// ```
/// use either::gen_either;
/// use std::collections::HashSet;
/// 
/// #[gen_either(T, i64, i32, i16, i8)]
/// fn insert_abs_val_into_hashset(set: &mut HashSet<T>, elements: &Vec<T>) {
///     for element in elements {
///         set.insert(element.abs());
///     }
/// }
/// ```
/// The first argument dictates symbol in the function to replace, and all following arguments are candidates to replace the first symbol. This macro expands to create identical functions for each type, below is an expanded example of the above function
/// ```
/// use std::collections::HashSet;
/// 
/// fn insert_abs_val_into_hashseti64(set: &mut HashSet<i64>, elements: &Vec<i64>) {
///     for element in elements {
///         set.insert(element.abs());
///     }
/// }
/// fn insert_abs_val_into_hashseti32(set: &mut HashSet<i32>, elements: &Vec<i32>) {
///     for element in elements {
///         set.insert(element.abs());
///     }
/// }
/// fn insert_abs_val_into_hashseti16(set: &mut HashSet<i16>, elements: &Vec<i16>) {
///     for element in elements {
///         set.insert(element.abs());
///     }
/// }
/// fn insert_abs_val_into_hashseti8(set: &mut HashSet<i8>, elements: &Vec<i8>) {
///     for element in elements {
///         set.insert(element.abs());
///     }
/// }
/// ```
/// Since functions like [abs](i32::abs()) arent a trait, there is no easy way to allow 'any value that has the .abs() function' into a function.
/// You can choose to manually call `insert_abs_val_into_hashseti8`, however complex types like `&str` or `Vec<i32>` replace punctuation with strings to pass the compiler. For easy calling of the functions, see [use_either]
pub use either_proc_macro::gen_either;

/// This macro is used to easily call functions generated my [gen_either].
/// ```
/// use either::{gen_either, use_either};
/// use std::collections::HashSet;
/// 
/// #[gen_either(T, i64, i32, i16, i8)]
/// fn insert_abs_val_into_hashset(set: &mut HashSet<T>, elements: &Vec<T>) {
///     for element in elements {
///         set.insert(element.abs());
///     }
/// }
/// 
/// fn main() {
///     let mut set: HashSet<i32> = [].into();
///     let values: Vec<i32> = vec![-32, 22, 58, -42];
/// 
///     use_either!(insert_abs_val_into_hashset, i32, (&mut set, &values));
/// 
///     assert!(set.contains(&32));
///     assert!(set.contains(&22));
///     assert!(set.contains(&58));
///     assert!(set.contains(&42));
/// }
/// ```
/// use_either requires the function name as defined by you, the type you wish to use, and the parameters for the function call. Functions without parameters still require a `()` in the third argument. For reference, the macros expand to
/// ```
/// use std::collections::HashSet;
/// 
/// fn insert_abs_val_into_hashseti64(set: &mut HashSet<i64>, elements: &Vec<i64>) {
///     for element in elements {
///         set.insert(element.abs());
///     }
/// }
/// fn insert_abs_val_into_hashseti32(set: &mut HashSet<i32>, elements: &Vec<i32>) {
///     for element in elements {
///         set.insert(element.abs());
///     }
/// }
/// fn insert_abs_val_into_hashseti16(set: &mut HashSet<i16>, elements: &Vec<i16>) {
///     for element in elements {
///         set.insert(element.abs());
///     }
/// }
/// fn insert_abs_val_into_hashseti8(set: &mut HashSet<i8>, elements: &Vec<i8>) {
///     for element in elements {
///         set.insert(element.abs());
///     }
/// }
/// 
/// fn main() {
///     let mut set: HashSet<i32> = [].into();
///     let values: Vec<i32> = vec![-32, 22, 58, -42];
/// 
///     insert_abs_val_into_hashseti32(&mut set, &values);
/// 
///     assert!(set.contains(&32));
///     assert!(set.contains(&22));
///     assert!(set.contains(&58));
///     assert!(set.contains(&42));
/// }
/// ```
/// You can read about [gen_either] aswell
pub use either_proc_macro::use_either;