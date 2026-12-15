#![allow(dead_code, unused_imports, unused_macros)]
use exact_game_3d::*;
use std::io::{self, Write};
include!("fixtures.rs");
include!("surfaces.rs");

fn word(data: &mut Vec<u8>, n: u32) {
    data.extend(n.to_le_bytes());
}
fn random(seed: &mut u32) -> u32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    *seed
}

fn shader(data: &mut Vec<u8>, input: &str, cap: usize) {
    let mut buf = [0xa5; 96];
    let len = text::keep(input, &mut buf[..cap]);
    word(data, input.len() as u32);
    word(data, cap as u32);
    word(data, len as u32);
    data.extend(input.as_bytes());
    data.extend(buf);
}

fn main() {
    let mut data = Vec::new();
    let mut seed = 0x3d0041;
    for s in [
        SOURCE,
        "",
        " ",
        "/",
        "//",
        "/ /",
        "a//",
        "/\n/",
        "x",
        "x\n",
        " x \r  ",
        "\r\n  \n\t \n a/b/ // c",
        "é💡 // a\nπ",
        "/a \r//\tb",
        "\0\rX\r",
        "///\n a\n b",
    ] {
        let n = text::keep(s, &mut []);
        for cap in [0, 1, n.saturating_sub(1), n, n + 1, 96] {
            shader(&mut data, s, cap);
        }
    }
    for _ in 0..32 {
        let input: String = (0..random(&mut seed) % 60)
            .map(|_| b"  // \t\n\r*abc"[random(&mut seed) as usize % 12] as char)
            .collect();
        shader(&mut data, &input, (random(&mut seed) % 44) as usize);
    }
    surfaces(&mut seed);
    io::stdout().write_all(&data).unwrap();
}
