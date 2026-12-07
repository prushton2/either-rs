#[allow(unused_imports)]
use crate::gen_either;

#[test]
fn add_i64_i32() {
    #[gen_either(T, i32, i64)]
    fn sum(a: T, b: T) -> T {
        a + b
    }
}

#[test]
fn append_to_vec() {
    #[gen_either(T, f64, i64)]
    fn append(v: &mut Vec<T>, e: T) {
        v.push(e);
    }
}

#[test]
fn str() {
    #[gen_either(T, &str)]
    fn is_long(e: T) -> bool {
        e.len() >= 10
    }
}

#[test]
fn complex_type() {
    #[gen_either(T, Vec<i32>, Vec<i64>)]
    fn extend(v: &mut T, e: T) {
        v.extend(e);
    }
}
