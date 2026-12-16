extern crate export_k as k;
use std::hint::black_box;
fn main() {
    let mode=std::env::args().nth(1).unwrap();
    let input:&[&str]=include!("contexts.rs");
    let mut sum=0u64;
    let mut buf=vec![0;4096];
    let n=20000;
    let start=std::time::Instant::now();
    for _ in 0..n {
        for &s in black_box(input) {
            let raw=if mode=="k" {
                let size=k::forma_export_named(s.as_bytes(),&mut buf).unwrap() as usize;
                &buf[..size]
            } else {
                buf=samples::named(s);
                &buf[..]
            };
            for &b in black_box(raw) {sum=sum.wrapping_mul(31).wrapping_add(b as u64)}
        }
    }
    println!("{} {} {}",start.elapsed().as_nanos(),n*input.len(),sum)
}
