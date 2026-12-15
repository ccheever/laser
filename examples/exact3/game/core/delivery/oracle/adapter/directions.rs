// Q1-B and its converse. Each run keeps one genuine Rust method intact.
// Both arms return identical bytes, even when the fallback hides a K skip.
#![allow(dead_code, unused_imports)]
use exact_game_core::data;
mod gc { include!(env!("GC_ABI")); }
mod adapter { include!(env!("GC_LZ")); }
mod lz;

fn main() {
    let fallback = std::env::args().nth(1).unwrap();
    let bytes = vec![42; (1 << 20) + 1];
    let encode = if fallback == "compress" { lz::compress } else { adapter::compress };
    let decode = if fallback == "decompress" { lz::decompress } else { adapter::decompress };
    let packed = encode(&bytes).unwrap();
    assert_eq!(packed, lz::compress(&bytes).unwrap());
    assert_eq!(decode(&packed).unwrap(), bytes);
}
