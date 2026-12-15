use group_bridge as kb;
use body::{km,ks,kv,kp,rm,rs,rv,rp,status};
pub(super) fn validate_mass(mass:Mass,motion:Motion)->Result<(),StepError>{
    status(kb::p3_validate_mass(&km(mass),motion as u32).unwrap())
}
pub(super) fn automatic_mass(parts:&[(BodyShape,Geometry)],density:f32)->Result<Mass,StepError>{
    let mut rows=Vec::with_capacity(parts.len()*30);
    let mut stores=Vec::new();
    for (shape,g) in parts{
        let f=geometry::k_frame(g);
        let store=geometry::k_store(g);
        rows.extend([f.tag,f.radius.to_bits()]);
        for p in [f.half,f.centre,f.x,f.y,f.z,kv(shape.pose.translation)]{
            rows.extend([p.x,p.y,p.z].map(f32::to_bits));
        }
        let q=shape.pose.rotation;
        let v=shape.pose.scale;
        rows.extend([q.x,q.y,q.z,q.w,v.x,v.y,v.z].map(f32::to_bits));
        rows.extend([u32::from(shape.sensor),stores.len().try_into().unwrap(),store.len().try_into().unwrap()]);
        stores.extend_from_slice(store);
    }
    let r=kb::p3_automatic_mass(&rows,&stores,density,&mut vec![0;10*parts.len()]).unwrap();
    status(r.status)?;
    Ok(rm(r.value))
}
pub(super) fn invert(inertia:Mat3Sym)->Result<Mat3Sym,StepError>{
    let r=kb::p3_invert(&ks(inertia)).unwrap();
    status(r.status)?;
    Ok(rs(r.value))
}
pub(super) fn integrate_prescription(pose:Pose,linear:V,angular:Spin,dt:f32)->Result<Pose,StepError>{
    let r=kb::p3_prescribe(&kp(pose),kv(linear),kv(angular),dt).unwrap();
    status(r.status)?;
    Ok(rp(r.pose))
}
pub(super) fn local_centre(mass:Mass)->V{rv(km(mass).centre)}
pub(super) fn inertia(mass:Mass)->Result<Inertia,StepError>{
    let r=kb::p3_inertia(&ks(mass.inv_inertia)).unwrap();
    status(r.status)?;
    Ok(rs(r.value))
}
