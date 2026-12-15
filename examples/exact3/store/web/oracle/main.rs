#![allow(unexpected_cfgs, dead_code, unused_imports)]
include!(env!("SW_PRIVATE"));
mod codecs;
mod slot;
use exact_store_web::native as web;
use std::fmt::Write;

include!(env!("SW_INPUT"));

fn literal(bytes: &[u8]) -> String {
    let mut s = String::from("b\"");
    for b in bytes {
        write!(s, "\\x{b:02x}").unwrap();
    }
    s.push('"');
    s
}

fn crc() {
    // src/native/crc_tests.rs and tests/checks/run.rs
    let bytes = random(1000);
    for (i, (data, split)) in (0..=9)
        .map(|s| (&b"123456789"[..], s))
        .chain([(bytes.as_slice(), 13), (bytes.as_slice(), 512)])
        .chain((0..8).flat_map(|at| {
            let b = &bytes;
            [0, 1, 7, 8, 15, 16, 31, 128, 300].map(move |n| (&b[at..at + n], n / 2))
        }))
        .enumerate()
    {
        let (a, b) = data.split_at(split);
        let want = web::crc32(&[a, b]);
        println!("@export_abi\npub fn test_sw_crc_{i}() -> bool:\n\tfacets no_gc, fuel");
        println!("\tlet first=sw_crc32(prior: 0, bytes: {})", literal(a));
        println!(
            "\tif sw_crc32(prior: first, bytes: {})!={want}: return false",
            literal(b)
        );
        if i < 10 {
            println!("\tlet c=sw_checksum(prior: 0, bytes: {})", literal(a));
            println!(
                "\treturn sw_checksum(prior: c, bytes: {})==3808858755",
                literal(b)
            );
        } else {
            println!("\treturn true");
        }
    }
}

fn main() {
    crc();
    codecs::tests();
    slot::tests();
}
