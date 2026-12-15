use exact_game_fx::definition::*;
use std::io::{self, Write};
fn main() {
    let mut dst = io::BufWriter::new(io::stdout().lock());
    let mut case = |ticks: u64, phase, period| {
        let hi = (ticks >> 32) as u32;
        let lo = ticks as u32;
        for w in [
            hi,
            lo,
            phase,
            period,
            fx_div(hi, lo, phase, period, false),
            fx_div(hi, lo, phase, period, true),
        ] {
            dst.write_all(&w.to_le_bytes()).unwrap();
        }
    };
    // laws::division_check
    for ticks in [0u64, 1, 50, (1 << 32) + 7, (1 << 40) + 91, u64::MAX] {
        for phase in [0, 1, 128, 255] {
            for period in [1, 3, 256, 921600, (1 << 24) - 1] {
                case(ticks, phase, period);
            }
        }
    }
    let mut n = 0x5ca1ab1eu64;
    for _ in 0..64 {
        n = n.wrapping_mul(6364136223846793005).wrapping_add(1);
        case(n, (n as u32) & 255, 1 + ((n >> 24) as u32 % 0xffffff));
    }
}
