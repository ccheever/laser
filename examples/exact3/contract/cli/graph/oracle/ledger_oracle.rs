#[path = "abi/ledger.rs"]
#[allow(dead_code)]
mod k;
use std::collections::HashMap;
use std::os::unix::ffi::OsStringExt;
use std::path::PathBuf;

fn main() {
    let n: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut seed = 0xdea7_0002u32;
    let mut rand = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as usize
    };
    let mut cache = HashMap::new();
    let mut index = k::CliGraphIndex::default();
    let mut rows = [k::CliGraphEntry::default(); 64];
    let mut bytes = [0u8; 64 * 256];
    let mut seen = 0;
    for i in 0..n {
        if i % 64 == 0 {
            cache.clear();
            index = Default::default()
        }
        let mut path = vec![b'/', b'x'];
        if i % 7 == 0 {
            path.resize(255, b'x');
            path.push(if i as u8 == 47 { 0 } else { i as u8 });
        } else {
            path.push((rand() % 19) as u8);
        }
        let key = PathBuf::from(std::ffi::OsString::from_vec(path.clone()));
        let insert = rand() % 3 != 0;
        let expected: i64 = include!("ledger_pin.in");
        let result = k::cli_graph_cache_slot(&path, insert, &mut index, &mut bytes, &mut rows);
        assert_eq!(result, Ok(expected), "case {i} {path:?} {insert} {index:?}");
        assert_eq!(index.count as usize, cache.len(), "case {i}");
        seen += 1;
    }
    println!("{{\"ledger\":{seen}}}");
}
