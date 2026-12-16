#![allow(dead_code)]
include!("images.in");
use std::{hint::black_box, time::Instant};

include!("catalogue.in");
#[path = "../src/build/scene_headers.rs"]
mod stock;
#[allow(dead_code, unused_imports)]
mod k {
    include!(env!("AT_SOURCES_ABI"));
}

fn scene(flags: u8, port: bool) -> (&'static str, &'static str) {
    let [a,v,n,t,i,g] = [1,2,4,8,16,32].map(|b| flags & b != 0);
    if port {
        CATALOGUE[k::at_scene_headers(a,v,n,t,i,g).unwrap() as usize]
    } else {
        stock::scene_headers(a,v,n,t,i,g)
    }
}

fn timed(mut task: impl FnMut(), reps: usize) -> u128 {
    let start = Instant::now();
    for _ in 0..reps { task(); }
    start.elapsed().as_nanos()
}

fn sample(name: &str, mut trial: impl FnMut(bool) -> u128) {
    for i in 0..23 {
        let mut ns = [0;3];
        for slot in if i%2==0 {[0,1,2]} else {[1,0,2]} {
            ns[slot] = trial(slot==1);
        }
        if i>=2 { println!("{name} {} {} {}",ns[0],ns[1],ns[2]); }
    }
}

fn main() {
    for flags in 0..64 { assert_eq!(scene(flags,false),scene(flags,true)); }
    let p=contract::compile_path(&root().join("apps/apple-images/app.contract")).unwrap();
    let v=views::project(&p);
    assert_eq!(images::plan_uses_image_load(&p),k::at_plan_uses_image_load(&v.nodes,&v.events).unwrap());
    sample("events", |port| timed(|| {
        let value=if port {
            k::at_plan_uses_image_load(black_box(&v.nodes),black_box(&v.events)).unwrap()
        } else { images::plan_uses_image_load(black_box(&p)) };
        black_box(value);
    },32768));
    sample("scene", |port| timed(|| {
        for flags in 0..64 { black_box(scene(black_box(flags),port)); }
    },4096));
}
