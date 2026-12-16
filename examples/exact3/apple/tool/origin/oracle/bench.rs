use std::{hint::black_box,time::Instant};
mod k { include!("abi/group.rs"); }
mod origin { pub struct Origin { pub account: Option<String> } }
include!("transport.rs");

#[inline(never)]
fn sample<const K: bool>(rounds: u32, origin: &origin::Origin) -> (u128,u32) {
    let mut count = 0;
    let start = Instant::now();
    for i in 0..rounds {
        let enabled = black_box(i & 1 != 0);
        let entry = black_box((i & 2 != 0).then_some(origin));
        let answer = if K {
            k::at_origin_transport(enabled,entry.is_some_and(|p|p.account.is_some())).unwrap()
        } else {
            transport(enabled,entry)
        };
        count += black_box(answer) as u32;
    }
    (start.elapsed().as_nanos(), count)
}
fn main() {
    let origin = origin::Origin{account: Some(String::new())};
    let n = 1_000_000;
    println!("pair,rust_ns,k_ns,rust_control_ns,calls,yes");
    for i in 0..22 {
        let (r,k) = if i%2==0 {
            (sample::<false>(n,&origin),sample::<true>(n,&origin))
        } else {
            let k=sample::<true>(n,&origin);
            (sample::<false>(n,&origin),k)
        };
        let control=sample::<false>(n,&origin);
        assert_eq!((r.1,k.1,control.1),(n/4,n/4,n/4));
        if i!=0 {println!("{i},{},{},{},{n},{}",r.0,k.0,control.0,r.1);}
    }
}
