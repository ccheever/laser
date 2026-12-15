#![allow(dead_code,unused_imports)]
use std::{ffi::c_void,ptr};
include!("api.rs");
mod controller { include!("controller.rs"); }

#[derive(Default)]
struct Engine { calls: usize, observed: Vec<u32>, answer: i32 }
impl Engine {
    fn update_controller_regions(&mut self, owner: ContentOwnerId, sample: OwnerSample,
        keyboard: Option<f32>, sides: [f32;2], regions: LayoutRegions) -> i32 {
        self.calls += 1;
        let a = sample.safe_area;
        let mut values = vec![owner.node, owner.generation, sides[0].to_bits(), sides[1].to_bits(),
            keyboard.unwrap_or_default().to_bits(), sample.width.to_bits(), sample.height.to_bits(),
            a.top.to_bits(), a.right.to_bits(), a.bottom.to_bits(), a.left.to_bits(), sample.cover,
            regions.present as u32];
        values.extend(regions.edges.into_iter().flatten().map(f32::to_bits));
        values.push(keyboard.is_some() as u32);
        self.observed = values;
        self.answer
    }
}
#[derive(Default)]
struct Session { engine: Engine, booted: bool, lookups: usize, recorded: Vec<i32> }
impl Session {
    fn engine(&mut self) -> Result<&mut Self, String> {
        self.lookups += 1;
        if self.booted { Ok(self) } else { Err("not loaded".into()) }
    }
    fn record_resize_with_insets(&mut self, result: Result<i32,String>) -> i32 {
        let answer = result.unwrap_or(-11);
        self.recorded.push(answer);
        answer
    }
}
fn main() {
    for bits in 0u32..64 {
        let controller = bits&1!=0;
        let sample = bits&2!=0;
        let key = bits&4!=0;
        let regions = bits&8!=0;
        let mut s = Session::default();
        s.booted = bits&16!=0;
        s.engine.answer = if bits&32==0 { 17 } else { -7 };
        let raw = ptr::addr_of_mut!(s).cast();
        let owner = ContentOwnerId {node: u32::MAX-bits,generation: bits};
        let report = OwnerSample {width: -0., height: 823.25,
            safe_area: SafeAreaInsets {top: 1.,right: 2.,bottom: 3.,left: 4.},cover: bits&1};
        let r = LayoutRegions {present: bits&32!=0,edges: std::array::from_fn(|i|
            std::array::from_fn(|j| (4*i+j) as f32+0.25))};
        let k = if bits&32==0 { 0. } else { f32::from_bits(0x7fc01234) };
        let report_ptr = if sample { &report } else { ptr::null() };
        let k_ptr = if key { &k } else { ptr::null() };
        let r_ptr = if regions { &r } else { ptr::null() };
        let code = unsafe {
            if controller {
                controller::exact_session_update_controller_regions(raw,owner,report_ptr,
                    3.5,-4.5,k_ptr,r_ptr)
            } else {
                controller::exact_session_update_controller(raw,owner,report_ptr,3.5,-4.5,k_ptr)
            }
        };
        // Replay the same request with nonzero backing data even when absent.
        let mut input = vec![owner.node, owner.generation, 3.5f32.to_bits(), (-4.5f32).to_bits(),
            k.to_bits(), report.width.to_bits(), report.height.to_bits(), report.safe_area.top.to_bits(),
            report.safe_area.right.to_bits(), report.safe_area.bottom.to_bits(), report.safe_area.left.to_bits(),
            report.cover,r.present as u32];
        input.extend(r.edges.into_iter().flatten().map(f32::to_bits));
        println!("[{bits},{code},{},{},{:?},{:?},{:?}]",s.lookups,s.engine.calls,s.recorded,s.engine.observed,input);
    }
}
