// Included as a test module in a scratch copy for access to private decisions.
use super::*;
use std::cell::Cell;

#[test]
fn vectors() {
    crate::conversions::collect(); crate::conversions::descriptors(); masks();
    use surfaces::{CanvasGot, CanvasStep, canvas_step};
    use wgpu::CurrentSurfaceTexture as Got;
    let configured = Cell::new(false);
    for (tag, answer) in [
        (0, CanvasGot::Success(7)), (1, CanvasGot::Suboptimal(7)),
        (2, CanvasGot::Outdated), (3, CanvasGot::Other("Timeout".to_string())),
        (4, CanvasGot::Other("Occluded".to_string())), (5, CanvasGot::Other("Lost".to_string())),
        (6, CanvasGot::Other("Validation".to_string())), (7, CanvasGot::Other("Outdated".to_string())),
    ] {
        configured.set(false);
        let action = match (canvas_step(answer, || configured.set(true)), configured.get()) {
            (CanvasStep::Draw(7), false) => 0,
            (CanvasStep::Skip(Presentation::PresentSkipped, None), true) => 1,
            (CanvasStep::Skip(Presentation::PresentSkipped, Some(_)), false) => 2,
            _ => unreachable!(),
        };
        println!("VECTOR wg_canvas(got: {tag})=={action}");
    }
    for got in [Got::Timeout, Got::Occluded, Got::Lost, Got::Validation] {
        assert!(matches!(CanvasGot::of(got), CanvasGot::Other(_)));
    }
}

include!("dictionary.rs");
fn masks() {
    let mut random = 48763u32;
    for bits in (0..128).chain([u32::MAX,128,256]).chain((0..25).map(|_|{
        random=random.wrapping_mul(1664525).wrapping_add(1013904223);
        random
    })){
        println!("VECTOR wg_buffer_usage(bits: {bits})=={}",convert::buffer_usage(BufferUsage(bits)).bits().0[0]);
        println!("VECTOR wg_texture_usage(bits: {bits})=={}",convert::texture_usage(TextureUsage(bits)).bits());
    }
    for (i,s) in [SampleCount::One,SampleCount::Two,SampleCount::Four].into_iter().enumerate(){
        println!("VECTOR wg_samples(ordinal: {i})=={}",convert::samples(s));
    }
    for r in (0..12).map(|i|1<<i).chain([0,501,1024|8,65536,514,2560,u32::MAX]){
        for a in [0,1,5,21,53,117,245,501]{
            for seed in [false,true] {
                let got=match convert::features_inner(Capabilities(r),unpack(a),seed){
                    Ok(x)=>u64::from(pack(x)),
                    Err(e)=>((ERRORS.iter().position(|&s| s==e).unwrap()+1) as u64)<<32
                };
                println!("VECTOR wg_features(requested: {r}, available: {a}, seed: {seed})=={got}");
            }
        }
    }
}
