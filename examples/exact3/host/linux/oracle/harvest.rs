use exact_linux::Held;

fn main() {
    // Covers both sides of each modifier and every code used by typing and pointer.
    let mut state = 0x1eaf1234u32;
    for code in (0..=160).chain([255, 256, u32::MAX]).chain((0..32).map(|_| {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        state
    })) {
        println!("bit {code} {}", Held::bit(code).unwrap_or(0));
    }
}
