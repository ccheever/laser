#![cfg(test)]
#![allow(unexpected_cfgs, dead_code, unused_imports)]
use exact_store_web::native as web;
use std::fmt::Write;
include!(env!("SW_TABLE_PRIVATE"));
mod table;
mod codecs {
    pub fn case(suite: &str, n: usize) {
        println!("@export_abi\npub fn test_sw_{suite}_{n}() -> bool:\n\tfacets no_gc, fuel");
    }
}
#[test]
fn inputs() {
    println!("BEGIN_TABLE_INPUTS");
    table::paths();
    println!("END_TABLE_INPUTS");
}
