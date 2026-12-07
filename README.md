# either-rs

A rust macro allowing you to let a function take in multiple types


## Import
```toml
either = { git = "https://github.com/prushton2/either-rs", package = "either-rs"}
```

## Demo

```rs
#[either(T, i32, i64)]
fn sum(a: T, b: T) -> T {
    a + b
}

assert_eq!(sumi32(32_769, 32_769), 65538);
assert_eq!(sumi64(2_147_483_647, 32_769), 2147516416);
```

This generates two functions, `sumi32` and `sumi64`. For reference, the macro expands to

```rs
fn sumi32(a: i32, b: i32) -> i32 {
    a + b
}
fn sumi64(a: i64, b: i64) -> i64 {
    a + b
}

assert_eq!(sumi32(32_769, 32_769), 65538);
assert_eq!(sumi64(2_147_483_647, 32_769), 2147516416);
```

Thiis can also be done with references, although lifetimes are not tested and supported.

```rs
#[either(T, &str)]
fn is_long(e: T) -> bool {
    e.len() >= 10
}

assert_eq!(is_longampersand_str("Short"), false);
```

I dont recommend going beyond primitives for this crate, however i cannot stop you.