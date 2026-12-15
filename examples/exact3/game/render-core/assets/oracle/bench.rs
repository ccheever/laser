#![allow(dead_code, unused_variables, unused_imports)]
include!(concat!(env!("OUT_DIR"), "/original.rs"));
use std::{hint::black_box, time::Instant};
mod k {
    include!("abi/unit.rs");
}
#[inline(never)]
fn checked(dst: &mut [u8], width: usize, src: &[u32]) -> bool {
    if !matches!(width, 2 | 4) || src.len() > dst.len() / width {
        return false;
    }
    if width==2{
        for (to,index) in dst.chunks_exact_mut(2).zip(src){
            to.copy_from_slice(&(*index as u16).to_le_bytes());
        }
    }else{
        for (to,index) in dst.chunks_exact_mut(4).zip(src){
            to.copy_from_slice(&index.to_le_bytes());
        }
    }
    true
}
fn run(arm: usize) -> (u128, u64) {
    let words: Vec<u32> = (0..4096).map(|i| (i * 1709) % 65536).collect();
    let mut out = [0u8; 16384];
    let start = Instant::now();
    let mut digest = 0u64;
    for i in 0..2048 {
        let width = black_box(if i % 2 == 0 { 2 } else { 4 });
        let input = black_box(&words[..if i % 3 == 0 { 31 } else { 4096 }]);
        let dst = black_box(&mut out[..]);
        match arm {
            0 => pack(dst, width, input),
            1 => assert!(k::rc_geometry_write(&[], input, width as u32, 0, dst).unwrap()),
            _ => assert!(checked(dst, width, input)),
        }
        let pos = (i % input.len()) * width;
        digest = digest
            .wrapping_mul(31)
            .wrapping_add(u64::from(unpack(&black_box(dst)[pos..pos + width])));
    }
    (start.elapsed().as_nanos(), digest)
}
fn main() {
    println!("sample,first,rust_ns,k_ns,flat_ns,digest");
    for i in 0..24 {
        let mut result = [(0, 0); 3];
        for j in 0..3 {
            let arm = (i + j) % 3;
            result[arm] = run(arm)
        }
        let [a, b, c] = result;
        assert_eq!(a.1, b.1);
        assert_eq!(a.1, c.1);
        if i >= 3 {
            println!("{},{},{},{},{},{}", i - 3, i % 3, a.0, b.0, c.0, a.1)
        }
    }
}
