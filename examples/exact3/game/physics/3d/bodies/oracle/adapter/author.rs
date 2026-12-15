fn raw(v:kb::GMV3)->[f32;3]{[v.x,v.y,v.z]}
pub(super) fn finite_spin(spin:Spin)->Result<Spin,StepError>{
    let p=kb::p3_author_pair(kv(spin),kv(V::ZERO)).unwrap();
    status(p.status)?;
    Ok(rv(p.first))
}
pub(super) fn position(pose:Pose)->V{rv(kp(pose).t)}
pub(super) fn read_body(w:&World,root:Entity)->Result<Body,StepError>{
    let dt=w.try_resource::<PhysicsConfig>().map(|r|r.dt);
    status(kb::p3_author_resource(dt.is_some()).unwrap())?;
    Body::read(w,root,dt.unwrap())
}
pub(super) fn effective_mass(_: &World,_:Entity,_:Motion)->Result<Option<Mass>,StepError>{
    Ok(kb::p3_effective_mass().unwrap().then(Mass::default))
}
pub(super) fn velocity(linear:V,angular:Spin)->Result<Velocity,StepError>{
    let r=kb::p3_author_pair(kv(linear),kv(angular)).unwrap();
    status(r.status)?;
    Ok(Velocity{linear:raw(r.first),angular:raw(r.second),..Velocity::default()})
}
pub(super) fn forces(force:V,torque:Spin)->Result<Forces,StepError>{
    let r=kb::p3_author_pair(kv(force),kv(torque)).unwrap();
    status(r.status)?;
    Ok(Forces{force:raw(r.first),torque:raw(r.second)})
}
pub(super) fn force_vector(force:Forces)->V{vec3(force.force)}
pub(super) fn force_spin(force:Forces)->Spin{vec3(force.torque)}
pub(super) fn moment(arm:V,force:V)->Spin{rv(kb::p3_moment(kv(arm),kv(force)).unwrap())}
pub(super) fn angular_response(body:&Body,torque:Spin)->Spin{
    rv(kb::p3_angular_response(&ks(body.inertia),kv(torque)).unwrap())
}
pub(super) fn shape_geometry(w:&World,shape:BodyShape,motion:Motion)->Result<Geometry,StepError>{
    let (collider,reference)=shape.rows();
    let table=reference.and_then(|_|w.try_resource::<Shapes3D>());
    Geometry::authored_shape(collider,reference,table.as_deref(),motion as u8)
}
pub(super) fn joint_row(endpoints:[EntityKey;2],anchors:[V;2],rest_length:f32,hertz:f32,damping_ratio:f32)->Result<Joint,StepError>{
    let key=|e:EntityKey|u64::from(e.index)|(u64::from(e.generation)<<32);
    let entity=|id:u64|EntityKey{index:id as u32,generation:(id>>32) as u32};
    let r=kb::p3_joint_row(key(endpoints[0]),key(endpoints[1]),kv(anchors[0]),kv(anchors[1]),
        rest_length,hertz,damping_ratio).unwrap();
    status(r.status)?;
    Ok(Joint{endpoints:[entity(r.left),entity(r.right)],anchors:[raw(r.a),raw(r.b)],
        rest_length:r.length,hertz:r.hertz,damping_ratio:r.damping})
}
