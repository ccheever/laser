#[allow(dead_code)]
#[path = "../tests/model/fixture.rs"]
mod fixture;
use exact_collection::storage::*;
use std::collections::BTreeSet;
fn main() {
    let mut ids = BTreeSet::from([0, 1, 255, 256, 65535, 65536, 0x80000000, u32::MAX]);
    for schema in [
        &fixture::SCHEMA,
        &fixture::APART_SCHEMA,
        &fixture::MIXED_SCHEMA,
        &fixture::MIXED_APART_SCHEMA,
    ] {
        ids.extend(schema.collections.iter().map(|c| c.id));
    }
    let mut x = 0xd391u32;
    for _ in 0..48 {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        ids.insert(x);
    }
    for id in ids {
        print!("{id} ");
        for b in collection_prefix(id) {
            print!("{b:02x}");
        }
        println!();
    }
}
