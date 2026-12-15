fn scale(s:Vec3)->[u32;3]{[s.x,s.y,s.z].map(f32::to_bits)}
fn handed(sort:u64,pose:&Pose)->u64{k::g3_solids_handed(sort,&scale(pose.scale),true).unwrap()}
fn unhanded(sort:u64,_:&Pose)->u64{k::g3_solids_handed(sort,&[],false).unwrap()}
fn phase_pose(mut pose:Pose,before:Pose,now:Pose,flags:u64)->Pose{
    match k::g3_solids_cross(&scale(before.scale),&scale(now.scale),flags).unwrap(){
        0=>(),1=>pose.scale=now.scale,2=>pose=now,_=>unreachable!()
    }
    pose
}
pub(crate) fn drawn_pose(pose:Pose,before:Pose,now:Pose)->Pose{phase_pose(pose,before,now,0)}
fn class(m:&Material)->u64{k::g3_solids_class(&crate::bridge::material(*m)).unwrap() as u64}
