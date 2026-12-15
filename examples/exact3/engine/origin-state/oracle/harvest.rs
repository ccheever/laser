use exact_origin_state::time::*;
fn main() {
    // Includes both seeded refusals in lib.rs and the exact offset endpoints.
    let mut cases = vec![
        (f64::NAN, 0.),
        (0., 1440.),
        (-0., -1080.),
        (1., 1080.),
        (f64::MAX, 0.),
        (f64::INFINITY, 0.),
        (-1., 0.),
        (0., f64::NAN),
    ];
    let mut seed = 71239u64;
    for _ in 0..64 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        cases.push((f64::from_bits(seed), ((seed >> 32) % 2400) as f64 - 1200.));
    }
    for (epoch_at_zero, utc_offset) in cases {
        println!(
            "{} {} {}",
            epoch_at_zero.to_bits(),
            utc_offset.to_bits(),
            WallTime {
                epoch_at_zero,
                utc_offset
            }
            .validate()
            .is_ok() as u8
        );
    }
}
