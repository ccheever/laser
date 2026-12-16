// Exercise the actual patched helper module and the original Rust writers.
extern crate self as lower_abi;
include!(env!("BINDINGS"));
use exact_plan::Stdlib;
type Checked<T> = Result<T, String>;
struct Facts { expr_helpers: std::cell::Cell<helpers::Helpers> }
struct Plan { facts: Facts }
include!(env!("PROBE_PATHS"));
mod original { include!(env!("CONCAT")); }

fn main() {
    let left="a".repeat(1usize<<31);
    let which=std::env::args().nth(1).unwrap();
    let checked=which=="checked_concat";
    let expected=if checked {original::checked_concat(&left,"b")} else {original::concat_fits(&left,"b")};
    eprintln!("Rust {which}: {}",expected.len());
    let actual=if checked {helpers::checked_concat(&left,"b")} else {helpers::concat_fits(&left,"b")};
    assert_eq!(expected.len(),actual.len());
    assert!(actual.as_bytes()==expected.as_bytes());
    println!("{}",actual.len());
}
