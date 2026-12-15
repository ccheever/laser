// Run the original public API and the linked table reader in one process.
use exact_kernel_style::StyleId;
use exact_style::SelectionTable;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::fs;
include!(concat!(env!("K_ABI"), "/fixture.rs"));
#[allow(unused_imports, dead_code)]
mod linked {
    include!(concat!(env!("K_ABI"), "/adapter.inc"));
}

fn main() {
    let (mut bytes, plan, _) = encoded(1, 0);
    let start = 40 + u32::from_le_bytes(bytes[36..40].try_into().unwrap()) as usize;
    let mut seed = 0x52ae83c6u32;
    let mut counts = [0usize; 3];
    for i in 0..1_100_000u32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let name = StyleId::ALL[(seed >> 16) as usize % StyleId::ALL.len()].name();
        let typo;
        let word = if i % 101 == 0 {
            typo = format!("{name}-{}", seed % 100);
            &typo
        } else {
            name
        };
        assert_eq!(
            exact_style::style_property(word),
            linked::style_property(word),
            "input {word:?}"
        );
        counts[0] += 1;
        let key = u64::from(seed);
        let winner = seed % 4;
        let nested = "[".repeat((seed % 5) as usize)
            + &winner.to_string()
            + &"]".repeat((seed % 5) as usize);
        let mut body=format!(r#"{{"rows":{{"{key}":{nested}}},"omitted":{{"{key}":{{"refused":"a\n{key}"}}}},"tokens":{{"0":{{"candidates":[],"tuples":[[{{"winner":{winner},"links":[]}}]]}}}}}}"#).into_bytes();
        bytes.truncate(start);
        match i % 128 {
            0 => body.clear(),
            1 => body[0] = 255,
            2 => body[1] = 1,
            3 => body.truncate(1),
            4 => body = br#"{"omitted":{"-1":0}}"#.to_vec(),
            5 => body = br#"{"omitted":true}"#.to_vec(),
            6 => body = br#"{"omitted":{"0":{"refused":false}}}"#.to_vec(),
            7 => body = b"[]".to_vec(),
            8 => body.extend_from_slice(b"\r\n\t"),
            _ => (),
        }
        bytes.extend_from_slice(&body);
        bytes.extend_from_slice(&Sha256::digest(&bytes));
        if i % 128 == 9 {
            bytes[start] ^= 1
        }
        let rust = SelectionTable::read(&bytes, &plan);
        let k = linked::SelectionTable::read(&bytes, &plan);
        counts[1] += 1;
        match (rust, k) {
            (Ok(r), Ok(l)) => {
                assert_eq!(r.selection(key), l.selection(key), "input {bytes:?}");
                let dark = seed & 1 != 0;
                assert_eq!(
                    r.token_selection(0, 0, dark),
                    l.token_selection(0, 0, dark),
                    "input {bytes:?}"
                );
                let mut rv = 0;
                let mut kv = 0;
                let r = r.omitted_counted(key, &mut rv).unwrap_err();
                let l = l.omitted_counted(key, &mut kv).unwrap_err();
                assert_eq!((r, rv), (l, kv), "input {bytes:?}");
                counts[2] += 1;
            }
            (Err(r), Err(l)) => assert_eq!(r, l, "input {bytes:?}"),
            (r, l) => panic!("input {bytes:?}, Rust {:?}, K {:?}", r.err(), l.err()),
        }
    }
    println!(
        "{}",
        json!({"property":counts[0],"install":counts[1],"row_token_and_omitted":counts[2]})
    );
}
