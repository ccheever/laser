// Safe Rust only. Each function has the shape of a mistake of LLVM that we met from Laser, and the number is that of the table in LLP 0068.007.000. check.py builds this with and without optimization.
#![forbid(unsafe_code)]
use std::hint::black_box;
const MUCH: usize = 0x2000_0002;

// 1
#[inline(never)] pub fn falling(xs: &[u8]) -> u32 {
    let mut last: u32 = 1;
    for (i, x) in xs.iter().enumerate().take(64) { if *x == 0 { last = 4227858432 - i as u32 * 67108864; } }
    last
}
// 1
#[inline(never)] pub fn falling_bytes(xs: &[u8]) -> u8 {
    let mut last: u8 = 1;
    for i in 0..xs.len().min(64) { if xs[i] == 0 { last = 252 - i as u8 * 4; } }
    last
}
// 2
#[inline(never)] pub fn either(a: f32, b: f32, c: f32) -> bool { a < c || b < c }
// 17
#[inline(never)] pub fn four(ys: &[u32; 4], xs: &[i16; 4]) -> [bool; 4] {
    let a = u32::try_from(xs[0]).unwrap_or(7);
    let b = u32::try_from(xs[1]).unwrap_or(7);
    let c = u32::try_from(xs[2]).unwrap_or(7);
    let d = u32::try_from(xs[3]).unwrap_or(7);
    [ys[0] < a, ys[1] < b, ys[2] < c, ys[3] < d]
}
// 17
#[inline(never)] pub fn four_bytes(ys: &[u32; 4], xs: &[i8; 4]) -> [bool; 4] {
    std::array::from_fn(|i| ys[i] < u32::try_from(xs[i]).unwrap_or(7))
}
// 26
#[inline(never)] pub fn above(xs: &[u8; 16]) -> [u8; 16] {
    std::array::from_fn(|i| { let i = i as u8; if xs[i as usize] > i.wrapping_sub(1) { xs[i as usize].wrapping_sub(i) } else { 0 } })
}
// 26
#[inline(never)] pub fn above_loop(xs: &[u8; 16], out: &mut [u8; 16]) {
    for i in 0..16 { out[i] = if xs[i] > (i as u8).wrapping_sub(1) { xs[i].wrapping_sub(i as u8) } else { 0 }; }
}
// 21
#[inline(never)] pub fn moved(h: &mut [u32; 64]) { h[0..25].fill(0); h.copy_within(12..32, 0); }
// 21
#[inline(never)] pub fn moved_all(h: &mut [u32; 64]) { h[..25].fill(0); let t: [u32; 20] = h[12..32].try_into().unwrap(); h[..20].copy_from_slice(&t); }
// 24
#[inline(never)] pub fn marks(xs: &mut [u32; 64], go: &[u8; 256], next: &[u8; 256]) -> u32 {
    let (mut k, mut i) = (0u32, 0u32);
    loop {
        let j = (i & 63) as usize;
        i += 1;
        xs[j] = 0;
        loop {
            let h = (k & 255) as usize;
            if go[h] == 0 { return i; }
            let leave = next[h] != 0;
            k += 1;
            xs[j] = 1;
            if leave { break; }
        }
    }
}
// 22, which is there on x86-64 only
#[inline(never)] pub fn low_or_one(x: u64) -> u64 { let y = x as u32; if y > 1 { x } else { 1 } }
// 25
#[inline(never)] pub fn same(a: &[u8; MUCH], b: &[u8; MUCH]) -> bool { a == b }

fn main() {
    let mut s = 88172645463325252u64;
    let mut next = move || { s ^= s << 13; s ^= s >> 7; s ^= s << 17; s >> 20 };
    for _ in 0..2000 {
        let xs: Vec<u8> = (0..64).map(|_| (next() % 9) as u8).collect();
        println!("falling {}", falling(black_box(&xs)));
        println!("falling_bytes {}", falling_bytes(black_box(&xs)));
        let any = |n: u64| match n % 4 { 0 => f32::from_bits(0x7fa0_0000), 1 => 1.0, 2 => -1.0, _ => 0.0 };
        println!("either {}", either(black_box(any(next())), black_box(any(next())), black_box(any(next()))));
        let ys: [u32; 4] = std::array::from_fn(|_| next() as u32 % 40000);
        println!("four {:?}", four(black_box(&ys), black_box(&std::array::from_fn(|_| next() as i16))));
        println!("four_bytes {:?}", four_bytes(black_box(&ys.map(|y| y % 200)), black_box(&std::array::from_fn(|_| next() as i8))));
        let zs: [u8; 16] = std::array::from_fn(|_| next() as u8);
        println!("above {:?}", above(black_box(&zs)));
        let mut out = [0; 16];
        above_loop(black_box(&zs), &mut out);
        println!("above_loop {:?}", out);
        let mut h: [u32; 64] = std::array::from_fn(|_| next() as u32);
        let mut k = h;
        moved(black_box(&mut h));
        println!("moved {:?}", &h[..25]);
        moved_all(black_box(&mut k));
        println!("moved_all {:?}", &k[..25]);
        let go: [u8; 256] = std::array::from_fn(|i| (i < 200 && next() % 90 > 0) as u8);
        let n: [u8; 256] = std::array::from_fn(|_| (next() % 2) as u8);
        let mut m = [9; 64];
        let r = marks(black_box(&mut m), black_box(&go), black_box(&n));
        println!("marks {} {:?}", r, m);
        println!("low_or_one {}", low_or_one(black_box(next() << (next() % 40))));
    }
    let a: Box<[u8; MUCH]> = vec![0u8; MUCH].into_boxed_slice().try_into().unwrap();
    let mut b = a.clone();
    b[1000] = 1;
    println!("same {}", same(black_box(&a), black_box(&b)));
}
