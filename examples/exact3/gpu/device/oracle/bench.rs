use exact_gpu_device::*;
use std::hint::black_box;
use std::time::Instant;
include!(concat!(env!("S"), "/abi/device.rs"));

fn main() {
    let mut cases = Vec::new();
    for row in frame_corpus().lines() {
        let b: Vec<u8> = (8..row.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&row[i..i + 2], 16).unwrap())
            .collect();
        cases.push(b);
    }
    let mut w = vec![0; 16384];
    for pass in 0..5 {
        for which in 0..2 {
            let rust = (pass + which) % 2 == 0;
            let mut sum = 0;
            let start = Instant::now();
            for _ in 0..32 {
                for b in &cases {
                    sum += if rust {
                        let f = black_box(decode(black_box(b)).unwrap());
                        f.commands.len() + f.bytes.len()
                    } else {
                        w[0] = 0;
                        assert_eq!(ffi::gd_decode(&mut w, black_box(b), 0, false).unwrap(), 0);
                        let p = w[1] as usize;
                        (w[w[p] as usize] + w[w[p + 1] as usize]) as usize
                    };
                }
            }
            let ns = start.elapsed().as_nanos();
            assert_eq!(sum, 32 * 4 * cases.len());
            println!(
                "decode_browser_corpus round={pass} language={} frames={} ns={ns} digest={sum}",
                if rust { "rust" } else { "k" },
                32 * cases.len()
            );
        }
    }
}
