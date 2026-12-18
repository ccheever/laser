//! @ref LLP 0049.017.008#revision — derive answers without subviews or two calls.
use std::fs::File;
use std::io::{BufWriter, Write};

fn words(data: &[u32]) -> String {
    format!("{data:?}").replace(' ', "")
}

fn main() {
    let double = std::env::args().nth(1).unwrap().parse::<bool>().unwrap();
    let file = |name| BufWriter::new(File::create(name).unwrap());
    let mut checked = file("checked");
    let mut split = file("split");
    let mut last = file("last");
    const STATUS: u64 = 1 << 32;
    // The first double wraps to zero. The second copy is a same-value write.
    let data = [1 << 31, 77, u32::MAX, 1, 91, 8];
    for n in 0..=data.len() {
        for stop in 0..=n {
            let mut src = data[..n].to_vec();
            if stop != n {
                src[stop] = 0;
            }
            for capacity in n.saturating_sub(1)..=n + 1 {
                let mut dst = vec![77; capacity];
                let before = format!("{} {}", words(&src), words(&dst));
                let done = if capacity < n { 0 } else { stop };
                for (to, from) in dst.iter_mut().zip(src.iter().copied()).take(done) {
                    *to = if double { from.wrapping_mul(2) } else { from };
                }
                writeln!(checked, "{before} => {} {}", n - done, words(&dst)).unwrap();
                for cut in (0..=n + 2).chain([u32::MAX as usize]) {
                    let count = if cut > n { 0 } else { done };
                    let result = if capacity < n {
                        STATUS
                    } else if cut > n {
                        STATUS + 1
                    } else if n == 0 {
                        STATUS + 2
                    } else if done == 0 {
                        STATUS + 3
                    } else {
                        u64::from(dst[done - 1])
                    };
                    let after = if count == 0 {
                        words(&vec![77; capacity])
                    } else {
                        words(&dst)
                    };
                    writeln!(split, "{before} {cut} => {count} {after}").unwrap();
                    writeln!(last, "{before} {cut} => {result} {after}").unwrap();
                }
            }
        }
    }
}
