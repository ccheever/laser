use exact_game_physics_core::physics_lists;
fn row(name:&str)->u32{
    let names=["MotionKind","CcdMode","EntityKey","RigidBody2D","RigidBody3D","Velocity2D","Velocity3D","Forces2D","Forces3D","MassProps2D","MassProps3D","Material","ShapeRef","KinematicTarget","Gravity2D","Gravity3D","PhysicsConfig","Limits","ManifoldKey","ManifoldMeta2D","ManifoldImpulse2D","ManifoldMeta3D","ManifoldImpulse3D","Joint2D","Joint3D","JointImpulse2D","JointImpulse3D","Pair","Impact","RebuildState","AcceptedSettings","SolverDiagnostics","RollingResistance","PublishedContacts","Impacts","TouchingSet","BaselineTouchingSet","ManifoldMetas2D","ManifoldImpulses2D","ManifoldMetas3D","ManifoldImpulses3D"];
    names.iter().position(|&n|n==name).unwrap() as u32
}
macro_rules! emit{
    ($list:ident,$class:ident,[$($col:ident),*],[$($res:ident),*])=>{
        fn $list(){
            let i=match stringify!($list){"shared"=>0,"planar"=>1,_=>2};
            let class=if stringify!($class)=="engine_saved"{512}else{0};
            let values=vec![$(row(stringify!($col))+class,)*$({
                let n=row(stringify!($res));
                let paged=include_str!(concat!(env!("LANE_ROOT"),"/rust/game/physics/core/src/registration.rs")).contains(&format!(".paged::<{}>()",stringify!($res)));
                n+class+256+1024*u32::from(paged)
            },)*];
            println!("pc_list_test(group: {i}, expected: b\"{}\")",super::bytes(&values));
        }
    }
}
physics_lists!(emit);
pub fn cases(){
    shared();planar();spatial();
    println!("pc_list_test(group: 3, expected: b\"{}\")",super::bytes(&[row("RollingResistance")]));
}
