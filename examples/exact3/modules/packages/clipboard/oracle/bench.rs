use std::{hint::black_box, time::Instant};
mod clipboard;
fn main(){
    let data: Vec<u8>=(0..4096).map(|i| (i*31) as u8).collect();
    let k=std::env::args().nth(1).unwrap()=="k";
    let now=Instant::now();
    let mut total=0u64;
    for _ in 0..8192 {
        let input=black_box(&data);
        total+=black_box(if k {clipboard::clip_crc(input).unwrap()} else {exact_pkg_clipboard::crc32_ieee(input)}) as u64;
    }
    println!("{} {}",now.elapsed().as_nanos(),total);
}
