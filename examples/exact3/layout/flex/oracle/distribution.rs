// Recorded separately from the test traces. Each answer is recomputed with
// the stock distribution.rs methods on the original row order and CSS words.
use crate::geometry::U;
use crate::stock::{factor, PhaseShares, Resolution, Target};
use exact_layout_unit::FlexItem;
use std::collections::BTreeSet;
use std::io::{BufWriter, Write};

fn css(base: u64, min: u64, max: u64, grow: u64, shrink: u64) -> FlexItem {
    FlexItem {
        base: U::from_raw(base as i32),
        min: U::from_raw(min as i32),
        max: U::from_raw(max as i32),
        grow: f32::from_bits(grow as u32),
        shrink: f32::from_bits(shrink as u32),
    }
}

fn line(out: &mut impl Write, r: &[u64]) {
    let cap = r[1] as i64;
    let grow = r[2] != 0;
    assert_eq!((r.len() - 3) % 6, 0);
    let mut items: Vec<_> = r[3..]
        .chunks_exact(6)
        .map(|v| {
            let mut t = Target::new(css(v[0], v[1], v[2], v[3], v[4]));
            t.through = f64::from_bits(v[5]);
            t
        })
        .collect();
    let n = u32::try_from(items.len()).unwrap();
    let mut s = Resolution::new(cap, grow);
    let mut steps = 0u32;
    let mut digest = 0u64;
    loop {
        steps += 1;
        let done = s.step(&mut items);
        digest = digest
            .wrapping_mul(0x100000001b3)
            .wrapping_add(s.remainder() as u64);
        if done {
            break;
        }
        assert!(steps < (n + 1) * (3 * n + 6));
    }
    out.write_all(&cap.to_le_bytes()).unwrap();
    for word in [grow as u32, n, steps, 0] {
        out.write_all(&word.to_le_bytes()).unwrap();
    }
    out.write_all(&digest.to_le_bytes()).unwrap();
    for (v, t) in r[3..].chunks_exact(6).zip(items) {
        for &word in &v[..5] {
            out.write_all(&(word as u32).to_le_bytes()).unwrap();
        }
        out.write_all(&t.size.raw().to_le_bytes()).unwrap();
        out.write_all(&v[5].to_le_bytes()).unwrap();
        out.write_all(&t.through.to_bits().to_le_bytes()).unwrap();
    }
}

pub fn write(mut cases: BTreeSet<Vec<u64>>) {
    for bits in [
        0, 1, 0x80000000, 0x7f7fffff, 0x7f800000, 0xff800000, 0x7fc00001, 0x3f800000,
    ] {
        cases.insert(vec![7, bits, 0, 0]);
    }
    for n in [i64::MIN, -7, -1, 0, 1, 7, i64::MAX] {
        for (w, t) in [(0f64, 0f64), (1., 1.), (1., 2.), (1., 3.)] {
            cases.insert(vec![8, n as u64, w.to_bits(), t.to_bits()]);
        }
    }
    for base in [i32::MIN, -1, 0, 1, i32::MAX] {
        for (min, max) in [(0, -1), (5, 2), (-8, 1), (0, i32::MAX)] {
            cases.insert(vec![9, base as u64, min as u64, max as u64]);
        }
    }
    let mut seed = 0x93a1u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed >> 32
    };
    for n in 0..128 {
        let mut r = vec![10, (next() as i32) as u64, n % 2];
        for _ in 0..n % 17 {
            r.extend([next(), next(), next(), next(), next(), 0]);
        }
        cases.insert(r);
    }
    let mut scalar = BufWriter::new(std::fs::File::create("weights.bin").unwrap());
    let mut lines = BufWriter::new(std::fs::File::create("lines.bin").unwrap());
    for r in cases {
        if r[0] == 10 {
            line(&mut lines, &r);
            continue;
        }
        let [tag, a, b, c] = r[..] else {
            panic!("bad scalar")
        };
        let answer = match tag {
            7 => factor(f32::from_bits(a as u32)).to_bits(),
            8 => PhaseShares::new(a as i64).next(f64::from_bits(b), f64::from_bits(c)) as u64,
            9 => Target::new(css(a, b, c, 0, 0)).hypothetical().raw() as u64,
            _ => unreachable!(),
        };
        for v in r.into_iter().chain([answer]) {
            scalar.write_all(&v.to_le_bytes()).unwrap();
        }
    }
    scalar.flush().unwrap();
    lines.flush().unwrap();
}
