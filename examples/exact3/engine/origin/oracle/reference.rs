use exact_engine_origin::{field_number, ClockEntries};

fn main() {
    let model = std::fs::read_to_string("engine/origin/tests/origin_model.rs").unwrap();
    for arg in model.split("field_number(").skip(1) {
        let place = arg.split(')').next().unwrap().parse::<u32>().unwrap();
        println!("field {place} {}", field_number(place));
    }
    let mut seed = 1977u32;
    for place in [0, 2, 255, 256, u32::MAX - 1].into_iter().chain((0..32).map(|_| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    })) {
        println!("field {place} {}", field_number(place));
    }
    for bits in 0..=255 {
        let c = ClockEntries::from_bits(bits);
        println!("clock {bits} {} {} {} {}", c.wall, c.elapsed, c.wake, c.bits());
    }
}
