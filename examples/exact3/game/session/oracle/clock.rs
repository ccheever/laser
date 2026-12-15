// Interpose only at the caller. The linked library is stock Exact3.
use exact_game_session::{Clock as Stock, Seed};
use std::{io::Write, panic::AssertUnwindSafe};
struct Clock {
    inner: Stock,
    seed: Option<Seed>,
}
impl Clock {
    fn live(hz: u32, cap: u64) -> Self {
        let inner = if hz == 0 {
            Stock::default()
        } else {
            Stock::live(hz, cap)
        };
        let c = Self { inner, seed: None };
        c.log(0, cap, 0, 0);
        c
    }
    fn default() -> Self {
        Self::live(0, 0)
    }
    fn log(&self, op: u32, arg: u64, ticks: u64, phase: u32) {
        let seed = match self.seed {
            Some(Seed::ReadsGoBack) => 1,
            Some(Seed::CapsTheSum) => 2,
            Some(Seed::RestKeepsTime) => 3,
            Some(Seed::SumOverflows) => 4,
            _ => 0,
        };
        let mut f = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(std::env::var("TRACE").unwrap())
            .unwrap();
        writeln!(
            f,
            "{op},{arg},{ticks},{phase},{seed},{},{},{},{}",
            self.inner.hz(),
            self.inner.resting() as u32,
            self.inner.period().as_nanos(),
            self.inner.until_next().as_nanos()
        )
        .unwrap();
    }
    fn due(&mut self, now: u64) -> (u64, f32) {
        self.inner.seed = self.seed;
        match std::panic::catch_unwind(AssertUnwindSafe(|| self.inner.due(now))) {
            Ok((n, p)) => {
                self.log(1, now, n, p.to_bits());
                (n, p)
            }
            Err(e) => {
                self.log(1, now, u64::MAX, 0);
                std::panic::resume_unwind(e)
            }
        }
    }
    fn stop(&mut self) {
        self.inner.stop();
        self.log(2, 0, 0, 0)
    }
    fn suspend(&mut self) {
        self.inner.suspend();
        self.log(3, 0, 0, 0)
    }
    fn rest(&mut self, moving: bool) -> bool {
        self.inner.seed = self.seed;
        let b = self.inner.rest(moving);
        self.log(4, moving as u64, b as u64, 0);
        b
    }
}
impl std::ops::Deref for Clock {
    type Target = Stock;
    fn deref(&self) -> &Stock {
        &self.inner
    }
}
#[test]
fn boundaries() {
    let mut seed = 0x783f_a220_6543_0001u64;
    for hz in [1, 60, u32::MAX] {
        let mut c = Clock::live(hz, 4);
        for n in [0, 999999999, 1000000000, u64::MAX] {
            c.due(n);
        }
        for _ in 0..48 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            c.due(seed);
            if seed % 5 == 0 {
                c.suspend();
            }
        }
    }
    for stop in [false, true] {
        let mut c = Clock::live(60, 4);
        c.due(0);
        c.due(8_000_000);
        if stop {
            c.stop()
        } else {
            c.suspend()
        }
        c.due(12_000_000_000);
        c.due(12_009_000_000);
    }
    // This is the first cap whose product with SECOND wraps without clamping.
    let mut edge = Clock::live(1, u64::MAX / 1_000_000_000 + 1);
    edge.due(0);
    edge.due(1_000_000_000);
    // The high-half product is exactly u32::MAX. It still fits.
    let mut upper = Clock::live(u32::MAX, 4);
    upper.seed = Some(Seed::SumOverflows);
    upper.due(0);
    upper.due(1u64 << 32);
    // High-half product fits in u32, while adding the low-half product overflows u64.
    let mut carry = Clock::live(u32::MAX, 18_446_744_073);
    carry.due(0);
    carry.due((1u64 << 32) + u32::MAX as u64);
    let mut carry_seed = Clock::live(u32::MAX, 18_446_744_073);
    carry_seed.seed = Some(Seed::SumOverflows);
    carry_seed.due(0);
    assert!(std::panic::catch_unwind(AssertUnwindSafe(|| carry_seed.due((1u64 << 32) + u32::MAX as u64))).is_err());
    let mut c = Clock::live(1, u64::MAX);
    c.due(0);
    c.due(1_000_000_000);
}
mod harvested {
    use super::Clock;
    include!("cases.rs");
}
