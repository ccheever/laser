use std::{hint::black_box, time::Instant};
mod k {
    include!("abi/unit.rs");
}
mod reference {
    include!("conversion.rs");
}

fn sample(k_path: bool) -> (u128, u64) {
    let now = Instant::now();
    let mut digest = 0u64;
    for i in 0..500_000u64 {
        let start = i.wrapping_mul(0x9e3779b97f4a7c15);
        let mut q = black_box([
            start,
            start.wrapping_add(i * 7),
            [32, 36, 64][i as usize % 3],
            [1f32, 41.666668, 0.5, 1.5][(i & 3) as usize].to_bits() as u64,
            0,
        ]);
        let result = if k_path {
            (k::gv_access_ticks(&mut q).unwrap() == 1).then_some(q[4])
        } else {
            reference::convert_ticks(q[0], q[1], q[2] as u32, f32::from_bits(q[3] as u32))
        };
        digest = digest.rotate_left(7) ^ black_box(result.unwrap());
    }
    (now.elapsed().as_nanos(), digest)
}

// Single timed calls on preallocated loans. Test a new table and a
// second access over the same dense set before removing the entire image.
fn scales() {
    println!("rows init_ns revisit_ns remove_ns ascending_reads_ns");
    for layers in [128, 512, 2048] {
        let n = 12 * layers;
        let mut table = vec![0; 21 + 33 * n];
        table[..16].copy_from_slice(&[
            1, 1, 7, 0, 12, 0, layers as u64, 0, 4096, 4096, 0, 0, 0, 7, 1, n as u64,
        ]);
        let mut times = Vec::new();
        for op in [1, 0, 5] {
            table[0] = op;
            table[17] = 0;
            if op == 0 {
                table[7..10].copy_from_slice(&[5, 136, 1 << 32]);
            }
            let start = Instant::now();
            let status = k::gv_access_table(&mut table).unwrap();
            times.push(start.elapsed().as_nanos());
            assert_eq!(status, 0);
            assert_eq!(table[16], if op == 5 { 0 } else { n as u64 });
        }
        let mut reads = vec![0; 2 + 2 * n];
        reads[0] = n as u64;
        for i in 0..n {
            reads[i + 2] = i as u64;
        }
        let start = Instant::now();
        let status = k::gv_transfer_reads(&mut reads).unwrap();
        let elapsed = start.elapsed().as_nanos();
        assert_eq!(status, 0);
        assert_eq!(reads[1], n as u64);
        assert_eq!(reads[2..2 + n], reads[2 + n..]);
        println!("{n} {} {} {} {elapsed}", times[0], times[1], times[2]);
    }
}

fn main() {
    if let Some(arm) = std::env::args().nth(1) {
        let digest = match arm.as_str() {
            "rust" => sample(false).1,
            "k" => sample(true).1,
            "idle" => 0,
            _ => panic!("unknown arm"),
        };
        let status = std::fs::read_to_string("/proc/self/status").unwrap();
        let peak = status
            .lines()
            .find(|line| line.starts_with("VmHWM:"))
            .unwrap();
        println!("{arm} {digest} {peak}");
        return;
    }
    println!("convert_ticks 500000 pairs, 40-byte loan, rust_ns k_ns checksum");
    for i in 0..10 {
        let a = sample(i % 2 != 0);
        let b = sample(i % 2 == 0);
        assert_eq!(a.1, b.1);
        let (r, k) = if i % 2 == 0 { (a, b) } else { (b, a) };
        println!("{} {} {}", r.0, k.0, r.1);
    }
    scales();
}
