use exact_text::bidi::resolve;
use std::{hint::black_box,time::Instant};

fn main() {
    let text="Invoice (سعر ١٢٣) \u{2068}אבג 5%\u{2069} + café\t".repeat(32);
    let rounds=256;
    let start=Instant::now();
    let mut hash=0u64;
    for i in 0..rounds {
        let p=resolve(black_box(&text),Some((i&1) as u8));
        let line=p.line(0..p.levels.len());
        for (index,level) in line.order.iter().zip(&line.levels) {
            hash=hash.wrapping_mul(131).wrapping_add((*index as u64)*256+level.unwrap_or(255) as u64);
        }
        hash^=p.checkpoints.len() as u64;
        black_box(p);
    }
    println!("{} {hash}",start.elapsed().as_nanos());
}
