# either

A rust macro allowing you to let a function take in multiple types. Read the documentation [here](https://prushton2.github.io/either-rs)

## Import
```toml
either = { git = "https://github.com/prushton2/either-rs", package = "either-rs"}
```

## Demo
`either` comes with two macros: [gen_either] and [use_either]. An example of a function that uses both is below.

```
use either::{gen_either, use_either};

#[gen_either(T, i32, i64)]
fn sum(a: T, b: T) -> T {
    a + b
}

assert_eq!(use_either!(sum, i32, (32_769, 32_769)), 65538);
assert_eq!(use_either!(sum, i64, (2_147_483_647, 32_769)), 2147516416);
```

[gen_either] generates two functions, `sumi32` and `sumi64`. [use_either] decides which function to use given the function name and the desired type. For reference, the macros expand to

```
fn sumi32(a: i32, b: i32) -> i32 {
    a + b
}
fn sumi64(a: i64, b: i64) -> i64 {
    a + b
}

assert_eq!(sumi32(32_769, 32_769), 65538);
assert_eq!(sumi64(2_147_483_647, 32_769), 2147516416);
```

This can also be done with references, although lifetimes are not supported.

```
use either::{gen_either, use_either};

#[gen_either(T, &str)]
fn is_long(e: T) -> bool {
    e.len() >= 10
}

assert_eq!(use_either!(is_long, &str, ("Short")), false);
```

The crate also supports complex types like Vectors, any number of candidates, and using another symbol than T

```
use either::{gen_either, use_either};

#[gen_either(SomeGoofyLongName, Vec<i64>, Vec<i32>, Vec<char>)]
fn concat(base: &mut SomeGoofyLongName, extension: SomeGoofyLongName) {
    base.extend(extension);
}

fn main() {
    let mut v: Vec<i64> = vec![12, 24, 35];
    let v2: Vec<i64> = vec![13, 31, 11];
    use_either!(concat, Vec<i64>, (&mut v, v2));
}

```