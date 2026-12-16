// Both arms borrow the same records and two u32 arrays. The reference
// sorts by all five fields with the ordinal as the tie breaker.
include!("abi/order.rs");
use std::hint::black_box;
use std::time::Instant;

mod reference;
use reference::rust;

fn k(data: &[u8], offsets: &mut [u32], dst: &mut [u32]) -> i64 {
    cli_preflight_cases_order(data, offsets, dst).unwrap()
}

fn main() {
    let data = include_bytes!("batch.bin");
    let mut offsets = [0; 22];
    let mut dst = [0; 22];
    let n = rust(data, &mut offsets, &mut dst);
    let answer = dst;
    dst.fill(u32::MAX);
    assert_eq!(k(data, &mut offsets, &mut dst), n);
    assert_eq!(answer[..n as usize], dst[..n as usize]);
    let mut measure = |f: fn(&[u8], &mut [u32], &mut [u32]) -> i64| {
        let start = Instant::now();
        for _ in 0..4000 {
            let result = f(
                black_box(data),
                black_box(&mut offsets),
                black_box(&mut dst),
            );
            black_box((result, &dst));
        }
        start.elapsed().as_nanos()
    };
    measure(rust);
    measure(k);
    println!("{} {}", data.len(), std::mem::size_of::<[u32; 22]>() * 2);
    for i in 0..15 {
        let (r, l) = if i % 2 == 0 {
            (measure(rust), measure(k))
        } else {
            let l = measure(k);
            (measure(rust), l)
        };
        println!("{r} {l} {}", measure(rust));
    }
}
