use super::*;
use std::collections::BTreeMap;
include!("reference.rs");

fn map(keys: &[&str]) -> BTreeMap<String, u8> {
    keys.iter().map(|s| (s.to_string(), 0)).collect()
}
fn encode(map: &BTreeMap<String, u8>) -> Vec<u8> {
    let mut b = vec![];
    for key in map.keys() {
        b.extend_from_slice(&(key.len() as u32).to_le_bytes());
        b.extend_from_slice(key.as_bytes());
    }
    b
}
pub fn emit() {
    for t in [
        -10000001i64,
        -10000000,
        -9999999,
        -1,
        0,
        1,
        9999999,
        10000000,
        10000001,
        116444736000000000,
        133000000000000000,
    ] {
        let (sec, ns) = timestamp(t);
        let mut out = [0; 2];
        assert!(xtc::xtc_cache_timestamp(t, &mut out).unwrap());
        assert_eq!(out, [sec, ns]);
        println!("{}", json!(["timestamp", t, sec, ns]));
    }
    let sets: &[&[&str]] = &[
        &[],
        &["a"],
        &["b"],
        &["a", "b"],
        &["a", "c"],
        &["c", "φ"],
        &[".", "a", "b", "c", "d"],
    ];
    for a in sets {
        for b in sets {
            let (a, b) = (map(a), map(b));
            let error = names(&a, &b).err().map(|e| (e.code, e.reason));
            let (ah, bh) = (encode(&a), encode(&b));
            let code = xtc::xtc_cache_names(&ah, &bh).unwrap();
            let actual = if code == 0 {
                None
            } else {
                let (bytes, what) = match code >> 32 {
                    1 => (&ah, "is extra"),
                    2 => (&bh, "is absent"),
                    _ => panic!(),
                };
                let p = code as u32 as usize;
                let n = u32::from_le_bytes(bytes[p..p + 4].try_into().unwrap()) as usize;
                let name = std::str::from_utf8(&bytes[p + 4..p + 4 + n]).unwrap();
                Some(("toolchain.manifest-mismatch", format!("{name} {what}")))
            };
            assert_eq!(actual, error);
            println!("{}", json!(["names", ah, bh, code, error]));
        }
    }
}
