include!("abi/lists.rs");
use std::fs;
fn main() {
    let mut plans = 0;
    let mut replies = 0;
    let mut mismatches = 0;
    for entry in fs::read_dir("traces").unwrap() {
        let path = entry.unwrap().path();
        let data = fs::read(&path).unwrap();
        let len = u32::from_le_bytes(data[4..8].try_into().unwrap()) as usize;
        let (a, s) = data.split_at(data.len() - len);
        let words = a
            .chunks_exact(4)
            .map(|w| u32::from_le_bytes(w.try_into().unwrap()))
            .collect::<Vec<_>>();
        let (d, mut calls) = words[2..].split_at(words[0] as usize);
        let mut dst = vec![0; d.len() * 2 + 100 + d[3] as usize + d[6] as usize];
        plans += 1;
        while !calls.is_empty() {
            let (op, id, arg, n) = (calls[0], calls[1], calls[2], calls[3] as usize);
            let (expected, rest) = calls[4..].split_at(n);
            let len = cp_lists_query(d, s, op, id, arg, &mut dst).unwrap() as usize;
            if n != len || expected != &dst[..n] {
                if mismatches < 10 {
                    eprintln!(
                        "{path:?} {op} {id} arg={arg}: expected {expected:?} got {len} {:?}",
                        &dst[..n]
                    );
                }
                mismatches += 1;
            }
            calls = rest;
            replies += 1;
        }
    }
    println!("{plans} {replies} {mismatches}");
    assert!(plans > 0 && replies > 0 && mismatches == 0);
}
