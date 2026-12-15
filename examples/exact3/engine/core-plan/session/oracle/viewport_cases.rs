use exact_core::layout_seam::{Constraints, SessionInputs, LayoutEnv, SegmentRect};
use exact_core_data::viewport::Sample;

include!("viewport_reference.rs");

pub fn sample(seed:u32, width:i32, height:i32, ios:bool, body:f32) ->
    (SessionInputs, Constraints, Sample, [f32;2], u32) {
    let space = Constraints::new(width,height);
    let mut inputs = SessionInputs::from(1u64);
    inputs.insets = [height, 63, width, -1];
    inputs.viewport_preferences = seed;
    if seed&1 != 0 { inputs.viewport_points = Some([455.5, -0.]); }
    if seed&2 != 0 {
        let mut env = LayoutEnv {
            safe_area:[1.5,2.,3.,4.], viewport:[926.,712.], keyboard_height:58.25, ..Default::default()
        };
        env.fold.cols=2;
        env.fold.posture=1;
        env.fold.separating=true;
        env.fold.hinge_x=455.5;
        env.fold.hinge_w=15.;
        env.fold.segment_count=2;
        env.fold.segments[0] = SegmentRect::new(0.,0.,455.5,712.);
        env.fold.segments[1] = SegmentRect::new(470.5,0.,455.5,712.);
        inputs.layout_env=Some(env);
    }
    let (points, viewport, width_px) = original(&inputs, space, ios, body);
    (inputs,space,viewport,points,width_px)
}
