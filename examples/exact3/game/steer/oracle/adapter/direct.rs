pub(crate) fn direct(op:u32,from:Pose,to:Vec3,vel:Vec3,stop:f32,slow:f32,ticks:u32,lim:Limits,r0:u64,r1:u64)->Steer{
    let (v,q)=(from.translation,from.rotation);
    let plane=match lim.plane(){None=>0,Some(crate::Plane::Xy)=>1,Some(crate::Plane::Xz)=>2};
    #[cfg(debug_assertions)]
    let fault=lim.fault as u32;
    #[cfg(not(debug_assertions))]
    let fault=0;
    let mut a=[0u32;22];
    a[..15].copy_from_slice(&[v.x,v.y,v.z,q.x,q.y,q.z,q.w,to.x,to.y,to.z,vel.x,vel.y,vel.z,stop,slow].map(f32::to_bits));
    a[15..].copy_from_slice(&[ticks,lim.max_speed().to_bits(),lim.turn_rate().to_bits(),lim.hz(),plane,fault,op]);
    let mut dst=[0;7];
    assert_eq!(port_ffi::st_direct(&a,r0,r1,&mut dst).unwrap(),0);
    let [vx,vy,vz,x,y,z,w]=dst.map(f32::from_bits);
    Steer::new(Vec3::new(vx,vy,vz),exact_game_math::Quat{x,y,z,w})
}
