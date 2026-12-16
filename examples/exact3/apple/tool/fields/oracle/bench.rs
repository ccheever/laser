#[path="abi/fields.rs"]
mod k;
use std::{hint::black_box, time::Instant};

// Same numeric projection as the K ABI, excluding the JSON host boundary.
#[inline(never)]
fn budget(rows: &[u64], turns: u64, checked: bool) -> u32 {
    if rows.len() % 2 != 0 { return 2; }
    let (mut resizes, mut takes) = (0u64, 0u64);
    for step in rows.chunks_exact(2).skip(1) {
        let (r, ro) = resizes.overflowing_add(step[0]);
        let (t, to) = takes.overflowing_add(step[1]);
        if checked && (ro || to) { return 3; }
        resizes = r;
        takes = t;
    }
    let (allowance, a) = turns.overflowing_add(resizes);
    let (maximum, b) = allowance.overflowing_mul(2);
    if checked && (a || b) { return 3; }
    u32::from(takes <= maximum)
}

fn main() {
    let mut rows: Vec<u64> = (0..64).flat_map(|i| [i % 3, i % 5]).collect();
    rows[3] += 4;
    let mut checksum = 0u64;
    let start = Instant::now();
    let call: fn(&[u64],u64,bool) -> u32 = match std::env::args().nth(1).as_deref() {
        Some("k") => |v,n,c| k::ffi::at_fields_budget(v,n,c).unwrap(),
        _ => budget,
    };
    for turn in 0..500_000 {
        checksum += u64::from(black_box(call)(black_box(&rows),turn % 4,true));
    }
    println!("{} {}",start.elapsed().as_nanos(),checksum);
}
