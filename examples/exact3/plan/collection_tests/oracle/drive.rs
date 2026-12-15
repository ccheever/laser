//! Replay every harvested record through the K release build.
//!
//! usage: drive RECORDS
//!
//! RECORDS frames each record with a u32 length (tests.py). Prints the
//! number of records and those K did not match, by name and code.
//! Capacity codes (100 normalized, 101 scratch, 102 map) double the
//! workspace and retry.
include!(env!("CTEST_BINDINGS"));

fn main() {
    let data = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    let (mut normalized, mut body) = (vec![0u8; 4096], vec![0u8; 4096]);
    let (mut scratch, mut map) = (vec![0u32; 1024], vec![0u64; 512]);
    let (mut i, mut cases, mut failed) = (0, 0, vec![]);
    while i < data.len() {
        let n = u32::from_le_bytes(data[i..i + 4].try_into().unwrap()) as usize;
        let record = &data[i + 4..i + 4 + n];
        let size = u32::from_le_bytes(record[..4].try_into().unwrap()) as usize;
        let name = String::from_utf8(record[4..4 + size].to_vec()).unwrap();
        loop {
            let code = ffi::plan_ctest_probe(record, &mut normalized, &mut body, &mut scratch, &mut map).unwrap();
            match code {
                100 => {
                    let n = normalized.len() * 2;
                    normalized.resize(n, 0);
                    body.resize(n, 0);
                }
                101 => scratch.resize(scratch.len() * 2, 0),
                102 => map.resize(map.len() * 2, 0),
                0 => break,
                code => {
                    failed.push(format!("{name}:{code}"));
                    break;
                }
            }
            assert!(normalized.len() < 1 << 28 && scratch.len() < 1 << 26 && map.len() < 1 << 26);
        }
        cases += 1;
        i += 4 + n;
    }
    println!("{{\"cases\": {cases}, \"failed\": {failed:?}}}");
}
