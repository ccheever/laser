fn solver_loan(b:&Body)->kg::P3BodyRow {
    let p=b.pose;
    let t=b.target.unwrap_or_default();
    let r=b.rigid;
    let [xx,yy,zz,xy,xz,yz]=b.mass.inv_inertia;
    let [ax,ay,az]=b.mass.local_centre;
    let [fx,fy,fz]=b.force.force;
    let [tx,ty,tz]=b.force.torque;
    let [lx,ly,lz]=b.saved.linear;
    let [wx,wy,wz]=b.saved.angular;
    let [mx,my,mz]=b.momentum.map_or([0.;3],|x|x.0);
    let [ix,iy,iz,ixy,ixz,iyz]=b.inertia;
    kg::P3BodyRow {
        id:u64::from(b.id.index)|(u64::from(b.id.generation)<<32),
        pose_t_x:p.translation.x,pose_t_y:p.translation.y,pose_t_z:p.translation.z,
        pose_q_x:p.rotation.x,pose_q_y:p.rotation.y,pose_q_z:p.rotation.z,pose_q_w:p.rotation.w,
        pose_s_x:p.scale.x,pose_s_y:p.scale.y,pose_s_z:p.scale.z,active:b.target.is_some() as _,
        target_t_x:t.translation.x,target_t_y:t.translation.y,target_t_z:t.translation.z,
        target_q_x:t.rotation.x,target_q_y:t.rotation.y,target_q_z:t.rotation.z,target_q_w:t.rotation.w,
        target_s_x:t.scale.x,target_s_y:t.scale.y,target_s_z:t.scale.z,
        motion:r.motion_kind.into(),ccd_mode:r.ccd_mode.into(),reserved:u16::from_le_bytes(r.reserved).into(),
        gravity_scale:r.gravity_scale,linear_damping:r.linear_damping,angular_damping:r.angular_damping,
        mass_centre_x:ax,mass_centre_y:ay,mass_centre_z:az,mass_inv_mass:b.mass.inv_mass,
        mass_inverse_xx:xx,mass_inverse_yy:yy,mass_inverse_zz:zz,mass_inverse_xy:xy,mass_inverse_xz:xz,mass_inverse_yz:yz,
        force_x:fx,force_y:fy,force_z:fz,torque_x:tx,torque_y:ty,torque_z:tz,
        saved_linear_x:lx,saved_linear_y:ly,saved_linear_z:lz,saved_angular_x:wx,saved_angular_y:wy,saved_angular_z:wz,
        flags:b.saved.flags.into(),quiet:b.saved.quiet_ticks.into(),p_x:b.p.x,p_y:b.p.y,p_z:b.p.z,
        rot_x:b.rot.x,rot_y:b.rot.y,rot_z:b.rot.z,rot_w:b.rot.w,
        axes:match b.axes{tumble::Axes::Free=>0,tumble::Axes::Steady=>1,tumble::Axes::Singular=>2},
        state_rate_x:b.spin.x,state_rate_y:b.spin.y,state_rate_z:b.spin.z,state_held:b.momentum.is_some() as _,
        state_momentum_x:mx,state_momentum_y:my,state_momentum_z:mz,
        inertia_xx:ix,inertia_yy:iy,inertia_zz:iz,inertia_xy:ixy,inertia_xz:ixz,inertia_yz:iyz,
        v_x:b.v.x,v_y:b.v.y,v_z:b.v.z,prescribed_linear_x:b.prescribed_linear.x,
        prescribed_linear_y:b.prescribed_linear.y,prescribed_linear_z:b.prescribed_linear.z,
        endpoint_moves:b.endpoint_moves as _,wake:b.wake as _,radius:b.radius,
    }
}

fn solver_motion(bodies:&[Body])->Vec<u32>{
    let input:Vec<_>=bodies.iter().map(solver_loan).collect();
    let mut result=vec![0;input.len()];
    let count=kg::p3_solver_population(&input,input.len().try_into().unwrap(),&mut result).unwrap();
    assert_eq!(count,input.len() as u64);
    result
}
