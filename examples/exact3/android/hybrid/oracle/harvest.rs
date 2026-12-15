//! Differential oracle. This example links the stock library in a scratch workspace.
use exact_android::fields::*;

fn next(seed: &mut u32) -> u32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    *seed
}

fn traits([cap, kb, key, content]: [u32; 4], flags: u32, word: u32, color: u32) {
    let v = pack_traits(cap, kb, key, content, flags & 1 != 0, flags & 2 != 0,
                        flags & 4 != 0, flags & 8 != 0);
    let h = unpack_traits(word, color);
    let fields = [cap, kb, key, content, flags, v, word, color, h.capitalization, h.keyboard,
                  h.returnkey, h.content, h.correction_off as u32, h.spelling_off as u32,
                  h.secure as u32, h.placeholder_coloured as u32, h.placeholder_color];
    println!("T {}", fields.map(|v| v.to_string()).join(" "));
}

fn main() {
    // fields.rs::packed_traits_round_trip_and_preserve_transparent_colour
    let word = pack_traits(3, 7, 5, 38, true, true, true, true);
    traits([3, 7, 5, 38], 15, word, 0);
    let mut seed = 1246;
    for i in 0..32 {
        traits([1 << i; 4], i & 15, 1 << i, u32::MAX);
    }
    for i in [0, 7, 8, 63, 64, u32::MAX] {
        traits([i; 4], i & 15, i, 0);
    }
    for _ in 0..48 {
        traits([(); 4].map(|_| next(&mut seed)), next(&mut seed) & 15,
               next(&mut seed), next(&mut seed));
    }
}
