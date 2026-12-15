include!("abi/regions.rs");
use std::{hint::black_box,time::Instant};

fn main() {
    let source = "/*region.data*/;/*region.source*/;/*region.kernel*/;/*region.redirects*/;/*region.hints*/";
    let data = "route-π".repeat(32);
    let rust = || loader_from(black_box(source),"/kernel.js",&data,"hint",Some("0"),true).unwrap();
    let k = || {
        let mut dst=vec![0;source.len()+data.len()+32];
        let n=ffi::web_regions_loader_from(black_box(source.as_bytes()),b"/kernel.js",data.as_bytes(),b"hint",b"0",true,true,&mut dst,&mut [0]).unwrap();
        dst.truncate(n.try_into().unwrap());
        String::from_utf8(dst).unwrap()
    };
    assert_eq!(rust(),k());
    let sample = |f:&dyn Fn()->String| {
        let start=Instant::now();
        let mut sum=0;
        for _ in 0..10000 {sum+=black_box(f()).len();}
        (start.elapsed().as_nanos(),sum)
    };
    println!("loader-five,10000 calls,Rust retained capacity {},K retained capacity {},payload {}",rust().capacity(),k().capacity(),rust().len());
    println!("rust_ns,k_ns,rust_control_ns,checksum");
    for i in 0..12 {
        let (a,b)=if i%2==0 {(sample(&rust),sample(&k))} else {
            let b=sample(&k);
            (sample(&rust),b)
        };
        let control=sample(&rust);
        assert_eq!(a.1,b.1);
        if i>=1 {println!("{},{},{},{}",a.0,b.0,control.0,b.1);}
    }
}
