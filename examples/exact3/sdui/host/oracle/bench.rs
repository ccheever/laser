use std::{hint::black_box, time::Instant};
use exact_sdui_wire::NodeKind;
mod k { include!(concat!(env!("SH_ABI"), "/host.rs")); }
#[link(name="host", kind="static")]
unsafe extern "C" {}

fn sample(kinds:&[NodeKind], role:impl Fn(NodeKind)->u32)->(u128,u64) {
    let start=Instant::now();
    let mut sum=0u64;
    for _ in 0..50000 {
        for &kind in kinds {
            sum+=black_box(role(black_box(kind))) as u64;
        }
    }
    (start.elapsed().as_nanos(),sum)
}
fn main() {
    let kinds:Vec<_>=(0..=255).filter_map(NodeKind::from_tag).collect();
    let r=|| sample(&kinds, |x|exact_sdui_host::role_for_kind(x).unwrap());
    let k=|| sample(&kinds, |x|k::sh_role(x as u32).unwrap());
    for i in 0..8 {
        let (a,b)=if i%2==0 {(r(),k())} else {let y=k(); (r(),y)};
        assert_eq!(a.1,b.1);
        if i>0 {println!("pair {} {} {} {}",kinds.len()*50000,a.0,b.0,a.1);}
    }
}
