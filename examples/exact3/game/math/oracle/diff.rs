use exact_game_math as m;
use m::Lerp;
use std::io::{BufWriter, Write};
include!(concat!(env!("O"), "/native/math.rs"));

fn bits(x: f32) -> u32 {
    if x.is_nan() { 0x7fc00000 } else { x.to_bits() }
}

fn reference(src: &[u32]) -> Vec<u32> {
    let [a,b,t]=std::array::from_fn(|i| f32::from_bits(src[i]));
    vec![bits(a.lerp(b,t)),bits(m::sin(a)),bits(m::cos(a)),bits(m::tan(a)),bits(m::asin(a)),bits(m::acos(a)),bits(m::atan(a)),bits(m::exp(a)),bits(m::ln(a)),bits(m::log2(a)),bits(m::floor(a)),bits(m::ceil(a)),bits(m::round(a)),bits(m::sqrt(a)),bits(m::atan2(a,b)),bits(m::powf(a,b))]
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
    for cut in [0x502364ce_u32,0x552f6dfd,0x39800000,0x3f490fda,0x4016cbe3,0x407b53d1,0x40afeddf,0x40e231d5,0x4dc90fdb,0x4c800000,0x42b17218,0x42cff1b5,0x3f800000,0x3f980000,0x3f300000,0x401c0000,0x3ee00000,0x3eb17218,0x3f851592,0x3f9cc471,0x3fddb3d7] {
        for x in cut-4..=cut+4 {for y in [0x3f000000,0xc0400000,0x4d000001,0xcd000001] {
            check(&[x,y,0]); check(&[x|0x80000000,y,0]);
        }}
    }
    for _ in 0..50000 {
        let a=(next() as i32 as f32)/268435456.0;
        let b=(next() as i32 as f32)/67108864.0;
        check(&[a.to_bits(),b.to_bits(),next()]);
    }
    for _ in 0..50000 { check(&[next(),next(),next()]); }
    println!("native {count} cases");
}
