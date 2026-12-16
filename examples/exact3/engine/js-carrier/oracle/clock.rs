// Feed deterministic monotonic samples to the original private methods.
// The standalone crate has no registry dependencies.
use std::cell::Cell;
use std::time::Duration;
thread_local! {static ELAPSED: Cell<Duration> = const { Cell::new(Duration::ZERO) };}
struct Tick;
impl Tick {
    fn now() -> Self {
        Self
    }
    fn elapsed(&self) -> Duration {
        ELAPSED.get()
    }
}
#[allow(dead_code)]
mod original {
    mod std {
        pub use ::std::{io, process, thread};
        pub mod time {
            pub use ::std::time::Duration;
            pub(crate) type Instant = crate::Tick;
        }
    }
    mod tempfile {
        pub fn tempfile() -> ::std::io::Result<::std::fs::File> {
            unreachable!()
        }
    }
    include!(concat!(
        env!("RUST_TREE"),
        "/engine/js-carrier/src/deadline.rs"
    ));
    #[inline(never)]
    pub fn sample(s: u64, n: u32, t: u64, m: u32) -> u32 {
        let d = Deadline::new(Duration::new(s, n));
        crate::ELAPSED.set(Duration::new(t, m));
        match d.remaining() {
            Ok(left) => left.min(Duration::from_millis(5)).subsec_nanos(),
            Err(_) => 0,
        }
    }
}
#[cfg(bench)]
include!(concat!(env!("JC_WORK"), "/jc.rs"));
fn main() {
    let hostless = include_str!(concat!(
        env!("RUST_TREE"),
        "/engine/js-carrier/tests/hostless_ibex.rs"
    ));
    let account = include_str!(concat!(
        env!("RUST_TREE"),
        "/engine/js-carrier/tests/account_ibex.rs"
    ));
    let mut data = Vec::new();
    for line in hostless.lines().chain(account.lines()) {
        if let Some((_, tail)) = line.split_once("bundle_timeout: Duration::from_secs(") {
            let s: u64 = tail.split(')').next().unwrap().parse().unwrap();
            data.extend([(s, 0, s, 0), (s, 0, s - 1, 999999999)]);
        }
    }
    assert!(hostless.contains("from_secs(if passes { 4 } else { 1 })"));
    for s in [1, 4, 30, 60, u64::MAX] {
        for n in [0, 1, 4999999, 5000000, 5000001, 999999999] {
            for (t, m) in [
                (0, 0),
                (s - 1, 0),
                (s - 1, 999999999),
                (s, 0),
                (s, n),
                (s, 999999999),
            ] {
                data.push((s, n, t, m));
            }
        }
    }
    data.extend([
        (0, 0, 0, 0),
        (0, 1, 1, 0),
        (1, 0, 2, 999999999),
        (2, 0, 1, 995000000),
        (2, 0, 0, 999999999),
    ]);
    let mut seed: u64 = 0x5eed;
    for _ in 0..64 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        data.push((
            seed,
            (seed % 1000000000) as u32,
            seed,
            (seed % 999997777) as u32,
        ));
    }
    #[cfg(not(bench))]
    for (s, n, t, m) in data {
        println!("{s} {n} {t} {m} {}", original::sample(s, n, t, m));
    }
    #[cfg(bench)]
    {
        use std::hint::black_box;
        for round in 0..7 {
            let mut previous = None;
            for k in [round % 2 == 0, round % 2 != 0] {
                let start = std::time::Instant::now();
                let mut hash = 0u64;
                for _ in 0..1000 {
                    for &(s, n, t, m) in black_box(&data) {
                        let v = if k {
                            jc_clock(s, n, t, m).unwrap()
                        } else {
                            original::sample(s, n, t, m)
                        };
                        hash = hash.wrapping_mul(31).wrapping_add(black_box(v) as u64);
                    }
                }
                println!(
                    "{} {} {} {} {}",
                    round,
                    if k { "K" } else { "Rust" },
                    data.len() * 1000,
                    start.elapsed().as_nanos(),
                    hash
                );
                if let Some(other) = previous {
                    assert_eq!(hash, other);
                }
                previous = Some(hash);
            }
        }
    }
}
