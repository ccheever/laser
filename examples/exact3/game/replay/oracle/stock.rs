include!("keeper.rs");
#[allow(dead_code)]
#[path = "cases.rs"]
mod cases;
use exact_game_replay::Capsule;
use exact_game_data::Hasher;
use std::fmt::Write;

fn vector(kind: &str, data: &[u8]) {
    let mut line = String::from(kind);
    line.push(' ');
    for byte in data {
        write!(line, "{byte:02x}").unwrap();
    }
    println!("{line}");
}
fn envelope(data: &[u8]) {
    let code = Capsule::decode(data).err().map_or(0, |e| e.code()[1..].parse::<u32>().unwrap());
    vector("envelope", &[&code.to_le_bytes()[..], data].concat());
}
fn digest(data: &[u8]) -> u64 {
    let mut h = Hasher::new();
    h.bytes(data);
    h.finish()
}
fn main() {
    let data = cases::valid().encode();
    let old = cases::unhex(include_str!("legacy-input.capsule.hex"));
    #[cfg(bench)]
    return bench(&old);
    envelope(&data);
    envelope(&old);
    envelope(&cases::cases()[0].bytes);
    let n = data.len();
    for end in [0,1,7,8,9,14,15,16,19,n-16,n-15,n-12,n-8,n-2] {
        envelope(&data[..end]);
    }
    envelope(&[&data[..], &[1]].concat());
    let mut seed = 1327u64;
    for _ in 0..10 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let mut b = data.clone();
        b[seed as usize % n] ^= 1;
        envelope(&b);
    }
    for size in (0..18).chain([63, 64, 65, n-15]) {
        vector("digest", &[&digest(&data[..size]).to_le_bytes()[..], &data[..size]].concat());
    }
    pins();
}
// Benchmark excludes vector generation.
#[cfg(bench)]
include!("bench.rs");
