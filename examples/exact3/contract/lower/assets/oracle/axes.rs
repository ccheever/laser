#[path="font_axes.rs"]
mod reference;

fn hex(s: &[u8]) -> String {
    s.iter().map(|b| format!("{b:02x}")).collect()
}
fn axes(s: &[u8]) -> [u32;5] {
    let a=reference::read(s);
    let mut result=[0;5];
    for (i,pair) in [a.wght,a.wdth].into_iter().enumerate() {
        if let Some([a,b])=pair {
            result[0]|=1<<i;
            result[i*2+1]=a.to_bits();
            result[i*2+2]=b.to_bits();
        }
    }
    result
}
fn probe(s: &[u8]) {
    let [m,a,b,c,d]=axes(s);
    println!("axes\t{}\t{m}\t{a}\t{b}\t{c}\t{d}",hex(s));
}

include!("inputs.rs");

fn sample() -> Vec<u8> {
    font(&[(b"opsz",8.,14.,144.),(b"wght",100.,400.,1000.),(b"wdth",25.,100.,151.)])
}

#[cfg(not(bench))]
fn main() {
    original();
    let data=sample();
    let mut other=data.clone();
    other[12..16].copy_from_slice(b"head");
    probe(&other);
    for n in [0,4,5,6,12,16,27,28,39,40,44,59,60,79,80,99,100,103,104] {
        let mut s=data[..n].to_vec();
        if n>=28 {s[24..28].copy_from_slice(&(u32::try_from(n-28).unwrap()).to_be_bytes());}
        probe(&s);
    }
    // Same axes with the directory entry first, second or fourth.
    let two=font(&[(b"wght",100.,400.,900.),(b"wdth",50.,100.,150.)]);
    for tags in [&[][..], &[b"head"], &[b"head", b"FVAR", b"name"], &[b"fvar"]] {
        let mut bytes=two.clone();
        for tag in tags.iter().rev() {
            let mut row=[0;16];
            row[..4].copy_from_slice(*tag);
            bytes.splice(12..12,row);
        }
        // A first fvar of zero length masks the later usable one.
        bytes[5]+=tags.len() as u8;
        bytes[23+tags.len()*16]+=16*tags.len() as u8;
        probe(&bytes);
    }
    let mut later=data.clone();
    later.splice(12..12, *b"fvar0000xxxxxxxx");
    later[5]=2;
    later[39]=44;
    probe(&later);
    for offset in [20,24] {
        let mut s=data.clone();
        s[offset..offset+4].fill(255);
        probe(&s);
    }
    probe(&font(&[(b"wght",20.,0.,20.), (b"wdth",1.,0.,-1.)]));
    probe(&font(&[(b"wght",1.,0.,2.),(b"wght",-10.,0.,0.5)]));
    let mut seed=0x5da75821u32;
    for _ in 0..32 {
        let mut s=data.clone();
        for pos in [68,76,88,96] {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            s[pos..pos+4].copy_from_slice(&seed.to_be_bytes());
        }
        probe(&s);
    }
}

#[cfg(bench)]
mod ffi;
#[cfg(bench)]
fn main() {
    use std::{hint::black_box,time::Instant};
    let s=sample();
    let k=|s:&[u8]|{
        let mut words=[0;4];
        let m=ffi::cl_font_axes_read(s,s.len() as u64,false,&mut words).unwrap();
        [m,words[0],words[1],words[2],words[3]]
    };
    assert_eq!(axes(&s),k(&s));
    for i in 0..9 {
        let mut ns=[0;2];
        for j in [i%2,1-i%2] {
            let start=Instant::now();
            for _ in 0..200000 {
                black_box(if j==0 {axes(black_box(&s))} else {k(black_box(&s))});
            }
            ns[j]=start.elapsed().as_nanos();
        }
        println!("{}\t{}",ns[0],ns[1]);
    }
}
