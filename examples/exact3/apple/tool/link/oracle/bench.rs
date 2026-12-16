include!("abi/link.rs");
use std::{hint::black_box, time::Instant};
fn sample(k: bool) -> u128 {
    let mut count = 0;
    let start = Instant::now();
    for i in 0..800_000 {
        let (simulator, native_views, has_account_origin) =
            (black_box(i & 4 != 0), black_box(i & 2 != 0), black_box(i & 1 != 0));
        let request = if k {
            at_link_entitle(simulator, native_views, has_account_origin).unwrap()
        } else {
            simulator && native_views && !has_account_origin
        };
        count += black_box(request) as usize;
    }
    let time = start.elapsed().as_nanos();
    assert_eq!(count, 100_000);
    time
}
fn main() {
    for i in 0..22 {
        let (r,k) = if i%2 == 0 { (sample(false), sample(true)) } else {
            let k = sample(true);
            (sample(false), k)
        };
        if i>0 { println!("entitle {r} {k} {}", sample(false)); }
    }
}
