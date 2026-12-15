#[allow(dead_code,unused_imports)]
mod k { include!(concat!(env!("S"),"/abi/sc.rs")); }
use std::{hint::black_box,time::Instant};
use exact_game_scenario::History;
fn sample(f:fn(&str)->u32)->(u128,u64) {
    let mut checksum=0u64;
    let start=Instant::now();
    for _ in 0..100_000 {
        for word in ["loaded","uninterrupted","restarted","run","load","restarted!"] {
            checksum+=u64::from(black_box(f(black_box(word))));
        }
    }
    (start.elapsed().as_nanos(),checksum)
}
fn main() {
    let rust=||sample(|word| History::named(word).map_or(u32::MAX,|h| h as u32));
    let laser=||sample(|word| k::sc_history(word.as_bytes()).unwrap());
    assert_eq!(rust().1,laser().1);
    println!("history-600k first rust_ns k_ns checksum");
    for i in 0..10 {
        let (a,b)=if i%2==0 {(rust(),laser())} else {let b=laser(); (rust(),b)};
        assert_eq!(a.1,b.1);
        println!("history-600k {} {} {} {}",if i%2==0 {"Rust"} else {"K"},a.0,b.0,a.1);
    }
}
