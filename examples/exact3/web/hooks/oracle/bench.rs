#![allow(dead_code)]
mod events {
    pub mod reach { pub struct EdgeMargin; }
    include!(concat!(env!("TMPDIR"), "/replace.rs"));
}
mod emission {
    include!(concat!(env!("RUST_TREE"), "/web/src/control/emission.rs"));
}
include!(concat!(env!("TMPDIR"), "/abi/hooks.rs"));
use std::hint::black_box;
fn main() {
    let template="before/*control.visit*/after";
    let body="if(n===active)last=n;else edit(n);";
    let mut pairs=vec![];
    pairs.extend(5u32.to_le_bytes());
    pairs.extend((body.len() as u32).to_le_bytes());
    pairs.extend(b"visit");
    pairs.extend(body.as_bytes());
    let mut dst=[0u8;128];
    let expected=emission::parts(template,&[("visit",body)]).unwrap();
    for round in 0..6 {
        for k in [round%2==0,round%2==1] {
            let t=std::time::Instant::now();
            for _ in 0..10000 {
                if k {
                    let n=web_hooks_parts(black_box(template.as_bytes()),black_box(&pairs),&mut dst).unwrap();
                    assert_eq!(&dst[..n as usize],expected.as_bytes());
                } else {
                    assert_eq!(emission::parts(black_box(template),black_box(&[("visit",body)])).unwrap(), expected);
                }
            }
            println!("visit 10000 {round} {} {} ns",if k {"K"} else {"Rust"},t.elapsed().as_nanos());
        }
    }
}
