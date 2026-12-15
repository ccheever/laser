//! Replay every envelope.rs record through the K release build.
//!
//! usage: drive CORPUS
//!
//! Prints the number of records and those K did not match, by name and
//! code. Capacity codes (100 normalized, 101 scratch, 102 map) double
//! the workspace and retry.
include!(env!("ENVELOPE_BINDINGS"));

fn take<'a>(data: &'a [u8], i: &mut usize) -> &'a [u8] {
    let n = u32::from_le_bytes(data[*i..*i + 4].try_into().unwrap()) as usize;
    *i += 4 + n;
    &data[*i - n..*i]
}

/// The end of the record at i (layout in envelopes.py).
fn end(data: &[u8], mut i: usize) -> usize {
    take(data, &mut i);
    let op = data[i];
    i += 3;
    take(data, &mut i);
    take(data, &mut i);
    let status = data[i];
    i += 1;
    match status {
        0 if op == 3 || op == 6 => {
            take(data, &mut i);
        }
        0 => {
            take(data, &mut i);
            take(data, &mut i);
            i += 1;
            take(data, &mut i);
            let n = u32::from_le_bytes(data[i..i + 4].try_into().unwrap()) as usize;
            i += 4 + 8 * n + 1;
        }
        1 => i += 20,
        2 => {
            take(data, &mut i);
            i += 4;
            take(data, &mut i);
            i += 20;
        }
        3 => {
            take(data, &mut i);
        }
        s => panic!("status {s}"),
    }
    i
}

fn main() {
    let data = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    let (mut normalized, mut body) = (vec![0u8; 4096], vec![0u8; 4096]);
    let (mut scratch, mut map) = (vec![0u32; 1024], vec![0u64; 512]);
    let (mut i, mut cases, mut failed) = (0, 0, vec![]);
    while i < data.len() {
        let next = end(&data, i);
        let record = &data[i..next];
        let mut at = 0;
        let name = String::from_utf8(take(record, &mut at).to_vec()).unwrap();
        loop {
            let code = ffi::plan_envelope_probe(record, &mut normalized, &mut body, &mut scratch, &mut map).unwrap();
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
            assert!(normalized.len() < 1 << 24 && scratch.len() < 1 << 24 && map.len() < 1 << 24);
        }
        cases += 1;
        i = next;
    }
    println!("{{\"cases\": {cases}, \"failed\": {failed:?}}}");
}
