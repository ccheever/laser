// Each arm calls a generated binding in the native archive at run time.
// The driver derives the dispatch table from the actual ABI signatures.
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader};

fn main() {
    let file = std::fs::File::open(std::env::args_os().nth(1).unwrap()).unwrap();
    let mut counts = BTreeMap::<String,usize>::new();
    for (i, line) in BufReader::new(file).lines().enumerate() {
        let (name, data, ok, text): (String, Vec<u8>, Option<bool>, String) =
            serde_json::from_str(&line.unwrap()).unwrap();
        let text = if name == "materialize" || (name == "add_sources" && ok == Some(true) && data[9] == 7) {
            (0..text.len()).step_by(2).map(|i|u8::from_str_radix(&text[i..i+2],16).unwrap()).collect::<Vec<_>>()
        } else { text.into_bytes() };
        let s = data.as_slice();
        let mut capacity = s.len().max(128);
        loop {
            let mut dst = vec![0u8; capacity];
            let mut work = vec![0u8; capacity];
            let mut cache = vec![0u8; capacity];
            let mut tape = vec![0u32; capacity];
            let result = match name.as_str() {
                // DISPATCH
                _ => panic!("missing K entry {name}"),
            }.expect("K binding trap");
            if result == -1 {
                let next = capacity.saturating_mul(2).min(u32::MAX as usize);
                assert!(next > capacity, "schema output exceeds ABI");
                capacity = next;
                continue;
            }
            let n = i64::try_from(text.len()).unwrap();
            let expected = match ok { Some(true) => n, Some(false) => -3-n, None => -2 };
            assert_eq!(result, expected, "{i} {name}");
            assert_eq!(&dst[..text.len()], text.as_slice(), "{i} {name}");
            *counts.entry(name).or_default() += 1;
            break;
        }
    }
    println!("{}", serde_json::to_string(&counts).unwrap());
}
