fn initial_path() -> k::P2Path {
    k::P2Path{action:1,status:0,pose:k::pose(Pose::IDENTITY)}
}
fn unpack_path(value:k::P2Path) -> Result<Pose,StepError> {
    if value.status!=0 {
        return Err(StepError::Invalid(["nonfinite scalar","quaternion","rigid pose"][value.status as usize-1]));
    }
    let p=value.pose;
    Ok(Pose{translation:Vec3::new(p.t.x,p.t.y,p.t.z),rotation:k::quat(p.q),scale:Vec3::new(p.s.x,p.s.y,p.s.z)})
}
fn path_from(local: Result<Pose,StepError>) -> k::P2Path {
    let mut p=initial_path();
    match local {
        Ok(v)=>p.pose=k::pose(v),
        Err(StepError::Invalid("nonfinite scalar"))=>p.status=1,
        Err(StepError::Invalid("quaternion"))=>p.status=2,
        Err(StepError::Invalid("rigid pose"))=>p.status=3,
        _=>unreachable!()
    }
    p
}
