use super::{op, Op};

pub fn boundaries() -> Vec<Vec<u32>> {
    let header = vec![0x07230203, 0x10000, 0, 9, 0];
    let mut cases = vec![header[..4].to_vec()];
    for (bound, signed, unsigned, existing) in [
        (9, 1, 2, None),
        (0, 1, 2, None),
        (u32::MAX, 1, 2, None),
        (9, 1, 2, Some(0)),
        (9, 0, 2, None),
        (9, 1, 0, None),
        (9, 2, 2, None),
        (9, 1, 2, Some(u32::MAX)),
        (9, u32::MAX, 2, None),
        (9, 1, u32::MAX, None),
    ] {
        let mut w = header.clone();
        w[3] = bound;
        w.extend(op(Op::TypeInt, &[signed, 32, 1]));
        w.extend(op(Op::TypeInt, &[unsigned, 32, 0]));
        w.extend(op(Op::TypeVector, &[3, unsigned, 2]));
        w.extend(op(Op::Constant, &[signed, 4, 1]));
        if let Some(id) = existing {
            w.extend(op(Op::Constant, &[unsigned, id, 1]));
        }
        w.extend(op(Op::ConstantComposite, &[3, 5, 4, 4]));
        cases.push(w);
    }
    // M7: type 0 has not been declared. The same vector after an
    // explicit unsigned declaration of 0 must instead be recognized.
    let mut w = header.clone();
    w.extend(op(Op::TypeInt, &[1, 32, 1]));
    w.extend(op(Op::TypeVector, &[3, 0, 2]));
    w.extend(op(Op::Constant, &[1, 4, 1]));
    w.extend(op(Op::ConstantComposite, &[3, 5, 4, 4]));
    cases.push(w);
    cases
}

use super::{adapter, ffi, match_coordinate_type};
use std::time::Instant;

pub fn grammar(n: usize) {
    let mut state = 0x6d4b_e5d9_4c3a_b8dfu64;
    let mut next = |limit| {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        (state >> 32) as u32 % limit
    };
    let mut done = 0;
    for i in 0..n {
        let bound = [0, u32::MAX, 8, 9, 10, 11][next(6) as usize];
        let mut w = vec![0x07230203, 0x10000, 0, bound, 0];
        // Deliberately overlap type ids and reuse zero. Some cases
        // start with a connected declaration chain, others are free.
        if i % 4 == 0 {
            let (s, u, v, c) = (next(8), next(8), next(8), next(8));
            w.extend(op(Op::TypeInt, &[s, 32, 1]));
            w.extend(op(Op::TypeInt, &[u, 32, 0]));
            w.extend(op(Op::TypeVector, &[v, u, 2]));
            w.extend(op(Op::Constant, &[s, c, 1]));
            if i % 8 == 0 {
                w.extend(op(Op::Constant, &[u, next(8), 1]));
            }
            w.extend(op(Op::ConstantComposite, &[v, next(8), c, c]));
        }
        for _ in 0..next(25) {
            match next(5) {
                0 => w.extend([262165, next(8), 16 + 16 * next(2), next(3)]),
                1 => w.extend([262167, next(8), next(8), next(5)]),
                2 => w.extend([262187, next(8), next(8), next(3)]),
                3 => {
                    let size = 3 + next(5);
                    w.push((size << 16) | 44);
                    w.extend((1..size).map(|_| next(8)));
                }
                _ => {
                    let size = 1 + next(6);
                    w.push((size << 16) | next(60));
                    w.extend((1..size).map(|_| next(8)));
                }
            }
        }
        let mut expected = w.clone();
        match_coordinate_type(&mut expected);
        let mut short = w.clone();
        short.resize(w.len() + 4, 0);
        let count = ffi::gb_coordinate(&mut short, w.len() as u32).unwrap();
        short.truncate(count as usize);
        assert_eq!(short, expected, "short {i} {w:?}");
        let mut segmented = w.clone();
        adapter::segmented(&mut segmented, 1 + i % 63);
        assert_eq!(segmented, expected, "stream {i} {w:?}");
        done += 1;
    }
    println!("coordinate_declarations {done}");
    println!("streamed_declarations {done}");
}

pub fn growth() {
    for (n, m) in [(20_000u32, 20_000u32), (200_000, 65_532)] {
        let mut w = vec![0x07230203, 0x10000, 0, n + 6, 0];
        w.extend(op(Op::TypeInt, &[1, 32, 1]));
        w.extend(op(Op::TypeInt, &[2, 32, 0]));
        w.extend(op(Op::TypeVector, &[3, 2, 2]));
        for id in 4..n + 4 {
            w.extend([262187, 1, id, 1]);
        }
        w.extend([((m + 3) << 16) | 44, 3, n + 4]);
        w.extend(std::iter::repeat_n(n + 3, m as usize));
        let mut expected = w.clone();
        let start = Instant::now();
        match_coordinate_type(&mut expected);
        let rust = start.elapsed();
        let mut actual = w.clone();
        let start = Instant::now();
        adapter::match_coordinate_type(&mut actual);
        let short = start.elapsed();
        assert_eq!(actual, expected);
        let mut stream = w.clone();
        let start = Instant::now();
        adapter::segmented(&mut stream, 4096);
        let segmented = start.elapsed();
        assert_eq!(stream, expected);
        eprintln!("{n} constants, {m} components: Rust {rust:?}, K {short:?}, stream {segmented:?}");
        println!("{} {n} {m} {}", w.len(), expected.len());
    }
}
