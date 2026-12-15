// Preserve bit patterns, especially -0.0, before the final integer cast.
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;

fn ordered(x: u64) -> u64 {
    if x >> 63 != 0 {
        !x
    } else {
        x ^ (1 << 63)
    }
}

pub fn write() {
    let mut inputs = BTreeSet::new();
    for r in std::fs::read("weights.bin").unwrap().chunks_exact(40) {
        let word = |i: usize| u64::from_le_bytes(r[i..i + 8].try_into().unwrap());
        if word(0) == 8 && f64::from_bits(word(16)) != 0.0 {
            let ratio = f64::from_bits(word(16)) / f64::from_bits(word(24));
            inputs.insert((word(8) as i64 as f64 * ratio).to_bits());
        }
    }
    for x in [0.0_f64, 0.5, 1., 1.5, 2.5, 4503599627370496., f64::MAX] {
        for v in [x.next_down(), x, x.next_up()] {
            inputs.insert(v.to_bits());
            inputs.insert((-v).to_bits());
        }
    }
    let mut file = std::io::BufWriter::new(std::fs::File::create("integral.bin").unwrap());
    let mut counts = [BTreeMap::new(), BTreeMap::new()];
    for raw in inputs {
        let x = f64::from_bits(raw);
        file.write_all(&raw.to_le_bytes()).unwrap();
        for (i, (expected, platform)) in [(libm::round(x), x.round()), (libm::trunc(x), x.trunc())]
            .into_iter()
            .enumerate()
        {
            let a = expected.to_bits();
            let b = platform.to_bits();
            file.write_all(&a.to_le_bytes()).unwrap();
            *counts[i]
                .entry(ordered(a).abs_diff(ordered(b)))
                .or_insert(0u64) += 1;
        }
    }
    for (name, bins) in ["round", "trunc"].into_iter().zip(counts) {
        for (distance, n) in bins {
            println!("{name} {distance} {n}");
        }
    }
}
