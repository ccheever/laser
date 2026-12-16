// One million lowercase encodings of 32-byte digests
use std::fmt::Write as _;
// extract src/lib.rs |pub fn hex_encode|///
fn one(use_k:bool,i:u32)->u64 {
    let digest=[i as u8;32];
    let bytes=if use_k {
        let mut b=vec![0;64];
        assert_eq!(k::gb_hex(&digest,&mut b,0).unwrap(),64);
        b
    }else{hex_encode(&digest).into_bytes()};
    black_box(bytes)[i as usize%64] as u64
}
mod k { include!(concat!(env!("PORT"),"/native/port.rs")); }
use std::hint::black_box;
fn main(){
    let use_k=std::env::args().nth(1).unwrap()=="k";
    let t=std::time::Instant::now();
    let mut total=0u64;
    for i in 0..1_000_000u32 {
        total=total.wrapping_add(black_box(one(use_k,black_box(i))));
    }
    println!("{} {total}",t.elapsed().as_nanos());
}
