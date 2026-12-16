use exact_game_core::{math::{Lerp,Pose,Quat,Vec3},Tick};
use exact_game_asset::skeleton::Matrix;
use std::fs::write;
type Key=u32;
struct Host { key:Key, before:Pose, now:Pose, tick:Tick, revision:u64, children:Vec<Key> }
struct Owner { hosts:Vec<Host>, pending: Vec<Key>, moving: Vec<Key> }
include!("motion_body.rs");
fn pose(row:Pose,out:&mut Vec<u8>){
    let (t,q,s)=(row.translation,row.rotation,row.scale);
    for v in [t.x,t.y,t.z,q.x,q.y,q.z,q.w,s.x,s.y,s.z]{out.extend(v.to_le_bytes());}
}
fn matrix(row:Matrix,out:&mut Vec<u8>){
    for v in row.0.as_flattened(){out.extend(v.to_le_bytes());}
}
pub fn harvest(){
    let mut bytes=Vec::new();
    for i in 0..128u32 {
        let initial=Pose{rotation:Quat{w:1.000004,..Quat::IDENTITY},..Pose::IDENTITY};
        let before=Pose{translation:Vec3::new(-0.,2.,0.5),..initial};
        let now=Pose{translation:Vec3::new(2.,3.,1.),..Pose::IDENTITY};
        let axis=match i%3 {0=>Vec3::X,1=>Vec3::Y,_=>Vec3::Z};
        let mut step=Pose{rotation:Quat::from_axis_angle(axis,1.8),translation:axis,scale:Vec3::new(2.,3.,1.)};
        if i&4!=0{step.scale.x= -step.scale.x;}
        if i&8!=0{step.scale.y= -step.scale.y;}
        if i&16!=0{step.scale.z= -step.scale.z;}
        if i==5||i==19 {step=now;}
        if i==10{step=before;}
        let revision=match i%7 {0=>0,1=>u64::MAX,_=>77};
        let mut table=Owner{hosts:vec![Host{key:19,before,now,tick:Tick(7),revision,children:vec![11]}],pending:vec![],moving:vec![]};
        let tick=Tick(6+u64::from(i%3));
        let reset=i&32!=0;
        let pair=i&64!=0;
        if pair{table.pose_pair(&19,step,initial,tick);}else{table.pose(19,step,tick,reset);}
        let h=&table.hosts[0];
        let flags=u32::from(!table.pending.is_empty())+2*u32::from(!table.moving.is_empty());
        let phase=(i%5) as f32*0.25;
        let offset=Pose{translation:Vec3::new(0.,0.,phase),..initial};
        let node=Matrix::of(Pose{translation:Vec3::new(1.,-2.,-3.),rotation:Quat::from_axis_angle(axis,0.3),..Pose::IDENTITY});
        let world=Matrix::of(drawn_pose(h.before.lerp(h.now,phase),h.before,h.now));
        for n in [revision,tick.0,h.revision]{bytes.extend(n.to_le_bytes());}
        bytes.extend(flags.to_le_bytes());
        bytes.extend(phase.to_le_bytes());
        for p in [before,now,step,initial,h.before,h.now,offset]{pose(p,&mut bytes);}
        matrix(node,&mut bytes);
        matrix(world.times(node).times(Matrix::of(offset)),&mut bytes);
    }
    write("moves.bin",bytes).unwrap();
}
