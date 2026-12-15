pub(super) fn probe_lane(pack:&mut Pack,vels:&mut [BodyVel],c:&PhysicsConfig,h:f32,relax:bool,seed:bool)->[bool;2] {
    if seed {kernel::<true>(pack,vels,(c,h),relax);}else{solve(pack,vels,c,h,relax);}
    pack.responded.map(|m|m[0]!=0)
}
pub(super) fn probe_padding(pack:&mut Pack,vels:&mut [BodyVel],c:&PhysicsConfig,h:f32,relax:bool) {
    pack.len=0;
    pack.active=ALL_OFF;
    solve(pack,vels,c,h,relax);
}
