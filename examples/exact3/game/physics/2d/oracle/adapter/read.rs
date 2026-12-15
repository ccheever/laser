        let (rigid,mass,force,saved)=(b.rigid,b.mass,b.force,b.saved);
        let raw=w.get::<Transform>(e).map(|p|p.0);
        let target=read::<KinematicTarget>(w,e);
        let columns=k::P2Columns{
            kind:rigid.motion_kind.into(),ccd:rigid.ccd_mode.into(),
            reserved0:rigid.reserved[0].into(),reserved1:rigid.reserved[1].into(),flags:saved.flags.into(),
            linear_damping:rigid.linear_damping,angular_damping:rigid.angular_damping,gravity:rigid.gravity_scale,
            centre:k::v(vec2(mass.local_centre)),inverse:mass.inv_mass,inertia:mass.inv_inertia,
            force:k::v(vec2(force.force)),torque:force.torque,
            v:k::v(vec2(saved.linear)),spin:saved.angular,active:target.active,
        };
        let value=k::p2_read(raw.is_some(),w.parent(e).is_some(),&k::pose(raw.unwrap_or_default()),
            &columns,&k::pose(target.pose),dt).unwrap();
        if value.status!=0{
            let errors=["nonfinite scalar","quaternion","rigid pose","missing rigid pose","parented root",
                        "body coefficients","reserved body flags","body","kinematic target"];
            return Err(StepError::Invalid(errors[value.status as usize-1]));
        }
        b.pose=planar(raw.unwrap())?;
        k::write(&mut b,value.motion);
        b.mass.inv_mass=value.mass;
        b.mass.inv_inertia=value.inertia;
        b.prescribed_linear=k::unpack(value.prescribed);
        if target.active==1 {b.target=Some(planar(target.pose)?);}
