use std::{hint::black_box, time::Instant};

fn batch(k: bool, rows: &[[&[u8];5]]) -> u32 {
    let mut sum = 0;
    for _ in 0..4096 {
        for row in rows {
            let [r,a,b,c,d] = *black_box(row);
            let value = if k {
                ffi::at_typography_geometry(r,a,b,c,d).unwrap()
            } else {
                native(r,a,b,c,d)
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
    let rows: &[[&[u8];5]]=include!("bench_rows.inc");
    let k=std::env::args().nth(1).unwrap()=="k";
    let warm=batch(k,rows);
    let start=Instant::now();
    let sum=batch(k,rows);
    let ns=start.elapsed().as_nanos();
    assert_eq!(sum,warm);
    println!("{} {} {}",rows.len()*4096,ns,sum);
}
