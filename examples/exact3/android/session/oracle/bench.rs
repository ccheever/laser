use exact_android_session::runtime_vector::*;
use exact_vector::record::{Record,Align};
use std::{hint::black_box,time::Instant};
include!(env!("K_BINDINGS"));
fn main() {
    let targets:Vec<_>=(0..4096).map(|i|HwuiHitTarget{x:i as f32,y:0.,series_idx:0,point_idx:i,label:String::new()}).collect();
    let scene=HwuiVectorScene{record:Record{view_box:None,align:Align::None,slice:false,label:None,nodes:vec![],rows:vec![]},ops:vec![],hit_targets:targets};
    let xs:Vec<_>=scene.hit_targets.iter().map(|t|t.x.to_bits()).collect();
    let run=|k:bool| {
        let t=Instant::now();
        let mut sum=0u64;
        for i in 0..100000u32 {
            let x=black_box(((i*73)%4096) as f32+0.5);
            let j=if k {ffi::and_scrub(black_box(&xs),x).unwrap()} else {black_box(&scene).scrub_target(x).unwrap().point_idx};
            sum+=j as u64;
        }
        (sum,t.elapsed().as_nanos())
    };
    println!("chart-scrub, 100000 queries on 4096 targets, Rust ns, K ns, checksum");
    println!("input bytes Rust {} K {}",scene.hit_targets.capacity()*size_of::<HwuiHitTarget>(),xs.capacity()*size_of::<u32>());
    for i in 0..9 {
        let (r,k)=if i%2==0 {(run(false),run(true))} else {let k=run(true);(run(false),k)};
        assert_eq!(r.0,k.0);
        println!("{},{},{}",r.1,k.1,r.0);
    }
}
