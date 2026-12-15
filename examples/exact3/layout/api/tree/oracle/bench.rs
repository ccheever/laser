use exact_layout::*;
use std::{hint::black_box,time::Instant};
include!(env!("TREE_ABI"));

fn sample(mut f: impl FnMut()->bool) -> u128 {
    let start=Instant::now();
    for _ in 0..2000 { assert!(black_box(f())); }
    start.elapsed().as_nanos()
}
fn main(){
    let mut t=SimpleTree::default();
    let k=t.insert(None,BoxStyle::default());
    t.set_text(k," ".repeat(16385)+"x");
    let r=||rendered_text(black_box(&t),black_box(k));
    let l=||ffi::la_rendered_text(black_box(t.text(k).as_bytes()),black_box(t.text_style(k).white_space as u32)).unwrap();
    sample(r);
    sample(l);
    println!("bytes,calls,rust_ns,k_ns,control_ns");
    for i in 0..9 {
        let (a,b)=if i%2==0 {(sample(r),sample(l))} else {let b=sample(l);(sample(r),b)};
        println!("{},2000,{a},{b},{}",t.text(k).len(),sample(r));
    }
}
