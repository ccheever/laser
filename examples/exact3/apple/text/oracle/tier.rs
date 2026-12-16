use exact_apple_session::{Session,tier2_text::*};
use exact_engine_api::{Viewport,Metrics,StyledPlatform,Measurement};
use std::ptr;
struct Platform;
impl StyledPlatform for Platform {
    fn measure(&self,_:&Measurement<'_>)->Metrics {Metrics{width:5.,height:10.,baseline:8.}}
}

fn main() {
    let bytes=contract::compile("component Hello\n  view\n    text \"Hello\"\n").unwrap().encode();
    let mut session=Session::boot_core_styled(&bytes, 1, Viewport{width:300.,height:600.,font:17.}, Box::new(Platform), false).unwrap();
    let raw=ptr::from_mut(&mut session).cast();
    let mut n=3;
    unsafe {
        assert_eq!(exact_session_tier2_invalidate_env(ptr::null_mut()),0);
        assert!(exact_session_font_ref(ptr::null_mut(),0,0).is_null());
        assert!(exact_session_stress_reflow(raw,100.,0.,200.,0,&mut n).is_null());
        assert_eq!(n,0);
        for expected in 1..=3 {
            let revision=exact_session_tier2_invalidate_env(raw);
            assert_eq!(revision,expected);
            println!("revision {revision}");
        }
        for count in [0,12] {
            let p=exact_session_stress_prepare(raw,count,&mut n);
            assert!(!p.is_null());
            let summary:serde_json::Value=serde_json::from_slice(std::slice::from_raw_parts(p,n)).unwrap();
            println!("count {}",summary["count"]);
            for (w,scroll,v) in [(70.,0.,100.), (200.,380.,240.), (2200.,0.,900.), (400.,1e6,200.)] {
                for mode in [0,1] {
                    let p=exact_session_stress_reflow(raw,w,scroll,v,mode,&mut n);
                    assert!(!p.is_null());
                    let mut wire=std::slice::from_raw_parts(p,n).to_vec();
                    assert_eq!(&wire[0..4],b"EXST");
                    wire[4..12].fill(0);
                    println!("wire {count} {mode} {w} {scroll} {v} {wire:?}");
                }
            }
        }
    }
}
