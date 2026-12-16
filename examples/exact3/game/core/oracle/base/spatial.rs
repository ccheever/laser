use exact_game_core::*;
use math::{Pose, Vec3, Quat};
include!("spatial_door.rs");

#[derive(Clone,Copy,Debug,Data)]
pub struct Weight(u32);
#[derive(Clone,Copy,Debug,Data)]
pub struct Limit(u32);
components! {saved: [Weight], resources: [Limit]}

struct Scene;
impl Game for Scene {
    type Args=();
    fn registration()->Registration { Registration::new().list(list()).capability(None,Door::made) }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}

fn transform(x:f32, scale:f32, turn:bool)->Transform {
    let mut p=Pose::IDENTITY;
    p.translation=Vec3::new(x,-x,1.);
    p.scale=Vec3::new(scale,1.,1.);
    if turn { p.rotation=Quat{x:0.,y:0.,z:0.6,w:0.8}; }
    Transform(p)
}
fn words(p:Pose)->[f32;10] {
    let (a,b,c)=(p.translation,p.rotation,p.scale);
    [a.x,a.y,a.z,b.x,b.y,b.z,b.w,c.x,c.y,c.z]
}
fn key(e:Entity)->u64 { ((e.index as u64)<<32)|u64::from(e.generation) }
fn main(){
    let mut sim=Sim::new::<Scene>((),1,Identity::default()).unwrap();
    sim.edit(|w|{
        let root=w.spawn((transform(1.,1.,false),Weight(2)));
        let child=w.spawn((transform(2.,1.,true),Weight(3)));
        let leaf=w.spawn((transform(3.,1.,false),Weight(4)));
        w.set_parent(child,Some(root)).unwrap();
        w.set_parent(leaf,Some(child)).unwrap();
        for (frame,x) in [1.,2.,-3.,5.,8.].into_iter().enumerate(){
            let limit=700+frame as u32;
            let weight=41+frame as u32;
            let local=transform(x,if frame==1 {3.} else {1.},false);
            if frame==3 { w.set_parent(leaf,Some(root)).unwrap(); }
            let accepted=frame!=2;
            if accepted {
                w.insert(root,local);
                w.insert(child,Weight(weight));
                w.insert_resource(Limit(limit));
            }
            w.propagate();
            for value in [key(root),key(child),key(leaf),weight.into(),limit.into(),accepted as u64,(frame>=3) as u64] {eprintln!("{value}");}
            for p in [local.0,transform(2.,1.,true).0,transform(3.,1.,false).0] {
                for v in words(p){eprintln!("{}",v.to_bits());}
            }
            for e in [root,child,leaf]{
                println!("{}",key(e));
                println!("{}",w.parent(e).map_or(u64::MAX,key));
                println!("{}",w.get::<Weight>(e).unwrap().0);
                let world=w.get::<WorldPose>(e).unwrap();
                for v in words(w.admit_world_pose(e.index,&world)){println!("{}",v.to_bits());}
            }
            println!("{}",w.resource::<Limit>().0);
            println!("{}",engine::resource_digest::<Limit>(w,&w.capability::<Door>().0));
        }
    });
}
