// Link both the untouched crate and the adapter so all arms run in one process.
use plan_values_k::host::Session;
use std::{hint::black_box, time::Instant};

macro_rules! caller {
    ($name:ident,$ty:path) => {
        fn $name(bytes: &[u8], dst: &mut [u8; 18]) -> usize {
            let x = <$ty>::from(std::str::from_utf8(bytes).unwrap());
            let y = black_box(x.clone());
            dst.copy_from_slice(y.as_str().as_bytes());
            black_box(<$ty>::strong_count(&x))
        }
    };
}
caller!(shipping, exact_plan::Str);
caller!(adapter, projected::Str);

fn direct(s: &mut Session, bytes: &[u8], dst: &mut [u8; 18]) -> usize {
    let key = s.publish(0, false, bytes, dst).unwrap();
    assert_ne!(key, u64::MAX);
    assert_eq!(s.held(0, false, key, 0).unwrap(), 1);
    let n = black_box(s.held(0, false, key, 2).unwrap());
    assert_eq!(s.held(0, false, key, 1).unwrap(), 1);
    assert_eq!(s.held(0, false, key, 1).unwrap(), 1);
    n as usize
}

fn main() {
    let mut session = Session::new(1).unwrap();
    session.create(0).unwrap();
    let bytes = b"semibold condensed";
    let mut measure = |arm: u8, reps: u32| {
        let mut dst = [0; 18];
        let start = Instant::now();
        for _ in 0..reps {
            let input = black_box(&bytes[..]);
            let n = match arm {
                0 => shipping(input, &mut dst),
                1 => direct(&mut session, input, &mut dst),
                _ => adapter(input, &mut dst),
            };
            assert_eq!(n, 2);
            black_box(&dst);
        }
        let elapsed = start.elapsed().as_nanos();
        assert_eq!(&dst, bytes);
        elapsed
    };
    for (arm, reps) in [(1, 8192), (2, 256)] {
        measure(0, reps);
        measure(arm, reps);
        println!("pair,rust_ns,k_ns,rust_control_ns");
        for i in 0..15 {
            let a = measure(if i % 2 == 0 { 0 } else { arm }, reps);
            let b = measure(if i % 2 == 0 { arm } else { 0 }, reps);
            let (r, k) = if i % 2 == 0 { (a, b) } else { (b, a) };
            println!("{i},{r},{k},{}", measure(0, reps));
        }
    }
    session.destroy(0).unwrap();
}
