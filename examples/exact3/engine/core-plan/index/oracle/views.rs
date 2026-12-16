// Differential checks for raw loans whose malformed forms Rust's typed API excludes.
extern crate alloc;
mod stock {
    include!(concat!(env!("RUST_TREE"), "/engine/core-plan/src/lists/index/geometry.rs"));
}
#[allow(unused_imports)]
mod native {
    include!(concat!(env!("OUT_DIR"), "/idx.rs"));
}
use native::ffi::*;

fn main() {
    let mut seed = 0x7dec_2f3b_b035_72aa_u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let mut invalid = 0;
    let mut short = 0;
    let mut calls = 0;
    for case in 0..1_000_000 {
        let x = next();
        let mut bytes = [0; 64];
        for block in bytes.chunks_exact_mut(8) {
            block.copy_from_slice(&next().to_le_bytes())
        }
        let data = &mut bytes[..(x % 65) as usize];
        if x & 256 != 0 {
            for b in data.iter_mut() {
                *b &= 127;
            }
        }
        if case % 5 == 0 && data.len() >= 5 {
            data[..5].copy_from_slice("🦀\0".as_bytes());
        }
        let code = 3 + (x as u32 & 1);
        let mut output = [0xa5; 128];
        let cap = next() as usize % 129;
        let n = cp_index_format_error(code, data, &mut output[..cap]).unwrap();
        match std::str::from_utf8(data) {
            Ok(text) => {
                let error = if code == 3 {
                    stock::IndexError::DuplicateKey(text.to_owned())
                } else {
                    stock::IndexError::UnknownKey(text.to_owned())
                };
                let expected = error.to_string();
                assert_eq!(n, expected.len() as u64, "case {case} {data:?}");
                if cap >= expected.len() {
                    assert_eq!(&output[..expected.len()], expected.as_bytes(), "case {case} {data:?}");
                } else {
                    assert_eq!(output, [0xa5; 128], "case {case} {data:?}");
                    short += 1;
                }
            }
            Err(_) => {
                assert_eq!(n, 0, "case {case} {data:?}");
                invalid += 1;
            }
        }
        let size = data.len() as u32;
        let a = next() as u32 % 66;
        let b = next() as u32 % 66;
        let i = next() as u32 % 3;
        let pair = [a, b];
        let moves = [a, next() as u32, b, next() as u32];
        let expected = if i == 0 && a <= size {
            a as u64
        } else if i == 1 && a <= b && b <= size {
            ((a as u64) << 32) | (b-a) as u64
        } else {
            u64::MAX
        };
        assert_eq!(cp_index_key_span(&pair, size, i).unwrap(), expected, "{case} {pair:?} {size} {i}");
        assert_eq!(cp_index_rejected_key(9, &moves, size, i as u64).unwrap(), expected, "{case} {moves:?} {size} {i}");

        let mut words = [0; 72];
        let rows = (x >> 16) as usize % 10;
        let base = 1 << (next() % 4);
        let len = 4 * (1 + rows + base) - case % 2;
        words[0] = rows as u64;
        let mut offsets = [0; 6];
        let mut result = [0; 3];
        let row = next() as usize % (rows+1);
        let p = 3 + rows + 3 * row;
        words[p..p+3].copy_from_slice(&[next(), next(), next()]);
        let loan = &words[..len.min(words.len())];
        let ok = rows <= base && len % 4 == 0 && len <= words.len();
        assert_eq!(cp_index_decode(loan, &mut offsets).unwrap(), ok, "{case} {loan:?}");
        if ok {
            let sums = 3 + 4 * rows;
            assert_eq!(offsets.map(|v| v as usize), [rows,base,rows+3,sums,sums+2*base,len-1], "{case} {loan:?}");
        }
        assert_eq!(cp_index_decode_row(loan, row as u32, &mut result).unwrap(), ok && row < rows, "{case} {row} {loan:?}");
        if ok && row < rows {
            assert_eq!(result, words[p..p+3], "{case} {row} {loan:?}");
        }
        calls += 1;
    }
    assert!(short > 0 && invalid > 0);
    println!("{calls} loan cases {invalid} invalid UTF-8 {short} short outputs");
}
