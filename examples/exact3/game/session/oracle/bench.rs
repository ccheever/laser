use exact_game_session::{Clock, Seed};
use session_k::ffi;
#[allow(dead_code)]
#[path = "adapter/clock.rs"]
mod integrated;
use session_k::ffi::*;
use std::{hint::black_box, mem::size_of, time::Instant};

#[derive(Default)]
struct DivClock {
    last: Option<u64>,
    owed: u64,
    rate: u32,
    cap: u64,
}
impl DivClock {
    fn due(&mut self, now: u64) -> (u64, f32) {
        let last = self.last.get_or_insert(now);
        let elapsed = now.saturating_sub(*last);
        *last = now.max(*last);
        let max = self.cap.min(u64::MAX / 1_000_000_000) * 1_000_000_000;
        let hz = self.rate as u64;
        self.owed += (elapsed.min(max).min(u64::MAX / hz) * hz)
            .min(max)
            .min(u64::MAX - self.owed);
        let ticks = self.owed / 1_000_000_000;
        self.owed %= 1_000_000_000;
        (
            ticks,
            ((self.owed as f64 * 1e-9) as f32).min(f32::from_bits(0x3f7fffff)),
        )
    }
}
fn run(xs: &[u64], mut due: impl FnMut(u64) -> (u64, f32)) -> (u128, u64) {
    let t = Instant::now();
    let mut sum = 0u64;
    for &x in black_box(xs) {
        let (n, p) = due(x);
        sum = sum
            .wrapping_mul(31)
            .wrapping_add(n)
            .wrapping_add(p.to_bits() as u64);
    }
    (t.elapsed().as_nanos(), black_box(sum))
}
fn main() {
    let xs: Vec<_> = (0..500000u64)
        .map(|i| i * 16666667 + (i * 717 % 91231) + if i % 997 == 0 { 3000000000 } else { 0 })
        .collect();
    eprintln!(
        "bytes shipping={} division={} K={} adapter={}",
        size_of::<Clock>(),
        size_of::<DivClock>(),
        size_of::<GsClock>(),
        size_of::<integrated::Clock>()
    );
    println!("round,shipping_ns,division_ns,k_ns,control_ns,adapter_ns,checksum");
    for round in 0..17 {
        let mut a = [(0, 0); 5];
        for j in 0..5 {
            let arm = (j + round) % 5;
            let hz = black_box(60);
            let cap = black_box(4);
            a[arm] = match arm {
                1 => {
                    let mut d = DivClock {
                        rate: hz,
                        cap,
                        ..Default::default()
                    };
                    run(&xs, |x| d.due(x))
                }
                2 => {
                    let mut c = gs_clock_live(hz, cap).unwrap();
                    run(&xs, |x| {
                        (
                            gs_clock_due(&mut c, x).unwrap(),
                            f32::from_bits(gs_clock_phase(&c).unwrap()),
                        )
                    })
                }
                4 => {
                    let mut c = integrated::Clock::live(hz, cap);
                    run(&xs, |x| c.due(x))
                }
                _ => {
                    let mut c = Clock::live(hz, cap);
                    run(&xs, |x| c.due(x))
                }
            };
        }
        assert!(a.iter().all(|x| x.1 == a[0].1));
        if round >= 2 {
            println!(
                "{},{},{},{},{},{},{}",
                round - 2,
                a[0].0,
                a[1].0,
                a[2].0,
                a[3].0,
                a[4].0,
                a[0].1
            );
        }
    }
}
