#[allow(dead_code)]
#[path = "abi/tables.rs"]
mod k;
use std::os::unix::ffi::OsStringExt;
use std::path::PathBuf;
fn main() {
    let n: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut seed = 7462u32;
    let mut rand = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as usize
    };
    let mut seen = 0;
    for i in 0..n {
        let mut names = vec![];
        let mut data = vec![];
        let mut paths = vec![];
        for j in 0..(i % 8) {
            let mut stem = vec![];
            let len = if i % 127 == 0 { 250 } else { rand() % 8 };
            for t in 0..len {
                let b = if t == 0 { i as u8 } else { rand() as u8 };
                stem.push(if b == 47 { 46 } else { b });
            }
            stem.extend_from_slice([b".json".as_slice(), b".JSON", b"txt", b".json"][rand() % 4]);
            let first = data.len() as u32;
            data.extend_from_slice(&stem);
            names.push(k::CliGraphWord {
                first,
                last: data.len() as u32,
            });
            paths.push((j as u32, PathBuf::from(std::ffi::OsString::from_vec(stem))));
        }
        let mut order = vec![u32::MAX; names.len()];
        let count = k::cli_graph_table_order(&data, &names, &mut order).unwrap();
        let expected: Vec<u32> = include!("tables_pin.in");
        assert_eq!(count, expected.len() as i64, "case {i} {data:?} {names:?}");
        assert_eq!(
            &order[..count as usize],
            expected,
            "case {i} {data:?} {names:?}"
        );
        seen += 1;
    }
    println!("{{\"tables\":{seen}}}");
}
