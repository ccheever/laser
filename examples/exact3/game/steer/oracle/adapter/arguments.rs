fn validate(op:u32,from:Pose,to:Vec3,vel:Vec3,stop:f32,slow:f32,n:usize,idx:usize) {
    let (t,q)=(from.translation,from.rotation);
    let a=[t.x,t.y,t.z,q.x,q.y,q.z,q.w,to.x,to.y,to.z,vel.x,vel.y,vel.z,stop,slow].map(f32::to_bits);
    match port_ffi::st_arguments(op,&a,n as u64,idx as u64).unwrap() {
        0=>{},
        343=>refusal::non_finite_translation("from",t.x,t.y,t.z),
        344=>refusal::bad_rot("from",q),
        345=>refusal::arrive_slow_radius(slow,stop),
        346=>refusal::follow_empty(),
        347=>refusal::follow_idx(idx,n),
        352=>refusal::priority_empty(),
        10=>refusal::negative_scalar("reached",stop),
        11=>refusal::negative_scalar("slow_radius",slow),
        12=>refusal::negative_scalar("radius",stop),
        13=>refusal::negative_scalar("wp_r",slow),
        14=>refusal::negative_scalar("stop",stop),
        15=>refusal::negative_scalar("thresh",stop),
        16=>refusal::negative_scalar("r",stop),
        20=>refusal::non_finite_vec("target",to.x,to.y,to.z),
        21=>refusal::non_finite_vec("to",to.x,to.y,to.z),
        22=>refusal::non_finite_vec("threat",to.x,to.y,to.z),
        23=>refusal::non_finite_vec("obs",to.x,to.y,to.z),
        24=>refusal::non_finite_vec("vel",vel.x,vel.y,vel.z),
        _=>unreachable!()
    }
}
