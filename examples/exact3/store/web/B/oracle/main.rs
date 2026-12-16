#![allow(dead_code, unused_imports)]
use exact_store_web as web;
use std::fmt::Write;

mod format {
    pub use exact_store_api::ENTRY_HEADER_BYTES as ENTRY_HEADER;
}

include!(env!("ROW_SOURCE"));

mod codecs {
    pub fn case(suite: &str, n: usize) {
        println!("@export_abi\npub fn test_sw_{suite}_{n}() -> bool:\n\tfacets no_gc, fuel");
    }
}

fn literal(bytes: &[u8]) -> String {
    let mut s = String::from("b\"");
    for b in bytes {
        write!(s, "\\x{b:02x}").unwrap();
    }
    s.push('"');
    s
}

mod memtable;
fn main() {
    memtable::tests();
}
