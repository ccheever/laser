use exact_auth_door::state_name;
use exact_auth_oauth::AccountState::*;
use std::{hint::black_box, time::Instant};
include!(concat!(env!("AD_ABI"), "/door.rs"));

fn sample(k: bool) -> (u128, u64) {
    let now = Instant::now();
    let mut count = 0;
    let mut dst = [0; 11];
    for i in 0..1_000_000 {
        let tag = black_box(i & 3);
        let n = if k {
            ad_state_name(tag, &mut dst).unwrap() as usize
        } else {
            let name = state_name([SignedOut, SignedIn, Locked, Unavailable][tag as usize]);
            dst[..name.len()].copy_from_slice(name.as_bytes());
            name.len()
        };
        count += u64::try_from(black_box(&dst[..n]).len()).unwrap();
    }
    (now.elapsed().as_nanos(), count)
}
fn main() {
    for i in 0..9 {
        let (first, second) = (sample(i % 2 == 1), sample(i % 2 == 0));
        let (r, k) = if i % 2 == 1 {
            (second, first)
        } else {
            (first, second)
        };
        assert_eq!(r.1, k.1);
        println!("state_name\t{i}\t{}\t{}\t{}", r.0, k.0, k.1);
    }
}
