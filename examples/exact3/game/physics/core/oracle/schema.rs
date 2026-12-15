use exact_game_physics_core::*;
use exact_game_data::{encode,decode};
pub fn schemas(){
    row(0,&MotionKind::default());
    varied::<MotionKind>(0);
    row(1,&CcdMode::default());
    varied::<CcdMode>(1);
    row(2,&EntityKey::default());
    varied::<EntityKey>(2);
    row(3,&RigidBody2D::default());
    varied::<RigidBody2D>(3);
    row(4,&RigidBody3D::default());
    varied::<RigidBody3D>(4);
    row(5,&Velocity2D::default());
    varied::<Velocity2D>(5);
    row(6,&Velocity3D::default());
    varied::<Velocity3D>(6);
    row(7,&Forces2D::default());
    varied::<Forces2D>(7);
    row(8,&Forces3D::default());
    varied::<Forces3D>(8);
    row(9,&MassProps2D::default());
    varied::<MassProps2D>(9);
    row(10,&MassProps3D::default());
    varied::<MassProps3D>(10);
    row(11,&Material::default());
    varied::<Material>(11);
    row(12,&ShapeRef::default());
    varied::<ShapeRef>(12);
    row(13,&KinematicTarget::default());
    varied::<KinematicTarget>(13);
    row(14,&Gravity2D::default());
    varied::<Gravity2D>(14);
    row(15,&Gravity3D::default());
    varied::<Gravity3D>(15);
    row(16,&PhysicsConfig::default());
    varied::<PhysicsConfig>(16);
    row(17,&Limits::default());
    varied::<Limits>(17);
    row(18,&ManifoldKey::default());
    varied::<ManifoldKey>(18);
    row(19,&ManifoldMeta2D::default());
    varied::<ManifoldMeta2D>(19);
    row(20,&ManifoldImpulse2D::default());
    varied::<ManifoldImpulse2D>(20);
    row(21,&ManifoldMeta3D::default());
    varied::<ManifoldMeta3D>(21);
    row(22,&ManifoldImpulse3D::default());
    varied::<ManifoldImpulse3D>(22);
    row(23,&Joint2D::default());
    varied::<Joint2D>(23);
    row(24,&Joint3D::default());
    varied::<Joint3D>(24);
    row(25,&JointImpulse2D::default());
    varied::<JointImpulse2D>(25);
    row(26,&JointImpulse3D::default());
    varied::<JointImpulse3D>(26);
    row(27,&Pair::default());
    varied::<Pair>(27);
    row(28,&Impact::default());
    varied::<Impact>(28);
    row(29,&RebuildState::default());
    varied::<RebuildState>(29);
    row(30,&AcceptedSettings::default());
    varied::<AcceptedSettings>(30);
    row(31,&SolverDiagnostics::default());
    row(32,&RollingResistance::default());
    varied::<RollingResistance>(32);
    row(31,&SolverDiagnostics{accepted_settings:Some(AcceptedSettings::default()),accepted_shape_table:Some(43),..Default::default()});
    row(31,&SolverDiagnostics{accepted_settings:None,accepted_shape_table:Some(43),..Default::default()});
    let mut b=encode(&Impact::default());
    b[47]=128;
    assert!(decode::<Impact>(&b).is_err());
    emit(28,&b,&[],3);
}
fn varied<T:exact_game_data::Data+Default>(i:u32){
    let mut b=encode(&T::default());
    for (j,v) in b.iter_mut().enumerate(){*v=(j as u8).wrapping_mul(131).wrapping_add(5);}
    let x=decode::<T>(&b).unwrap();
    emit(i,&b,&encode(&x),0);
}
fn raw(x:&[u8])->String{x.iter().map(|b|format!("\\x{b:02x}")).collect()}
fn emit(i:u32,src:&[u8],dst:&[u8],code:u32){
    println!("pc_schema_test(row: {i}, src: b\"{}\", expected: b\"{}\", code: {code})",raw(src),raw(dst));
}
fn row<T:exact_game_data::Data>(i:u32,value:&T){
    let b=encode(value);
    emit(i,&b,&b,0);
    let short=&b[..b.len()-1];
    assert!(decode::<T>(short).is_err());
    emit(i,short,&[],1);
}
