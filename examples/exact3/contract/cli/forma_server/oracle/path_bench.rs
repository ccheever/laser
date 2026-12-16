#![allow(dead_code,unused_imports)]
use std::{path::{Path,PathBuf},time::Instant,hint::black_box};
mod fs_ffi {include!("abi/server.rs");}
include!("path.rs");
include!("packet.rs");
include!("args_reference.rs");

fn time(k:bool)->u128 {
    let base=(0..32).rev().map(|i|(
        PathBuf::from(format!("./images/{}/./icon{}.svg",i%9,i%13)),
        if i%2==0 {"icon"} else {"layer"},
        (i%3==0).then(||PathBuf::from("./lib//icons")))).collect::<Vec<_>>();
    let mut expected=base.clone();
    expected.sort_unstable();
    expected.dedup();
    let begin=Instant::now();
    for _ in 0..2048 {
        let mut svgs=black_box(base.clone());
        let result=if k {
            svg_order(&svgs)
        }else{
            svgs.sort_unstable();
            svgs.dedup();
            svgs
        };
        assert_eq!(black_box(&result),&expected);
    }
    begin.elapsed().as_nanos()
}
fn main(){
    let arm=std::env::args().nth(1);
    for pair in 0..12{
        if let Some(which)=&arm {std::println!("{}",time(which=="k"));continue}
        let first=time(pair%2==1);
        let second=time(pair%2==0);
        let control=time(false);
        let (rust,k)=if pair%2==0{(first,second)}else{(second,first)};
        std::println!("{pair},{rust},{k},{control}");
    }
}
