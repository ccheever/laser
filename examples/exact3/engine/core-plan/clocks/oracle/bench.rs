use std::hint::black_box;
use std::time::Instant;

#[allow(dead_code, unused_imports)]
mod k {
    include!("abi/clocks.rs");
}

fn main() {
    println!("n map_insert_ns map_erase_ns k_insert_ns k_stage_ns k_erase_ns");
    for n in [500, 1000, 2000, 4000, 65536] {
        slots(n);
    }
    println!("rust_ns k_ns checksum");
    fn sample(f: impl Fn(f64, u64) -> f64) -> (u128, u64) {
        let start = Instant::now();
        let mut sum = 0u64;
        for i in 1..=500_000 {
            sum = sum.wrapping_add(black_box(f(black_box(125.), black_box(i))).to_bits());
        }
        (start.elapsed().as_nanos(), sum)
    }
    for i in 0..10 {
        let rust = || sample(reference::virtual_frame);
        let laser = || sample(|base, k0| k::cp_clocks_virtual_frame(base, k0).unwrap());
        let (r, l) = if i % 2 == 0 {
            (rust(), laser())
        } else {
            let l = laser();
            (rust(), l)
        };
        assert_eq!(r.1, l.1);
        if i != 0 {
            println!("{} {} {}", r.0, l.0, l.1);
        }
    }
}

fn slots(n: usize) {
    use std::collections::BTreeMap;
    let mut map = BTreeMap::new();
    let mut rows = vec![0; 1 + n * 13];
    let mut bytes = vec![0; n * 320];
    let mut effects = vec![0; 1 + n * 6];
    let start = Instant::now();
    for i in (0..n).rev() {
        map.insert(i, true);
    }
    let insert = start.elapsed().as_nanos();
    let start = Instant::now();
    for i in 0..n {
        assert_eq!(map.remove(&i), Some(true));
    }
    let erase = start.elapsed().as_nanos();
    let start = Instant::now();
    for i in (0..n).rev() {
        assert_eq!(
            k::cp_live_times_write(&mut rows, &mut bytes, i as u64, 0, true, 0, b"time"),
            Ok(0)
        );
    }
    let k_insert = start.elapsed().as_nanos();
    let start = Instant::now();
    assert_eq!(
        k::cp_live_times_stage(&mut rows, &mut bytes, &mut effects, 0., 0., 0., false),
        Ok(0)
    );
    let stage = start.elapsed().as_nanos();
    assert_eq!(rows[0], n as u64);
    for i in 0..n {
        assert_eq!(rows[1 + i * 13], i as u64);
    }
    let start = Instant::now();
    for i in 0..n {
        assert_eq!(
            k::cp_live_times_write(&mut rows, &mut bytes, i as u64, 3, false, 0, b""),
            Ok(0)
        );
        assert_eq!(rows[0], (n - i - 1) as u64);
    }
    println!(
        "{n} {insert} {erase} {k_insert} {stage} {}",
        start.elapsed().as_nanos()
    );
}
