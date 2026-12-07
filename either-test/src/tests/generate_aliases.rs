use either::either;

#[test]
fn add_i64_i32() {
    
    #[either(T, i32, i64)]
    fn sum(a: T, b: T) -> T {
        a + b
    }

    assert_eq!(sumi32(32_769, 32_769), 65538);
    assert_eq!(sumi64(2_147_483_647, 32_769), 2147516416);
}

#[test]
fn append_to_vec() {

    #[either(T, f64, i64)]
    fn append(v: &mut Vec<T>, e: T) {
        v.push(e);
    }

    let mut v_f64: Vec<f64> = vec![0.01, 1.23];
    appendf64(&mut v_f64, 6.7);

    assert_eq!(v_f64.len(), 3);


    let mut v_i64: Vec<i64> = vec![68, 42, 33];
    appendi64(&mut v_i64, 32);

    assert_eq!(v_i64.len(), 4);
}

#[test]
fn gen_str() {

    #[either(T, &str)]
    fn is_long(e: T) -> bool {
        e.len() >= 10
    }

    assert_eq!(is_longampersand_str("Short"), false);
}