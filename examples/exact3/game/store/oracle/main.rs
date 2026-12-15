#[path = "base/observations.rs"]
mod observations;
use exact_game_store::Rounded;
use std::panic::catch_unwind;

fn tools() -> &'static str {
    include_str!("../../../../../../rust/game/store/tests/tools.rs")
}

fn floats() -> Vec<u32> {
    let body = tools()
        .split_once("fn a_rounded_float_is_a_total_key_that_refuses_nan() {")
        .unwrap()
        .1;
    let body = body.split_once("\n}").unwrap().0;
    let ordered = body
        .split_once("let ordered = [")
        .unwrap()
        .1
        .split_once("];")
        .unwrap()
        .0;
    let literals = ordered.split(',').map(str::trim).filter(|s| !s.is_empty());
    let calls = body
        .split("Rounded::new(")
        .skip(1)
        .map(|s| s.split_once(')').unwrap().0)
        .filter(|s| !s.starts_with("pair["));
    literals
        .chain(calls)
        .map(|s| {
            match s {
                "f32::NEG_INFINITY" => f32::NEG_INFINITY,
                "f32::INFINITY" => f32::INFINITY,
                "f32::NAN" => f32::NAN,
                _ => s.replace('_', "").parse().unwrap(),
            }
            .to_bits()
        })
        .collect()
}

fn next(state: &mut u32) -> u32 {
    *state = state.wrapping_mul(1664525).wrapping_add(1013904223);
    *state
}

fn rounded() {
    let mut bits = floats();
    assert!(bits.len() >= 16);
    bits.extend([
        1,
        255,
        256,
        257,
        0x80000001,
        0x7f7fffff,
        0xff7fffff,
        0x7f800001,
        u32::MAX,
    ]);
    let mut seed = 1183003;
    bits.extend((0..256).map(|_| next(&mut seed)));
    for x in bits {
        // The public Debug contract shows the signed order bits. MIN is outside the range.
        let y = catch_unwind(|| Rounded::new(f32::from_bits(x))).map_or_else(
            |cause| {
                assert!(cause.downcast_ref::<&str>().unwrap().contains("NaN"));
                i32::MIN
            },
            |key| {
                format!("{key:?}")
                    .strip_prefix("Rounded(")
                    .unwrap()
                    .strip_suffix(')')
                    .unwrap()
                    .parse()
                    .unwrap()
            },
        );
        println!("rounded,{x},{}", y as u32);
    }
}

fn main() {
    let prior = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    rounded();
    observations::all();
    std::panic::set_hook(prior);
}

// Compile the pin's actual page implementation with its normal supporting
// types so the oracle can observe crate-private mask and allocation behavior.
mod component {
    pub use exact_game_store::Class;
}
mod work {
    pub use exact_game_store::{Count, Work};
}
#[allow(dead_code)]
#[path = "../../../../../../rust/game/store/src/page.rs"]
mod pinned_page;
