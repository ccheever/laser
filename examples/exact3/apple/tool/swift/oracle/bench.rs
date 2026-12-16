include!("catalogue.rs");
mod k { include!("abi/swift.rs"); }
use std::hint::black_box;
use std::time::Instant;

fn rust(i: u32) -> String {
    scene_catalogue(i&1!=0,i&2!=0,i&4!=0,i&8!=0,i&16!=0)
}

fn native(i: u32) -> String {
    let mut buf = vec![0; 32];
    let n = k::at_scene_catalogue(i&1!=0,i&2!=0,i&4!=0,i&8!=0,i&16!=0,&mut buf).unwrap();
    assert!((0..=32).contains(&n));
    buf.truncate(n as usize);
    String::from_utf8(buf).unwrap()
}

fn sample(f: fn(u32)->String) -> u128 {
    let f = black_box(f);
    let start = Instant::now();
    for _ in 0..2000 {
        for i in 0..32 { black_box(f(black_box(i))); }
    }
    start.elapsed().as_nanos()
}

fn main() {
    let (mut r,mut k)=(0,0);
    for i in 0..32 {
        let (a,b)=(rust(i),native(i));
        assert_eq!(a,b);
        r+=a.capacity();
        k+=b.capacity();
    }
    println!("rust_ns,k_ns,control_ns,rust_capacity_per_32,k_capacity_per_32");
    for i in 0..24 {
        let (a,b)=if i%2==0 { (sample(rust),sample(native)) }
            else { let b=sample(native); (sample(rust),b) };
        let control=sample(rust);
        if i>=3 { println!("{a},{b},{control},{r},{k}"); }
    }
}
