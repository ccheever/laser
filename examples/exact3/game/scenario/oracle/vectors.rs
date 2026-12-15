mod buffer;
mod runner;
mod feedback;
mod drives;
use exact_game_scenario::*;
use std::fmt::Write;
fn vector(group: &str, data: &[u8]) {
    let mut hex = String::new();
    for byte in data { write!(hex, "{byte:02x}").unwrap(); }
    println!("{group} {hex}");
}
fn history(name: &str) {
    let tag = History::named(name).map_or(u32::MAX, |h| h as u32);
    vector("history", &[tag.to_le_bytes().as_slice(), name.as_bytes()].concat());
}
fn main() {
    drives::vectors();
    runner::vectors();
    buffer::vectors();
    feedback::vectors();
    // tests/wasm_drive.rs, the_three_histories_give_one_drives_pins
    for h in History::ALL { history(h.name()); }
    for word in ["run", "", " loaded", "Loaded", "restarted\0", "🔥"] { history(word); }
    let mut seed = 0x33bd1835u32;
    for _ in 0..32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut word = History::ALL[seed as usize % 3].name().as_bytes().to_vec();
        let i = (seed >> 12) as usize % word.len();
        word[i] ^= (seed & 63) as u8;
        history(std::str::from_utf8(&word).unwrap());
    }
}
