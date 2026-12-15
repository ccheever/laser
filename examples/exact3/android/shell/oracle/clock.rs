use exact_android_shell::LaunchClock as Stock;

// Use the original scenario to supply both constructor calls and every read.
#[derive(Copy, Clone)]
struct LaunchClock(u64, u64);
impl LaunchClock {
    fn wall_at(self, at: u64) -> u64 {
        record(self.0, self.1, at)
    }
}
mod fixture {
    include!(concat!(
        env!("RUST_TREE"),
        "/android/shell/src/clock/tests.rs"
    ));
    pub fn replay() {
        recreation_case(|sample| {
            let (real, boot) = sample();
            LaunchClock(real, boot)
        });
        let cache = std::cell::OnceCell::new();
        recreation_case(|sample| {
            *cache.get_or_init(|| {
                let (real, boot) = sample();
                LaunchClock(real, boot)
            })
        });
    }
}

fn record(real: u64, boot: u64, at: u64) -> u64 {
    let clock = Stock::start(|| (real, boot));
    let value = clock.wall_at(at);
    let negative = clock != Stock::start(|| (clock.wall_at(0), 0));
    println!("\tif ash_wall(offset: ash_clock(real: {real}, boot: {boot}), boot: {at})!={value}: return false");
    println!("\tif ash_negative(real: {real}, boot: {boot})!={negative}: return false");
    value
}

pub fn emit() {
    println!("pub fn test_ash_clock() -> bool:");
    fixture::replay();
    for real in [0, 1, u64::MAX] {
        for boot in [0, 1, u64::MAX] {
            for at in [0, 1, u64::MAX] {
                record(real, boot, at);
            }
        }
    }
    let mut seed = 0x697405d1_u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed
    };
    for _ in 0..16 {
        record(next(), next(), next());
    }
    println!("\treturn true");
}
