
fn read_pose(rows:&[port_ffi::StPoseRow],e:Entity)->Option<SchoolPose> {
    let r=port_ffi::st_lookup(rows,e.index,e.generation).unwrap();
    let v=|x,y,z|Vec3::new(f32::from_bits(x),f32::from_bits(y),f32::from_bits(z));
    let [x,y,z,w]=[r.qx,r.qy,r.qz,r.qw].map(f32::from_bits);
    (r.live!=0).then(||(r.generation,Pose{
        translation:v(r.tx,r.ty,r.tz),rotation:exact_game_math::Quat{x,y,z,w},scale:v(r.sx,r.sy,r.sz)
    },v(r.ax,r.ay,r.az)))
}
