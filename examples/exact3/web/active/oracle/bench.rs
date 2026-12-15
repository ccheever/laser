#[path = "live_reader.rs"]
mod reader;
mod k {
    include!("webactive.rs");
}
use std::{hint::black_box, time::Instant};

fn sample(use_k: bool) -> (u128, u64) {
    let mut buf = [0u8; 16384];
    let mut old = 0;
    let mut sum = 0u64;
    reader::prepare(16384);
    reader::prepare(0);
    let start = Instant::now();
    for _ in 0..2000 {
        for size in black_box([1, 8, 2048, 16384, 16385, 7, 0]) {
            let p = if use_k {
                let count = k::web_active_reader_prepare(old, size, &mut buf).unwrap();
                if count < 0 {
                    std::ptr::null_mut()
                } else {
                    buf.as_mut_ptr()
                }
            } else {
                reader::prepare(size as usize)
            };
            if p.is_null() {
                assert_eq!(size, 16385);
                continue;
            }
            old = size;
            if size != 0 {
                unsafe {
                    let last = p.add(size as usize - 1);
                    sum += black_box(*last) as u64;
                    *last = 7;
                    black_box(p);
                }
            }
        }
    }
    (start.elapsed().as_nanos(), sum)
}
fn main() {
    let _ = (sample(false), sample(true));
    for i in 0..11 {
        let k_first = i % 2 == 0;
        let (a, b) = (sample(k_first), sample(!k_first));
        assert_eq!(a.1, b.1);
        let control = sample(false);
        assert_eq!(a.1, control.1);
        let (r, k) = if k_first { (b, a) } else { (a, b) };
        println!("{} {} {} {}", r.0, k.0, control.0, r.1);
    }
}
