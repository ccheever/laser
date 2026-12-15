use exact_apple_tool::ledger::rust_crate;
use std::io::{self, BufRead};
fn main() {
    for line in io::stdin().lock().lines() {
        let s = line.unwrap();
        let result = rust_crate(&s).map_or(0, |name| {
            ((name.as_ptr() as u64 - s.as_ptr() as u64) << 32) | name.len() as u64
        });
        println!("{result}\t{s}");
    }
}
