//! @ref LLP 0049.017.010.001#byte-inputs-and-register-schedules
#![allow(dead_code)]
use ibex_bc::decode_inst;
use std::hint::black_box;
#[path = "decode.rs"]
mod k;
mod samples;
mod walk;
use k::{LaserError, LaserMutSlice, LaserSlice};
use walk::{ABSENT, WIDTH};

macro_rules! entries {
    ($($id:literal => $name:ident),*) => {
        unsafe extern "C" {
            $(fn $name(src: LaserSlice<u8>, dst: LaserMutSlice<u32>, sizes: LaserSlice<u8>,
                out: *mut u64) -> u32;)*
            fn trial_limited(src: LaserSlice<u8>, dst: LaserMutSlice<u32>, out: *mut u64) -> u32;
        }
        // Keep one direct call site per arm, including the matched Rust control.
        fn apply(id: usize, code: &[u8], pcs: &mut [u32], sizes: &[u8]) -> u64 {
            let a = view(code);
            let b = LaserMutSlice { ptr: pcs.as_mut_ptr(), len: pcs.len().try_into().unwrap() };
            let c = view(sizes);
            let mut answer = u64::MAX;
            // SAFETY: the output borrows are exclusive and live. Inputs may overlap.
            let status = unsafe {
                match id {
                    $($id => $name(a,b,c,&mut answer),)*
                    21 => trial_limited(a,b,&mut answer),
                    22 => return walk::limited(code,pcs),
                    23 => return k::advancing_last(code,pcs).unwrap(),
                    24 => return typed(code,pcs),
                    _ => unreachable!(),
                }
            };
            LaserError::from_status(status).unwrap();
            answer
        }
        const NAMES: [&str;25] = [$(stringify!($name),)*"limit_abi","limited","advancing","typed"];
    }
}

entries!(
    0 => k000_walk,
    1 => k001_walk,
    2 => k010_walk,
    3 => k011_walk,
    4 => k100_walk,
    5 => k101_walk,
    6 => k110_walk,
    7 => k111_walk,
    8 => joined_walk, 9 => matched_walk, 10 => portable_walk, 11 => capacity_walk,
    12 => flags_walk, 13 => moved_walk,
    14 => saved_walk, 15 => recover_walk, 16 => recover_u32, 17 => recover_usize,
    18 => twice_walk, 19 => pair_walk, 20 => twice_u32
);

fn view(s: &[u8]) -> LaserSlice<u8> {
    LaserSlice {
        ptr: s.as_ptr(),
        len: s.len().try_into().unwrap(),
    }
}

fn typed(code: &[u8], pcs: &mut [u32]) -> u64 {
    let mut pc = 0;
    let mut saved = ABSENT;
    for dst in pcs {
        if pc == code.len() {
            break;
        }
        let Ok(op) = decode_inst(code, pc) else {
            return ABSENT;
        };
        *dst = op.pc as u32;
        saved = op.pc as u64;
        pc += op.len as usize;
    }
    if pc == code.len() { saved } else { ABSENT }
}

// Independent end test for arbitrary tables, including widths above 15.
fn reference(code: &[u8], pcs: &mut [u32], sizes: &[u8]) -> u64 {
    if sizes.len() != 256 {
        return ABSENT;
    }
    let mut cursor = 0;
    let mut saved = ABSENT;
    for dst in pcs {
        let Some(&byte) = code.get(cursor) else {
            break;
        };
        let end = cursor + usize::from(sizes[byte as usize]);
        if end == cursor || end > code.len() {
            return ABSENT;
        }
        *dst = cursor as u32;
        saved = cursor as u64;
        cursor = end;
    }
    if cursor == code.len() { saved } else { ABSENT }
}

fn check(code: &[u8], cap: usize, sizes: &[u8], ibex: bool) {
    let mut expected = vec![0xdeadbeef; cap + 2];
    let answer = if ibex {
        typed(code, &mut expected[1..=cap])
    } else {
        reference(code, &mut expected[1..=cap], sizes)
    };
    for i in 0..if ibex { NAMES.len() } else { NAMES.len() - 4 } {
        let mut got = vec![0xdeadbeef; cap + 2];
        let x = apply(i, code, &mut got[1..=cap], sizes);
        assert_eq!(x, answer, "{} cap {cap}", NAMES[i]);
        assert_eq!(got, expected, "{} cap {cap}", NAMES[i]);
    }
}

fn main() {
    let mut tests = 0;
    for b in 0..=255 {
        let mut data = [1; 258];
        data[0] = b;
        data[1] = b;
        for cap in [0, 1, 2, 3, 258] {
            check(&[1, b], cap, &WIDTH, true);
            check(&data[1..], cap, &[b; 256], false);
            tests += 2;
        }
    }
    // Distinct widths above 15, two complete steps and a third which
    // fits only in the longer prefix. Both outputs retain guard cells.
    let mut mixed = [0; 256];
    mixed[255] = 17;
    mixed[2] = 201;
    mixed[7] = 37;
    let mut code = [0; 255];
    code[0] = 255;
    code[17] = 2;
    code[218] = 7;
    for end in [16, 17, 218, 254, 255] {
        for cap in 0..=4 {
            check(&code[..end], cap, &mixed, false);
            tests += 1;
        }
    }
    let same = [1; 257];
    for n in [0, 1, 255, 256, 257] {
        check(&same[..1], 4, &same[1..][..n.min(256)], false);
        check(&same[..4], 4, &same[..n], false);
        check(&[], 4, &same[..n], false);
        tests += 3;
    }
    let mut groups = Vec::new();
    for path in std::env::args().skip(1) {
        let data = std::fs::read(&path).unwrap();
        let module = ibex_bc::verify_module_header(&data).unwrap();
        let mut cases = Vec::new();
        for i in 0..module.header.num_functions {
            let src = module
                .function_code(&module.function_meta(i).unwrap())
                .unwrap();
            let n = ibex_bc::decode_all(src).unwrap().len();
            for cap in [0, n / 2, n.saturating_sub(1), n, n + 1] {
                check(src, cap, &WIDTH, true);
                tests += 1;
            }
            cases.push((src.to_vec(), n));
        }
        let name = std::path::Path::new(&path)
            .file_stem()
            .unwrap()
            .to_str()
            .unwrap();
        groups.push((name.to_owned(), cases));
    }
    eprintln!("{tests} comparisons per supplied-table arm, all passed");
    for (name, inputs) in groups {
        let rows: usize = inputs.iter().map(|(_, n)| n).sum();
        for mode in ["full", "half"] {
            let mut batches: Vec<_> = inputs
                .iter()
                .map(|(code, n)| {
                    (
                        code.as_slice(),
                        vec![77; if mode == "full" { *n } else { n / 2 }],
                    )
                })
                .collect();
            let words: usize = batches.iter().map(|(_, buf)| buf.len()).sum();
            eprintln!(
                "{name}-{mode} {} functions {rows} rows {words} scratch words",
                batches.len()
            );
            samples::paired(
                &format!("{name}-{mode}"),
                (4_000_000 / rows).max(1),
                NAMES,
                |i| {
                    for (code, buf) in &mut batches {
                        black_box(apply(
                            i,
                            black_box(*code),
                            black_box(buf),
                            black_box(&WIDTH),
                        ));
                        black_box(&buf);
                    }
                },
            );
        }
    }
}
