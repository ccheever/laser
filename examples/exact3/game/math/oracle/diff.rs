use exact_game_math as m;
use m::Lerp;
use std::io::{BufWriter, Write};
include!(concat!(env!("O"), "/native/math.rs"));

fn bits(x: f32) -> u32 {
    if x.is_nan() { 0x7fc00000 } else { x.to_bits() }
}

fn reference(src: &[u32]) -> Vec<u32> {
    let [a,b,t]=std::array::from_fn(|i| f32::from_bits(src[i]));
    vec![bits(a.lerp(b,t))]
}

fn main() {
    let mut file = BufWriter::new(std::fs::File::create("cases.bin").unwrap());
    let mut count = 0;
    let mut check = |src: &[u32]| {
        let want=reference(src);
        let mut dst=[0xdeadbeef; 256];
        let n=ffi::gm_probe(src,&mut dst).unwrap() as usize;
        assert_eq!(n,want.len());
        for (i,&v) in want.iter().enumerate() {
            assert_eq!(dst[i],v,"case {count} word {i} src {src:x?}");
        }
        assert!(dst[n..].iter().all(|&x|x==0xdeadbeef));
        for x in [src.len() as u32,n as u32].iter().chain(src).chain(&want) {
            file.write_all(&x.to_le_bytes()).unwrap();
        }
        count+=1;
    };
    let edge=[0,0x80000000,1,2,0x7fffff,0x800000,0x3f7fffff,0x3f800000,
        0x3f800001,0x40000000,0x7f7fffff,0xff7fffff,0x7f800000,0xff800000,
        0x7fc00000,0xffc00001,0x7f800001,0xff800001,1e8f32.to_bits(),1e38f32.to_bits()];
    for a in edge { for b in edge { for t in [0,0x80000000,0x3f000000,0x3f7fffff,0x3f800000] {
        check(&[a,b,t]);
    }}}
    let mut seed=0x917abe33u32;
    let mut next=|| {seed=seed.wrapping_mul(1664525).wrapping_add(1013904223); seed};
    for _ in 0..10000 { check(&[next(),next(),next()]); }
    println!("native {count} cases");
}
