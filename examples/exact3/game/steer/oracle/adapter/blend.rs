fn plane_id(lim:Limits)->u32 {
    match lim.effective_plane(){None=>0,Some(Plane::Xy)=>1,Some(Plane::Xz)=>2}
}
fn combine(from:Pose,rows:impl Iterator<Item=(Steer,f32)>,lim:Limits,priority:bool)->Steer {
    let q=from.rotation;
    #[cfg(debug_assertions)]
    let fault=lim.fault as u32;
    #[cfg(not(debug_assertions))]
    let fault=0;
    let ctx=[q.x.to_bits(),q.y.to_bits(),q.z.to_bits(),q.w.to_bits(),lim.max_speed().to_bits(),lim.turn_rate().to_bits(),lim.hz(),plane_id(lim),fault];
    let mut buf=[0;16];
    let mut dst=[0;7];
    for (i,(s,w)) in rows.enumerate(){
        let v=s.velocity;
        let q=s.facing;
        let a=[v.x,v.y,v.z,q.x,q.y,q.z,q.w].map(f32::to_bits);
        let plain=priority && is_fault!(lim,BareRefusal);
        let op=if priority{"blend_priority"}else{"blend_weighted"};
        let plane=if ctx[7]==1 {"Xy"}else{"Xz"};
        match port_ffi::st_candidate(&ctx,&a,w.to_bits(),priority,&mut buf).unwrap(){
            0=>{},
            349=>{bare(plain,"blend_priority: vel not finite");refusal::cand_vel(op,i,v.x,v.y,v.z)},
            350=>{bare(plain,"blend_priority: not unit");refusal::bad_cand_facing(op,i,q)},
            351=>refusal::blend_weight(i,w),
            353=>{bare(plain,"blend_priority: > max_speed");refusal::priority_speed(i,f64::from_bits(buf[0]),lim.max_speed() as f64)},
            354=>{bare(plain,"blend_priority: off plane");refusal::priority_plane(i,if ctx[7]==1{v.z}else{v.y},plane)},
            355=>{bare(plain,"blend_priority: tilts plane");refusal::bad_priority_tilt(i,q,plane)},
            _=>unreachable!()
        }
    }
    assert_eq!(port_ffi::st_blend(&ctx,&buf,priority,&mut dst).unwrap(),0);
    let [vx,vy,vz,x,y,z,w]=dst.map(f32::from_bits);
    Steer::new(Vec3::new(vx,vy,vz),exact_game_math::Quat{x,y,z,w})
}
