// Time the K finish call on a growing pool, excluding Rust map projection.
// Use the uninstrumented visits bindings from the standalone build.
use std::time::Instant;

fn main() {
    println!("trial,bodies,total_ns,pool_bytes_read,spans_read");
    for trial in 0..7 {
        for n in [64usize, 128, 256, 512] {
            let mut pool = Vec::with_capacity(10 * n);
            let mut spans = Vec::with_capacity(n);
            let start = Instant::now();
            for i in 0..n {
                let mut bytes = [0u8; 10];
                bytes[1..9].copy_from_slice(&(i as f64).to_le_bytes());
                let code = visits::cl_expr_finish(&mut bytes, &[], &[], &pool, &spans).unwrap();
                assert_eq!(code, ((pool.len() as u64) << 32) | 10);
                assert_eq!(bytes[9], 40);
                pool.extend_from_slice(&bytes);
                spans.push(code);
            }
            let elapsed = start.elapsed().as_nanos();
            let projected = n * (n - 1) / 2;
            println!("{trial},{n},{elapsed},{},{projected}", 10 * projected);
        }
    }
}
