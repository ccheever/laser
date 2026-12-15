use super::{store, Place};
use std::io::Write;

// Each step records the public effects on one kind. No private slab
// operations are exposed to the Rust oracle.
pub fn trace() {
    let mut out = std::fs::File::create(std::env::var("PAGE_VECTORS").unwrap()).unwrap();
    for (rows, count) in [(64, 1), (512, 4096), (64, 130), (512, 513)] {
        let mut s = store(rows, count);
        let mut capture = None;
        let mut replaced = None;
        let mut ops = vec![0];
        // tests/store.rs repeatedly retains the new table before releasing
        // the previous capture. Only the first write to each shared page copies.
        for _ in 0..13 {
            ops.extend([1, 0]);
        }
        ops.extend([2, 0, 1, 3, 1, 4, 2, 1, 1, 0, 1, 2]);
        let mut seed = 1183004;
        for _ in 0..48 {
            ops.push(super::super::next(&mut seed) % 5);
        }
        ops.extend([2, 4, 1]);
        writeln!(out, "start,{rows},{count},{}", ops.len()).unwrap();
        for op in ops {
            s.work().reset();
            match op {
                0 => capture = Some(s.capture()),
                1 => {
                    for i in 0..count {
                        s.require_mut::<Place>(s.at(i).unwrap()).0 += 1;
                    }
                }
                2 => drop(capture.take()),
                3 => {
                    if let Some(ref held) = capture {
                        replaced = Some(s.install(held));
                    }
                }
                4 => drop(replaced.take()),
                _ => unreachable!(),
            }
            let c = s.work().counters();
            writeln!(
                out,
                "step,{op},{},{},{}",
                c.pages_copied(),
                c.pages_allocated(),
                c.bytes_copied()
            )
            .unwrap();
        }
    }
}
