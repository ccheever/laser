#[allow(dead_code)]
#[path="abi/platform.rs"]
mod k;
use std::{hint::black_box, time::Instant};
fn rust(name: &[u8]) -> u32 {
    contract::native::HATCH_PLATFORMS.iter().position(|s| s.as_bytes()==name)
        .map_or(0, |i| 1 << i)
}
fn laser(name: &[u8]) -> u32 { k::cli_native_platform(name).unwrap() }
fn sample(f: fn(&[u8])->u32) -> (u128,u32) {
    let mut sum=0;
    let clock=Instant::now();
    for _ in 0..20000 {
        for name in contract::native::HATCH_PLATFORMS.into_iter().chain(["", "win", "Linux", "android "]) {
            sum+=f(black_box(name.as_bytes()));
        }
    }
    (clock.elapsed().as_nanos(),black_box(sum))
}
fn main() {
    let arms:[fn(&[u8])->u32;3]=[rust,rust,laser];
    for r in 0..18 {
        let mut ns=[0;3];
        for j in 0..3 {
            let i=(j+r)%3;
            let (elapsed, sum)=sample(black_box(arms[i]));
            assert_eq!(sum,127*20000);
            ns[i]=elapsed;
        }
        if r>=3 {println!("{} {} {}",ns[0],ns[1],ns[2]);}
    }
}
