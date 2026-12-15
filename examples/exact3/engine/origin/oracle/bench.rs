use std::hint::black_box;
use std::time::Instant;
mod k {
    include!(env!("EO_ABI"));
}
include!(env!("EO_FIELD"));

fn sample(lookup: impl Fn(u32) -> u32, inputs: &[u32]) -> (u128,u64) {
    let start=Instant::now();
    let mut total=0u64;
    for _ in 0..256 {
        for &place in inputs {
            total+=black_box(lookup(black_box(place))) as u64;
        }
    }
    (start.elapsed().as_nanos(),total)
}
fn main() {
    let inputs:Vec<u32>=(0..1024).map(|i| (i*37)%257).collect();
    println!("pair,rust_ns,k_ns,checksum");
    for i in 0..11 {
        let rust=|| sample(field_number,&inputs);
        let laser=|| sample(|p| k::eo_field_number(p).unwrap(),&inputs);
        let (a,b)=if i%2==0 {(rust(),laser())} else {
            let k=laser();
            (rust(),k)
        };
        assert_eq!(a.1,b.1);
        println!("{i},{},{},{}",a.0,b.0,a.1);
    }
    let max=black_box(u32::MAX);
    assert_eq!(k::eo_field_number(max), Ok(field_number(max)));
    assert_eq!(k::eo_field_number(max), Ok(0));
}
