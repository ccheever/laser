include!("original.rs");
mod k {
    include!("abi/specs.rs");
}
use std::{hint::black_box, time::Instant};
fn main() {
    let (a, b, c) = ("Lake 海", "heart.fill", "Save:\0Trip");
    let expected = encode_chrome_spec(a, b, c);
    assert_eq!(expected, encode_tab_spec(a, b, c));
    let mut buf = vec![0u8; expected.len()];
    println!(
        "encoder capacities in bytes, Rust {} K {}",
        expected.capacity(),
        buf.capacity()
    );
    for r in 0..8 {
        let mut times = [0; 2];
        for j in 0..2 {
            let slot = (r + j) % 2;
            let t = Instant::now();
            for _ in 0..50000 {
                let (a, b, c) = black_box((a, b, c));
                if slot == 0 {
                    let s = encode_chrome_spec(a, b, c);
                    assert_eq!(s, expected);
                } else {
                    let n = k::ce_native_spec(a.as_bytes(), b.as_bytes(), c.as_bytes(), &mut buf)
                        .unwrap();
                    assert_eq!(&buf[..n as usize], expected.as_bytes());
                }
            }
            times[slot] = t.elapsed().as_nanos();
        }
        if r != 0 {
            println!("spec 50000 rust_ns {} k_ns {}", times[0], times[1]);
        }
    }
}
