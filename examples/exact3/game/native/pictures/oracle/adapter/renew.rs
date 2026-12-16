include!(env!("TINY_ABI"));
use std::time::{Duration,Instant};

type Layer=Instant;
fn window_time(layer:&Layer)->Instant{*layer}
struct Screen{window:Option<Layer>,loss:Option<SurfaceLoss>}
include!(env!("TINY_RENEW"));

fn main(){
    let now=Instant::now();
    let mut count=0;
    for n in [0u8,1,2,3,4,255] {
        for since in [0,1000000000,1999999999,2000000000,3000000000] {
            for gap in [0,249999999,250000000,1000000000] {
                let mut s=Screen{window:Some(now),loss:Some(SurfaceLoss{
                    since:now-Duration::from_nanos(since),last_try:now-Duration::from_nanos(gap),replacements:n
                })};
                let result=match s.renewal_due(){
                    Ok(b)=>u32::from(b),
                    Err(e)=>{assert_eq!(e,SURFACE_LOSS);2}
                };
                assert_eq!(ffi::gn_vulkan_due(n.into(),since,gap).unwrap(),result);
                count+=1;
            }
        }
    }
    println!("{count}");
}
