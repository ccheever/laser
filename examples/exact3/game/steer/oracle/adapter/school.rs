let key=|e:Entity|((e.index as u64)<<32)|e.generation as u64;
let p=match rule.limits.effective_plane(){None=>0,Some(Plane::Xy)=>1,Some(Plane::Xz)=>2};
let t=from.translation;
let mut buf=[0;10];
for (e,pose,v) in nb {
    let u=pose.translation;
    let points=[t.x,t.y,t.z,u.x,u.y,u.z,v.x,v.y,v.z].map(f32::to_bits);
    assert!(port_ffi::st_neighbour(&mut buf,key(entity),key(e),&points,rule.separation_radius.to_bits(),p).unwrap());
}
let args=[ahead.x,ahead.y,ahead.z,rule.separation,rule.alignment,rule.cohesion].map(f32::to_bits);
let mut words=[0;3];
assert!(port_ffi::st_school_direction(&buf,&args,p,is_fault!(rule.limits,NarrowSchoolWeights),&mut words).unwrap());
let [x,y,z]=words.map(f32::from_bits);
motion(from,Vec3::new(x,y,z),rule.limits.max_speed(),rule.limits)
