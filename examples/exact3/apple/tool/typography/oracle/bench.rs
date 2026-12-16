use std::{hint::black_box, time::Instant};

fn batch(k: bool, rows: &[Vec<u8>]) -> u32 {
    let mut sum = 0;
    for _ in 0..4096 {
        for row in rows {
            let r = black_box(row.as_slice());
            let value = if k {
                ffi::at_typography_geometry(r, b"[23,55,87]", b"[23,55,87]", b"ink", b"ink").unwrap()
            } else {
                native(r, b"[23,55,87]", b"[23,55,87]", b"ink", b"ink")
            };
            sum += black_box(value);
        }
    }
    sum
}

#[inline(never)]
fn native(pairs: &[u8], a: &[u8], b: &[u8], c: &[u8], d: &[u8]) -> u32 {
    if pairs.len()!=96 { return 256; }
    let mut flags = 0;
    for (i,pair) in pairs.chunks_exact(16).enumerate() {
        let x=f64::from_le_bytes(pair[..8].try_into().unwrap());
        let y=f64::from_le_bytes(pair[8..].try_into().unwrap());
        if !(x.is_finite() && y.is_finite() && (x-y).abs()<=1.0/64.0+1e-9) { flags |= 1<<i; }
    }
    if a.is_empty() || a!=b { flags |= 64; }
    if c.is_empty() || c!=d { flags |= 128; }
    flags
}

include!("abi/typography.rs");
fn main() {
    let rows: Vec<_>=include_bytes!("pairs.bin").chunks_exact(96).map(Vec::from).collect();
    let warm=batch(false,&rows);
    assert_eq!(warm,batch(true,&rows));
    for round in 0..9 {
        let mut sample=[0;2];
        for k in [round%2==1,round%2==0] {
            let start=Instant::now();
            let sum=batch(k,&rows);
            sample[k as usize]=start.elapsed().as_nanos();
            assert_eq!(sum,warm);
        }
        println!("{} {} {} {}",rows.len()*4096,sample[0],sample[1],warm);
    }
}
