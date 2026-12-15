// Probe Rust's checked subtraction and the earlier exits on competing inputs.
use exact_game_core::sampling::{exact_track_fraction, exact_track_past};
use std::panic::{catch_unwind, set_hook};

fn main() {
    set_hook(Box::new(|_| {}));
    let mut bytes = vec![];
    for (lo, hi, start, upper) in [
        (0, 0, 0, 1),
        (0, 1, 1, 1),
        (0, 1, 0, 1),
        (1, 1, 0, 1),
        (u32::MAX, 1, 0, 1),
        (0, 2, 1, 1),
        (1, 2, 1, 1),
        (0, 3, 1, 1),
    ] {
        let past = catch_unwind(|| exact_track_past(lo, hi, start, upper));
        for phase in [0.0f32, 0.5, 1.0, 2.0] {
            for bits in [0, 65535, 65536, 65537, 98304, 98305, u32::MAX] {
                for ticks in [0, 1, u32::MAX] {
                    let result = catch_unwind(|| {
                        exact_track_fraction(lo, hi, phase, start, upper, bits, ticks, 0, false)
                    });
                    for word in [
                        lo,
                        hi,
                        phase.to_bits(),
                        start,
                        upper,
                        bits,
                        ticks,
                        u32::from(past.is_ok()),
                        u32::from(result.is_ok()),
                        result.unwrap_or_default().to_bits(),
                    ] {
                        bytes.extend(word.to_le_bytes());
                    }
                }
            }
        }
    }
    std::fs::write("refusals.bin", bytes).unwrap();
}
