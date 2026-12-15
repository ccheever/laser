//! Exercise the reload replay on the one-row Twins grammar. Use the actual
//! Rust loader for acceptance and the recovered state hash on every input.
#[path = "reload_abi/reload.rs"]
mod k;
#[path = "dense/twins.rs"]
mod twins;

use exact_game_core::Sim;
use std::fs;
use twins::Twins;

const SEED: u64 = 0x4a81_d310_fa67_942e;
fn draw(s: &mut u64) -> u32 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    (*s >> 32) as u32
}
fn put(data: &mut [u8], at: usize, value: u32) {
    data[at..at + 4].copy_from_slice(&value.to_le_bytes());
}
fn word(data: &[u8], at: usize) -> usize {
    u32::from_le_bytes(data[at..at + 4].try_into().unwrap()) as usize
}

fn main() {
    // These are offsets into the hash-pinned one-row v5 fixture. Use
    // length prefixes for all six sections, including the empty Links.
    let template = fs::read("save-8-1-4.raw").unwrap();
    assert_eq!(template.len(), 793);
    assert_eq!((word(&template, 73), word(&template, 523)), (6, 4));
    assert_eq!((word(&template, 539), word(&template, 553)), (10, 32));
    let mut pos = 553 + 4 + word(&template, 553);
    let columns = [16, 4, 16, 28, 52, 16].map(|len| {
        assert_eq!(word(&template, pos), len);
        pos += 4 + len;
        pos - len
    });
    let mut seed = SEED;
    let mut rows = [u32::MAX; 249];
    let mut buf = [0; 512];
    let mut input = Vec::with_capacity(template.len() + 1);
    let mut accepted = 0u32;
    let mut refused = 0u32;
    let mut hashes = [0u8; 32];
    for case in 0..1_048_576 {
        input.clear();
        input.extend_from_slice(&template);
        // Every admitted save has one live row. Vary the generation,
        // both scalar columns, the replay arguments and a finite pose.
        put(&mut input, 573, draw(&mut seed));
        for col in [0, 2] {
            put(&mut input, columns[col] + 12, draw(&mut seed));
        }
        let y = (draw(&mut seed) as i32 as f32) / 1024.0;
        put(&mut input, columns[4] + 16, y.to_bits());
        input[547] = (draw(&mut seed) & 1) as u8;
        input[548] = (draw(&mut seed) & 1) as u8;
        put(&mut input, 549, draw(&mut seed));
        let choice = draw(&mut seed) as usize;
        let section = columns[choice % columns.len()];
        let length = word(&input, section - 4);
        match case % 16 {
            0 => input.truncate(choice % template.len()),
            1 => input[0] ^= 1 << (choice % 8),
            2 => put(&mut input, 8, if choice & 1 == 0 { 0 } else { u32::MAX }),
            3 => input[32 + (choice % 8)] ^= 1,
            4 => input[85] = (case >> 4) as u8,
            5 => put(&mut input, section - 4, if choice & 8 == 0 { 0 } else { u32::MAX }),
            6 => put(&mut input, section, if choice & 8 == 0 { 2 } else { u32::MAX }),
            7 if length > 4 => put(&mut input, section + 4, 1 + (choice >> 1) as u32),
            7 => put(&mut input, 561, 0),
            8 if length > 4 => put(&mut input, section + 8, if choice & 8 == 0 { 0 } else { u32::MAX }),
            8 => put(&mut input, 585, 0),
            9 => input.push(choice as u8),
            10 => put(&mut input, 553, (choice % 32) as u32),
            11 => put(&mut input, 557, if choice & 1 == 0 { 0 } else { u32::MAX }),
            _ => {}
        }
        let oracle = Sim::load::<Twins<false>>(&input);
        if let Ok(game) = &oracle {
            accepted += 1;
            hashes[24..].copy_from_slice(&game.hash().to_le_bytes());
        } else {
            refused += 1;
        }
        let got = k::gc_twin_reload(&input, &hashes, &mut rows, &mut buf);
        if !matches!(got, Ok(r) if (r==0)==oracle.is_ok() && r<100) {
            panic!("case {case} seed {SEED:#x}, Rust {:?}, K {got:?}, input {input:02x?}",
                   oracle.map(|game| game.hash()));
        }
    }
    assert!(accepted > 0 && refused > 0);
    println!("{{\"seed\":\"{SEED:#x}\",\"accepted\":{accepted},\"refused\":{refused}}}");
}
