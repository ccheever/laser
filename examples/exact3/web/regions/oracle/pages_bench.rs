use std::{hint::black_box,time::Instant};
fn main() {
    let slots="/*region.data*/;/*region.source*/;/*region.kernel*/;/*region.redirects*/;/*region.hints*/";
    println!("workload,calls,source_bytes,payload,rust_capacity,adapter_capacity,rust_ns,adapter_ns,rust_control_ns");
    for (name, prefix, repeats, calls) in [
        ("five",0,32,10000), ("large-field",0,16384,500), ("split-marker",65531,32,64),
    ] {
        let source="x".repeat(prefix)+slots;
        let data="route-π".repeat(repeats);
        let rust=||loader_from(black_box(&source),"/kernel.js",&data,"hint",Some("0"),true).unwrap();
        let k=||adapted(black_box(&source),"/kernel.js",&data,"hint",Some("0"),true).unwrap();
        let a=rust();
        let b=k();
        assert_eq!(a,b);
        let sample=|f:&dyn Fn()->String| {
            let start=Instant::now();
            let mut sum=0;
            for _ in 0..calls {sum+=black_box(f()).len();}
            let time=start.elapsed().as_nanos();
            assert_eq!(sum,calls*a.len());
            time
        };
        for i in 0..12 {
            let (r,t)=if i%2==0 {(sample(&rust),sample(&k))}
                else {let t=sample(&k); (sample(&rust),t)};
            let control=sample(&rust);
            if i!=0 {
                println!("{name},{calls},{},{},{},{},{r},{t},{control}",
                    source.len(),a.len(),a.capacity(),b.capacity());
            }
        }
    }
}
