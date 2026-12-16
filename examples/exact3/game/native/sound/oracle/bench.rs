// One million mono interleaves of eight stereo frames
fn one(use_k:bool,i:u32)->u64 {
    let planar=black_box([i as f32;16]);
    let mut dst=[0f32;8];
    if use_k {
        assert!(k::ns_mix(&planar,&mut dst,1,1,false,false,false).unwrap());
    }else{
        let (left,right)=planar.split_at(8);
        let (silent,swapped,k,out)=(false,false,1,&mut dst);
        let channels=1;
// extract src/handoff.rs |for (f, frame)|        let refused =
    }
    black_box(dst)[i as usize%8].to_bits() as u64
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
