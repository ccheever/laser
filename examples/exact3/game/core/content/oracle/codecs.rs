// External game data is the oracle for the closed reader tags. Floating
// comparisons here concern canonical byte strings, never host NaN payloads.
use exact_game_core::data::{self, Data};
#[allow(dead_code, unused_imports)]
mod k {
    include!(env!("CONTENT_ABI"));
}
fn canonical<T: Data>(b: &[u8]) -> u32 {
    match data::decode::<T>(b) {
        Err(_) => 493,
        Ok(v) if data::encode(&v) != b => 494,
        _ => 0,
    }
}
fn main() {
    let mut x = 0x81d0_da73_91fc_309bu64;
    let mut total = 0;
    let mut accepted = 0;
    let mut present = 0;
    let mut bytes = Vec::new();
    let mut keys = Vec::new();
    for i in 0..1_000_000 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        let kind = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 13][i % 13];
        bytes.clear();
        let width = [1, 1, 2, 4, 8, 1, 2, 4, 8, 4, 8, 8, 0, 8][kind as usize];
        if kind >= 11 {
            bytes.extend(8u32.to_le_bytes());
        }
        bytes.extend(&x.to_le_bytes()[..width]);
        if kind == 0 && i % 3 == 0 {
            bytes[0] &= 1;
        }
        if kind == 13 && i % 3 == 0 {
            bytes[4..].copy_from_slice(b"ok\x00\ntext");
        }
        match (x >> 25) % 7 {
            0 => bytes.truncate((x as usize) % bytes.len()),
            1 => bytes.push(x as u8),
            2 if kind >= 11 => bytes[..4].fill(255),
            _ => {}
        }
        let status = match kind {
            0 => canonical::<bool>(&bytes),
            1 => canonical::<u8>(&bytes),
            2 => canonical::<u16>(&bytes),
            3 => canonical::<u32>(&bytes),
            4 => canonical::<u64>(&bytes),
            5 => canonical::<i8>(&bytes),
            6 => canonical::<i16>(&bytes),
            7 => canonical::<i32>(&bytes),
            8 => canonical::<i64>(&bytes),
            9 => canonical::<f32>(&bytes),
            10 => canonical::<f64>(&bytes),
            11 => canonical::<Vec<u8>>(&bytes),
            13 => canonical::<String>(&bytes),
            _ => unreachable!(),
        };
        assert_eq!(
            k::gc_content_codec(kind, &bytes).unwrap(),
            status,
            "case {i} kind {kind} {bytes:02x?}"
        );
        accepted += usize::from(status == 0);
        let dynamic = format!("\0key\n{x}µ");
        let list = ["", "ab", "a", "\n", &dynamic, "🌍"];
        let listed = &list[..x as usize % 7];
        let key = list[(x >> 17) as usize % 6];
        keys.clear();
        for word in listed {
            keys.extend((word.len() as u32).to_le_bytes());
            keys.extend(word.as_bytes());
        }
        let rust = listed.contains(&key);
        assert_eq!(
            k::gc_content_declared(&keys, key.as_bytes()).unwrap(),
            rust,
            "case {i} list {listed:?} key {key:?}"
        );
        present += usize::from(rust);
        total += 1;
    }
    println!("codec {total} {accepted}");
    println!("declared {total} {present}");
}
