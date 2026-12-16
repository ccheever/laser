include!("hosting.rs");
include!("digest.rs");

fn main() {
    use std::{hint::black_box, time::Instant};
    let inputs: [&[u8];4] = [b"SecureType", b"Record(Open(\"/\"))", b"Carrier", b"selection None"];
    let rust = || {
        let mut h=0;
        let start=Instant::now();
        for _ in 0..25000 {
            for bytes in inputs {h=digest(black_box(h),black_box(bytes));}
        }
        (h,start.elapsed().as_nanos())
    };
    let k = || {
        let mut h=0;
        let start=Instant::now();
        for _ in 0..25000 {
            for bytes in inputs {h=ffi::ses_hosting_digest(black_box(h),black_box(bytes)).unwrap();}
        }
        (h,start.elapsed().as_nanos())
    };
    for round in 0..13 {
        let (r,l) = if round%2==0 {(rust(),k())} else {
            let l=k();
            (rust(),l)
        };
        let control=rust();
        assert_eq!(r.0,l.0);
        assert_eq!(r.0,control.0);
        if round!=0 {println!("{} {} {} {}",r.0,r.1,l.1,control.1);}
    }
}
