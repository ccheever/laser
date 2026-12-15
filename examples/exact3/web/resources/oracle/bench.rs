include!("webresources.rs");
type Checked<T> = Result<T,String>;
struct Plan(bool);
mod projection {
    pub mod nodes { pub fn scoped_ids(p: &crate::Plan) -> bool { p.0 } }
}
mod active { pub mod events { include!("replace.rs"); } }
include!("each.rs");
use std::{hint::black_box,time::Instant};
fn main() {
    let src=include_str!(concat!(env!("RUST_TREE"),"/web/src/resource.js"));
    let rust=|| each_runtime(&Plan(true),black_box(src),true).unwrap().into_bytes();
    let k=|| {
        let mut dst=vec![0;src.len()+128];
        let n=web_resource_each_runtime(black_box(src.as_bytes()),1,1,&mut dst).unwrap();
        dst.truncate(n.try_into().unwrap());
        dst
    };
    assert_eq!(rust(),k());
    println!("each_runtime flat scoped bytes={} output={} rust_capacity={} k_capacity={}",src.len(),k().len(),rust().capacity(),k().capacity());
    fn time(f: impl Fn()->Vec<u8>)->u128 {
        let start=Instant::now();
        for _ in 0..1000 { black_box(f()); }
        start.elapsed().as_nanos()
    }
    println!("1000 calls per pair, nanoseconds, Rust K");
    for i in 0..5 {
        let (r,l)=if i%2==0 { (time(rust),time(k)) } else { let k=time(k); (time(rust),k) };
        println!("{r} {l}");
    }
}
