use exact_layout::*;
use std::hint::black_box;
mod wire;

fn main() {
    let k = std::env::args().nth(1).unwrap() == "k";
    let data = std::fs::read("cases").unwrap();
    let words: Vec<_> = data
        .chunks_exact(8)
        .map(|w| u64::from_le_bytes(w.try_into().unwrap()))
        .collect();
    let run = || {
        let start = std::time::Instant::now();
        for _ in 0..512 {
            for row in words.chunks_exact(81) {
                let a = black_box(&row[..44]);
                let mut dst = [0; 37];
                if k {
                    assert_eq!(lists_k::la_lists_normalize(a, &mut dst).unwrap(), 37);
                } else {
                    let v = wire::unpack(a);
                    let d = SubtreeDeps {
                        percentage: [a[37], a[38]],
                        calc: [a[39], a[40]],
                        available_block: a[41],
                        clearance: a[42],
                        ..Default::default()
                    };
                    let h = SubtreeHints {
                        node_flags: a[43] as u8,
                        ..SubtreeHints::UNPROVEN
                    };
                    let value = v.normalize_for(&d, h);
                    dst[..35].copy_from_slice(&wire::pack(&value));
                    dst[35] = value.writing.mode as u64;
                    dst[36] = value.writing.direction as u64;
                }
                assert_eq!(black_box(&dst[..]), &row[44..]);
            }
        }
        start.elapsed().as_nanos()
    };
    run();
    let ns = run();
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    println!(
        "{ns},{}",
        status
            .lines()
            .find(|line| line.starts_with("VmHWM"))
            .unwrap()
            .split_whitespace()
            .nth(1)
            .unwrap()
    );
}
