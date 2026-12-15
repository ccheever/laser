use exact_game_foresight::*;
use exact_game_math::{Pose,Vec3};
fn main(){
    let mut seed=91u32;
    for (frames,shake,gain) in [(5,0.05,0.35),(4,0.02,0.4),(0,2.,0.),(3,-1.,-1.),(2,1.,2.),(7,0.1,0.7)] {
        let mut t=HitstopPoseTracker::new();
        let impact=Pose{translation:Vec3::new(2.,3.,4.),..Pose::IDENTITY};
        t.trigger(impact,frames,shake,gain);
        for step in 0..=frames {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let x=if frames==5 {if step==5 {40.} else {2.+(step+1) as f32*5.}} else {seed as f32};
            let live=Pose{translation:Vec3::new(x,3.,4.),..Pose::IDENTITY};
            let (p,g)=t.sample_frame(live);
            println!("fs_frame(n: {frames}, shake: {}, gain: {}, step: {step}, x: {}, a: {}, b: {}, duck: {}, active: {})",
            shake.to_bits(),gain.to_bits(),x.to_bits(),p.translation.x.to_bits(),p.translation.y.to_bits(),g.to_bits(),t.is_active());
        }
    }
}
