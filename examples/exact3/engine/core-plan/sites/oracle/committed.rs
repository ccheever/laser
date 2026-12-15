// Built both as a unit test of the adapter and against the audit mutant.
use crate::sites_abi::k;
use std::collections::BTreeSet;

#[test]
fn committed_replies() {
    let mut different = BTreeSet::new();
    let mut seen = BTreeSet::new();
    for line in include_str!("sample.hex").lines() {
        let bytes: Vec<_> = line
            .as_bytes()
            .chunks_exact(2)
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect();
        let size = u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
        let length = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
        let (words, code) = bytes[8..].split_at(bytes.len() - 8 - length);
        let ints: Vec<_> = words
            .chunks_exact(4)
            .map(|w| u32::from_le_bytes(w.try_into().unwrap()))
            .collect();
        let (p, mut requests) = ints.split_at(size);
        let mut dst = vec![0; 2 * p.len() + 16];
        while !requests.is_empty() {
            let [op, id, a, b, n] = requests[..5].try_into().unwrap();
            let (expected, rest) = requests[5..].split_at(n as usize);
            requests = rest;
            seen.insert(op);
            dst[..expected.len()].fill(0xabababab);
            let status = k::cp_sites_query(p, code, op, id, a, b, &mut dst);
            if status != Ok(0) || &dst[..expected.len()] != expected {
                different.insert(op);
            }
        }
    }
    assert_eq!(seen, (1..=36).collect());
    assert!(different.is_empty(), "differing operations {different:?}");
}
