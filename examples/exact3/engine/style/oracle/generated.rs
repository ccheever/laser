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

// Generate raw JSON to retain duplicate keys and distinct numeric spellings.
fn mixed(seed: u32) -> (String, String) {
    let atoms = [
        "null",
        "false",
        "true",
        "-1",
        "4294967296",
        "-0",
        "0e0",
        "18446744073709551616",
        "1.0",
        "-1e-7",
        "[]",
        "{}",
        r#""\b""#,
        r#""\u0301""#,
        r#""\u001f\n""#,
        r#""雪""#,
    ];
    let x = atoms[((seed >> 8) & 15) as usize];
    let y = atoms[((seed >> 16) & 15) as usize];
    let range = r#"["f",0,1,1,1,1,2]"#;
    let mut applying = range.to_string();
    let chain = match (seed >> 24) % 12 {
        0 => format!(r#"{{"token":{x},"declaration":{y}}}"#),
        1 => format!(r#"{{"zzz_{seed}":1,"aaa":2,"alias":{x}}}"#),
        2 => format!(r#"{{"dial":{y},"token":{x},"token":"t"}}"#),
        3 => format!(r#"{{"refused":"{seed}"}}"#),
        4 => format!(r#"["t",{range},{x},{y}]"#),
        5 => format!(r#"{{"alias":{{"file":{x},"col":{y}}},"z":1}}"#),
        6 => format!(r#"{{"z":1,"b":{x},"a_{seed}":0}}"#),
        7 => format!(r#"{{"applying":[],"kind":{x}}}"#),
        n => {
            if n == 8 {
                applying = format!(r#"{{"file":"a","start":{x},"end":{y},"col":{seed}}}"#);
            }
            if n == 9 {
                applying = format!(r#"["f",{x},{y},1,1,1,2]"#);
            }
            if n == 10 {
                applying = format!(r#"{{"end_col":{x},"start":{y},"file":0}}"#);
            }
            format!(
                r#"{{"token":"{seed}","applying":{applying},"declaration":{range},"alias":{range},"dial":"d","kind":"color","value":"inherit"}}"#
            )
        }
    };
    let program = match (seed >> 12) % 5 {
        0 => format!("[{},{}]", seed & 255, 256u64 + u64::from(seed)),
        1 => format!("[0,{x}]"),
        2 => format!(r#""{seed}""#),
        3 => "null".into(),
        _ => format!("[255,1,{y}]"),
    };
    (chain, program)
}

fn debug_text() -> usize {
    let mut count = 0;
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        let text = c.to_string();
        let s = serde_json::to_vec(&json!([["f", text]])).unwrap();
        let mut b = [0; 64];
        let mut t = [0; 64];
        let n = linked::ffi::es_parse(&s, &mut b, &mut t).unwrap();
        assert_ne!(n, 0, "input {c:?}");
        let mut dst = [0; 128];
        let m = linked::ffi::es_ranges_error(&b, &t, 4, &mut dst).unwrap();
        let expected = format!("invalid type: string {text:?}, expected u32");
        assert_eq!(
            dst.get(..m as usize),
            Some(expected.as_bytes()),
            "input {c:?}"
        );
        count += 1;
    }
    count
}

fn main() {
    let (mut bytes, plan, _) = encoded(1, 0);
    let start = 40 + u32::from_le_bytes(bytes[36..40].try_into().unwrap()) as usize;
    let mut seed = 0x52ae83c6u32;
    let mut counts = [0usize; 5];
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
        let (chain, program) = mixed(seed);
        let mut body=format!(r#"{{"rows":{{"{key}":{nested}}},"program":{program},"omitted":{{"4294967296":{{"refused":false}},"4294967296":{chain},"{key}":{{"refused":"a\n{key}"}}}},"tokens":{{"0":{{"candidates":[],"tuples":[[{{"winner":{winner},"links":[]}}]]}}}}}}"#).into_bytes();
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
                assert_eq!(
                    r.omitted_counted(4294967296, &mut rv),
                    l.omitted_counted(4294967296, &mut kv),
                    "input {}",
                    String::from_utf8_lossy(&body)
                );
                assert_eq!(rv, kv, "input {}", String::from_utf8_lossy(&body));
                counts[3] += 1;
                let original = r.selection_program().err().expect("malformed program");
                assert_eq!(
                    Some(original),
                    l.selection_program().err(),
                    "input {}",
                    String::from_utf8_lossy(&body)
                );
                counts[4] += 1;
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
        json!({"property":counts[0],"install":counts[1],"row_token_and_omitted":counts[2],"mixed_chains":counts[3],"program_errors":counts[4],"range_debug":debug_text()})
    );
}
