use exact_core_plan::{ActionError, Session, StyleColumn};

// Preserve the Rust fixture's assertions while observing both sides of each call.
fn step(s: &mut Session, delta: f64) -> Result<(), ActionError> {
    let before = s.now().to_bits();
    let result = s.advance(delta);
    let status = match &result {
        Ok(()) => 0,
        Err(ActionError::NonFiniteClock) => 3,
        Err(ActionError::ClockOutOfRange) => 4,
        unexpected => panic!("{unexpected:?}"),
    };
    println!("advance\t{before}\t{}\t{status}\t{}", delta.to_bits(), s.now().to_bits());
    result
}

include!("clock_case.rs");

fn main() {
    the_clock_limit_holds_with_and_without_state();
    let plan = contract::compile(include_str!("state.contract")).unwrap();
    let mut signed = exact_core_link::boot_at(&plan, 1, Default::default(), "/", -0., StyleColumn::Web).unwrap();
    println!("start\t{}", signed.now().to_bits());
    for delta in [-0., 0., -f64::from_bits(1), f64::from_bits(1), f64::from_bits(0x7ff0_0000_0000_0001)] {
        let _ = step(&mut signed, delta);
    }
    let mut s = exact_core_link::boot(&plan, 1, Default::default(), StyleColumn::Web).unwrap();
    println!("start\t{}", s.now().to_bits());
    for delta in [-1., -0., 0., f64::from_bits(1), f64::INFINITY, f64::NEG_INFINITY, f64::NAN, f64::MAX] {
        let _ = step(&mut s, delta);
    }
    let mut seed = 0xc130_a82b_u32;
    for _ in 0..32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let _ = step(&mut s, f64::from(i32::from_ne_bytes(seed.to_ne_bytes())) / 1024.);
    }
}
