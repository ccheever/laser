use super::*;
pub use p2_bridge::*;
// The K row receives the target convention, never a host-computed minimum.
pub const IEEE_ZERO: bool=cfg!(target_arch="aarch64");
pub fn v(p: V) -> GMV2 { GMV2 { x:p.x, y:p.y } }
pub fn unpack(p: GMV2) -> V { V::new(p.x,p.y) }
pub fn vector(p: Vec3) -> GMV3 { GMV3 { x:p.x, y:p.y, z:p.z } }
pub fn q(r: exact_game_math::Quat) -> GMQuat { GMQuat { x:r.x,y:r.y,z:r.z,w:r.w } }
pub fn quat(r: GMQuat) -> exact_game_math::Quat {
    exact_game_math::Quat { x:r.x, y:r.y, z:r.z, w:r.w }
}
pub fn pose(p: Pose) -> GMPose { GMPose { t:vector(p.translation), q:q(p.rotation), s:vector(p.scale) } }
pub fn words(points:&[V]) -> Vec<u32> {
    points.iter().flat_map(|p| [p.x.to_bits(),p.y.to_bits()]).collect()
}
pub fn motion(b: &Body) -> P2Motion {
    P2Motion { origin:v(b.origin()),q:q(b.pose.rotation),p:v(b.p),rot:v(b.rot),v:v(b.v),spin:b.spin }
}
pub fn write(b:&mut Body,r:P2Motion) {
    b.pose.translation.x=r.origin.x;
    b.pose.translation.y=r.origin.y;
    b.pose.rotation=quat(r.q);
    b.p=unpack(r.p);
    b.rot=unpack(r.rot);
    b.v=unpack(r.v);
    b.spin=r.spin;
}
pub fn endpoint(b:&Body) -> P2BodyVel {
    P2BodyVel{v:v(b.v),spin:b.spin,mass:b.mass.inv_mass,inertia:b.mass.inv_inertia}
}
pub fn velocities(b:&mut [Body],ids:[usize;2],r:P2Pair) {
    for (id,x) in ids.into_iter().zip([r.a,r.b]) { b[id].v=unpack(x.v); b[id].spin=x.spin; }
}
pub fn settings(c:PhysicsConfig,h:f32,relax:bool)->P2Config{
    P2Config{cap:c.max_push_out_speed,threshold:c.restitution_threshold,slop:c.slop,h,relax}
}

pub fn mass<I:Iterator<Item=assembly::Moment>>(solids:I,density:f32,scale:f32,authored:bool)
    -> Result<MassProps2D,StepError> {
    let words:Vec<u32>=solids.flat_map(|s|[s.area,s.centre.x,s.centre.y,s.inertia].map(f32::to_bits)).collect();
    let r=p2_mass(&words,density,scale,authored).unwrap();
    match r.status {
        0=>Ok(MassProps2D{local_centre:[r.centre.x,r.centre.y],inv_mass:r.inverse,inv_inertia:r.angular}),
        1=>Err(StepError::Invalid("nonfinite scalar")),
        2=>Err(StepError::Invalid(if authored {"body mass properties"} else {"compound area and inertia"})),
        _=>unreachable!()
    }
}
pub fn charge(r:P2Charge,what:&'static str,field:&'static str,limit:u64)->Result<u64,StepError>{
    match r.status{
        0=>Ok(r.amount),
        1=>Err(StepError::Overflow(what)),
        2=>Err(StepError::Capacity{field,required:r.amount,limit}),
        _=>unreachable!()
    }
}
