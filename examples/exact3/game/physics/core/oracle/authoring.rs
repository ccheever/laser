use super::wide::{v,f};
use exact_game_math::{Pose,Vec3};
use exact_game_physics_core::*;
pub fn cases(){
    for motion in [Motion::Static,Motion::Kinematic,Motion::Dynamic]{
        let mut body=BodyDefinition::<Vec3,Vec3,MassProps3D>::new(motion,Pose::IDENTITY);
        let BodyMass::Density(density)=body.mass else{panic!()};
        for swept in [false,true]{
            body.swept=swept;
            println!("pc_definition_test(motion: {}, sleep: {}, gravity: {}, damping: {}, friction: {}, restitution: {}, density: {}, swept: {swept}, mode: {})",
                motion as u8,body.sleep_allowed,f(body.gravity_scale),f(body.linear_damping),f(body.material.friction),f(body.material.restitution),f(density),body.ccd_mode());
        }
    }
    let a=EntityKey{index:1,generation:4}.to_entity();
    let b=EntityKey{index:2,generation:3}.to_entity();
    for joint in [JointDefinition::<Vec3>::pin(a,b),JointDefinition::distance(a,b,7.5)]{
        println!("pc_joint_test(rest: {}, hertz: {}, ratio: {})",f(joint.rest_length),f(joint.hertz),f(joint.damping_ratio));
    }
    for (i,src) in [ShapeSource::convex(4),ShapeSource::terrain(4),Shape::Sphere{radius:2.}.into(),Shape::Capsule{radius:2.,half_height:1.}.into(),Shape::Box{half:Vec3::Y}.into()].into_iter().enumerate(){
        let mut s=BodyShape::new(src);
        for custom in [false,true]{
            if custom{s.layers=7;s.touches=9;s.sensor=true;}
            let (c,r)=s.rows();
            let (kind,extent)=match c.shape{
                Shape::Sphere{radius}=>(0,Vec3::new(radius,0.,0.)),
                Shape::Capsule{radius,half_height}=>(1,Vec3::new(radius,half_height,0.)),
                Shape::Box{half}=>(2,half),
                _=>unreachable!(),
            };
            println!("pc_shape_test(i: {i}, custom: {custom}, kind: {kind}, extent: {}, layers: {}, touches: {}, sensor: {}, table: {}, ordinal: {})",v(extent),c.on,c.touches,c.sensor,r.unwrap_or_default().table_kind,r.unwrap_or_default().ordinal);
        }
    }
}
