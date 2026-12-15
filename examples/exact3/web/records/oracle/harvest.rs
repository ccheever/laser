// Compiled as a test-only child of provenance in a scratch copy.
use super::*;
use std::os::unix::ffi::OsStrExt;
use serde_json::{json, Value};

#[test]
fn web_records_harvest() {
    let mut cases: Vec<Value> = Vec::new();
    let mut names = vec![b"assets/one.svg".to_vec(), b"app.contract".to_vec(),
                         br"assets\one.svg".to_vec(), vec![], vec![0xff, 0x80, b'a', 0xe2, 0x82],
                         "💧/é".as_bytes().to_vec()];
    let mut seed = 41u32;
    for len in 0..24 {
        names.push((0..len).map(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 24) as u8
        }).collect());
    }
    for raw in names {
        let path = Path::new(std::ffi::OsStr::from_bytes(&raw));
        cases.push(json!(["key", raw, key(path)]));
    }
    std::fs::write(std::env::var("WEB_VECTORS").unwrap(), serde_json::to_vec(&cases).unwrap()).unwrap();
}
