// Standalone scaling probe against a previously verified build.
include!(env!("K_BINDINGS"));
use ffi::*;
use std::time::Instant;

fn main() {
    println!("n,reverse_store_ns,queue_roundtrip_ns,reverse_display_ns");
    for n in [2_000usize, 5_000, 10_000, 20_000] {
        let keys = (0..n).rev().map(|k| format!("k{k:06}")).collect::<Vec<_>>();
        let mut pairs = vec![0; n * 2];
        let mut ring = vec![0; 3 + 3 * n];
        let mut rows = vec![0; 2 + 3 * n];
        let mut bytes = vec![0; 7 * n];
        for _ in 0..5 {
            let start = Instant::now();
            for i in 0..n {
                let seen = ee_store(&mut pairs, i as u32, (n - i) as u64, i as u64).unwrap();
                assert_eq!(seen as usize, i + 1);
            }
            let insert = start.elapsed().as_nanos();
            let start = Instant::now();
            for i in 0..n {
                assert!(ee_queue(&mut ring, 1, i as u64, 1, 1).unwrap());
            }
            for i in 0..n {
                assert_eq!(ring[3 + 3 * ring[2] as usize], i as u64);
                assert!(ee_queue(&mut ring, 2, 0, 0, 0).unwrap());
            }
            assert_eq!(&ring[..2], &[0, 0]);
            let queue = start.elapsed().as_nanos();
            let start = Instant::now();
            assert_eq!(ee_display(&mut rows, &mut bytes, b"", 0, true).unwrap(), 1);
            for (i, k) in keys.iter().enumerate() {
                assert_eq!(ee_display(&mut rows, &mut bytes, k.as_bytes(), i as u32, false).unwrap(), 1);
            }
            let display = start.elapsed().as_nanos();
            for (i, k) in keys.iter().enumerate() {
                let p = ee_locate(&pairs, n as u32, (n - i) as u64).unwrap();
                assert_eq!(pairs[2 * p as usize + 1], i as u64);
                assert_eq!(ee_node(&rows, &bytes, k.as_bytes()).unwrap(), 1 + i as u64);
            }
            println!("{n},{insert},{queue},{display}");
        }
    }
}
