use std::{hint::black_box, time::Instant};
mod k {
    include!("publication.rs");
}
include!("account.rs");

fn sample(use_k: bool, paged: bool) -> (u128, usize) {
    let mut dst = vec![0; 16384];
    let mut tmp = vec![0; 16384];
    let mut sum = 0;
    let start = Instant::now();
    for _ in 0..1000 {
        let owned;
        let bytes = if use_k {
            let n = k::web_active_account_script(black_box(paged) as u32, 0, &mut dst, &mut tmp)
                .unwrap();
            black_box(&dst[..usize::try_from(n).unwrap()])
        } else {
            owned = account_script(black_box(paged)).unwrap();
            black_box(owned.as_bytes())
        };
        sum += bytes.len() + bytes[bytes.len() / 2] as usize;
    }
    (start.elapsed().as_nanos(), sum)
}
fn main() {
    for paged in [false, true] {
        let expected = account_script(paged).unwrap();
        let mut dst = vec![0; 16384];
        let n =
            k::web_active_account_script(paged as u32, 0, &mut dst, &mut vec![0; 16384]).unwrap();
        assert_eq!(&dst[..n as usize], expected.as_bytes());
        println!("{} {} {}", paged as u8, expected.len(), expected.capacity());
        let _ = (sample(false, paged), sample(true, paged));
        for i in 0..11 {
            let first = i % 2 == 0;
            let (a, b) = (sample(first, paged), sample(!first, paged));
            let control = sample(false, paged);
            assert_eq!(a.1, b.1);
            assert_eq!(a.1, control.1);
            let (r, k) = if first { (b, a) } else { (a, b) };
            println!("{} {} {} {}", r.0, k.0, control.0, r.1);
        }
    }
}
