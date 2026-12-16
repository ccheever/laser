// Exercise the public API of the pinned Rust library. Each input starts
// with a prefix of computed parts chosen independently of the keyword.
use stock::animation::{is_easing, Role, Slots};

fn main() {
    use Role::*;
    let roles = [Time, Easing, Count, Direction, Fill, Play, Name];
    let words = [
        "1.5s",
        "-250ms",
        "1.2.3s",
        "1e-3s",
        "0",
        "-3",
        "2.25",
        "1e999",
        "ease",
        "ease-in",
        "STEP-END",
        "linear(.3,.5)",
        "SpRiNg(",
        "steps(?, end)",
        "-exact-spring()",
        "infinite",
        "NORMAL",
        "alternate-reverse",
        "none",
        "both",
        "Forwards",
        "backwards",
        "running",
        "paused",
        "custom",
        "unset",
        "revert-layer",
        "'none'",
        "\"ease\"",
        "é",
        "'é'",
        "0oops",
        "-3bad",
        "--pulse",
        "x_y",
        "",
    ];
    for mask in 0..64 {
        for times in 0..3 {
            let mut state = Slots::default();
            for _ in 0..times {
                assert!(state.fill(Time));
            }
            for (i, &r) in roles[1..].iter().enumerate() {
                if mask & (1 << i) != 0 {
                    assert!(state.fill(r));
                }
            }
            let bits = mask * 256 + times;
            for role in roles {
                println!("F {bits} {} {}", role as u8, state.clone().fill(role) as u8);
            }
            // Clear, already occupied, fully occupied and mixed prefixes.
            if mask == 0
                || mask == 63
                || mask == 42
                || mask == 21
                || (mask as u32).is_power_of_two()
            {
                for &word in &words {
                    let role = state.clone().take(word).map_or(0, |r| r as u8 + 1);
                    println!("T {bits} {role} {word}");
                }
            }
        }
    }
    for word in words {
        println!("E {} {word}", is_easing(word) as u8);
    }
    for word in [
        "10000000000000000001e-19",
        "9007199254740993e-1",
        "12345678901234567890",
        "1e-309",
        "1e300",
        "-0.0",
        "5e-324",
    ] {
        println!("N {} {word}", word.parse::<f64>().unwrap().to_bits());
    }
}
