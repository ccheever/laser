fn main() {
    let f = pc_bridge::ffi::pc_query_filter_all().unwrap();
    let except = if f.has_except {
        format!("Some(EntityKey {{ index: {}, generation: {} }})", f.except >> 32, f.except as u32)
    } else {
        "None".into()
    };
    println!("Self {{ layers: {}, include_sensors: {}, except: {} }}", f.layers, f.include_sensors, except);
    // Translate the constant type lists to Rust tokens. Only the
    // identifier dictionary and macro syntax belong to the bridge.
    let names=["MotionKind","CcdMode","EntityKey","RigidBody2D","RigidBody3D","Velocity2D","Velocity3D","Forces2D","Forces3D","MassProps2D","MassProps3D","Material","ShapeRef","KinematicTarget","Gravity2D","Gravity3D","PhysicsConfig","Limits","ManifoldKey","ManifoldMeta2D","ManifoldImpulse2D","ManifoldMeta3D","ManifoldImpulse3D","Joint2D","Joint3D","JointImpulse2D","JointImpulse3D","Pair","Impact","RebuildState","AcceptedSettings","SolverDiagnostics","RollingResistance","PublishedContacts","Impacts","TouchingSet","BaselineTouchingSet","ManifoldMetas2D","ManifoldImpulses2D","ManifoldMetas3D","ManifoldImpulses3D"];
    for (group,name) in ["shared","planar","spatial","rolling"].iter().enumerate(){
        let mut rows=[0;11];
        let count=pc_bridge::ffi::pc_physics_list(group as u32,&mut rows).unwrap();
        let rows=&rows[..count as usize];
        let class=if rows[0]&512==0{"saved"}else{"engine_saved"};
        let fields=|kind|rows.iter().filter(|&&r|r&256==kind).map(|&r|names[(r&255)as usize]).collect::<Vec<_>>().join(", ");
        if group==3{
            println!("exact_game_core::components! {{ {class}: [{}], }}",fields(0));
        }else{
            println!("$declare! {{ {name}, {class}, [{}], [{}] }}",fields(0),fields(256));
        }
    }
}
