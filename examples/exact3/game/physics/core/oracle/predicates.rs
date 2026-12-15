use exact_game_physics_core::*;
use exact_game_math::{Vec3,Pose,Quat};
use super::wide::{pose,f};
struct Proxy{id:EntityKey,body:Body,inputs:Inputs}
struct Inputs{pose:Option<Pose>}
struct Body{id:EntityKey,pose:Pose}
struct Transform(Pose);
fn root(p:&Proxy)->bool{p.id==p.body.id}
fn position(p:Pose)->Vec3{p.translation}
include!(concat!(env!("S"),"/predicates.rs"));
fn key(index:u32)->EntityKey{EntityKey{index,generation:1}}
pub fn cases(){
    for (kind,shape) in [Shape::Sphere{radius:1.},Shape::Capsule{radius:1.,half_height:2.},Shape::Box{half:Vec3::X}].into_iter().enumerate(){
        for change in 0..9{
            let old=Collider::new(shape);
            let mut now=old;
            match change{
                1=>now.sensor=true, 2=>now.on=2, 3=>now.touches=2,
                4=>now.offset=Vec3::Y, 5=>now.shape=Shape::Sphere{radius:2.},
                6=>now.offset.x=-0., 7=>now.offset.x=f32::NAN,_=>()
            }
            let same=Some(old)==(change!=8).then_some(now);
            println!("pc_input_collider(kind: {kind}, change: {change}, same: {same})");
        }
    }
    let base=Pose::IDENTITY;
    let raw=Pose{rotation:Quat{x:0.,y:-0.,z:0.,w:-1.},..base};
    let mut p=Proxy{id:key(1),body:Body{id:key(2),pose:base},inputs:Inputs{pose:Some(raw)}};
    for ex in [None,Some(key(1)),Some(key(2)),Some(key(3))]{
        for layers in [0,1,2]{
            for sensors in [false,true]{
                let mut c=Collider::new(Shape::Sphere{radius:1.});
                c.sensor=true;
                let filter=QueryFilter{layers,include_sensors:sensors,except:ex};
                println!("pc_filter_test(ex: {}, layers: {layers}, sensors: {sensors}, expected: {})",ex.unwrap_or_default().index,visit(&p,filter,c));
            }
        }
    }
    for id in [1,2]{
        p.id=key(id);
        for now in [Some(raw),Some(base),None,Some(Pose{translation:Vec3::X,..base}),Some(Pose{translation:Vec3::Z,..base})]{
            let same=pose_same(&p,now.map(Transform));
            let next=now.unwrap_or_default();
            let mover=moving(Transform(base),KinematicTarget{pose:next,active:1});
            println!("pc_input_test(root: {}, present: {}, now: {}, raw: {}, same: {same}, mover: {mover})",root(&p),now.is_some(),pose(next),pose(raw));
        }
    }
    for x in [0.,1.,2.,-1.,f32::INFINITY,f32::NAN]{
        let mut d=BodyDefinition::new(Motion::Dynamic,base);
        d.linear_damping=x;d.material.restitution=x;
        println!("pc_coeff_test(x: {}, valid: {}, material: {})",f(x),coefficients(d),material(d));
    }
}
