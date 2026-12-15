include!("reference.rs");
include!("webrouting.rs");
use std::{hint::black_box, time::Instant};
fn main() {
    let s = include_str!("route-session.js");
    let run = |k: bool| {
        let start=Instant::now();
        for j in 0..100 {
            let text=black_box(s);
            let yes=black_box(j%2==0);
            let result=if k {
                let mut dst=vec![0;text.len()];
                let n=ffi::web_routing_select(text.as_bytes(),b"tabs",yes as u8,&mut dst).unwrap();
                dst.truncate(usize::try_from(n).unwrap());
                String::from_utf8(dst).unwrap()
            } else {select_template(text,"tabs",yes)};
            black_box(result);
        }
        start.elapsed().as_nanos()/100
    };
    for i in 0..16 {
        let (r,k)=if i%2==0 {(run(false),run(true))} else {let k=run(true);(run(false),k)};
        let noise=run(false);
        if i>0 {println!("{r} {k} {noise}");}
    }
}
