pub(super) fn probe_sleep(generated:bool){
    let special=[-0.,0.,f32::INFINITY,f32::NEG_INFINITY,f32::NAN,f32::from_bits(1),
        -f32::from_bits(1),f32::MAX,-f32::MAX];
    let mut seed=0xd35d24fau32;
    let mut rand=||{seed=seed.wrapping_mul(22695477).wrapping_add(1);seed};
    let directed=10*special.len();
    for i in 0..if generated {directed+4096}else{32}{
        let mut config=PhysicsConfig::default();
        config.quiet_ticks=3;
        config.linear_sleep_speed=0.125;
        config.angular_sleep_speed=0.25;
        let mut s=SolverScratch::default();
        s.roots=vec![0,0,2,3];
        s.bodies=vec![Body::default();4];
        for (j,b) in s.bodies.iter_mut().enumerate(){
            b.pose=Pose::IDENTITY;
            b.v=V::new(-0.0,0.0625);
            b.spin=-0.;
            b.rigid.motion_kind=if j==3{1}else{2};
            b.saved.quiet_ticks=2;
            b.saved.linear=[1.,-0.];
            b.saved.angular=0.5;
            b.saved.flags=1;
        }
        s.bodies[3].target=Some(Pose::IDENTITY);
        s.rows=vec![Row{ids:[0,1],..Default::default()},Row{ids:[1,3],..Default::default()}];
        let b=&mut s.bodies[0];
        if generated {
            if i<directed {
                b.target=Some(Pose::IDENTITY);
                let [sx,sy]=&mut b.saved.linear;
                let params=[&mut b.prescribed_linear.x,&mut b.prescribed_linear.y,&mut b.v.x,&mut b.v.y,
                    &mut b.spin,sx,sy,&mut b.saved.angular,
                    &mut config.linear_sleep_speed,&mut config.angular_sleep_speed];
                *params[i/special.len()]=special[i%special.len()];
            }else{
                for (j,b) in s.bodies.iter_mut().enumerate(){
                    b.rigid.motion_kind=(rand()%3) as u8;
                    b.rigid.ccd_mode=(rand()>>24) as u8 & 129;
                    b.saved.quiet_ticks=(rand()%12) as u16;
                    b.wake=rand()%13==0;
                    b.v=V::new((rand()%5) as f32/32.,(rand()%5) as f32/32.);
                    b.spin=(rand()%5) as f32/16.;
                    b.prescribed_linear=V::new((rand()%3) as f32,0.);
                    s.roots[j]=rand() as usize%(j+1);
                }
                config.quiet_ticks=1+rand()%10;
            }
        }else{
            match i {
                0=>{},
                1=>b.wake=true,
                2=>b.rigid.ccd_mode=NO_SLEEP,
                3=>b.rigid.ccd_mode=1,
                4=>b.v=V::new(0.125,0.),
                5=>b.v=V::new(f32::from_bits(0.125f32.to_bits()-1),0.),
                6=>b.spin=-0.25,
                7=>b.spin=f32::from_bits(0.25f32.to_bits()-1),
                8=>b.saved.quiet_ticks=1,
                9=>b.saved.quiet_ticks=u16::MAX,
                10=>{config.quiet_ticks=65535;b.saved.quiet_ticks=u16::MAX;},
                11=>{b.v=V::ZERO;config.linear_sleep_speed=0.;config.angular_sleep_speed=0.;},
                12=>s.bodies[3].prescribed_linear=V::Y,
                13=>s.bodies[3].spin=-1.,
                14=>{s.rows[1].ids=[3,1];s.bodies[3].spin=1.;},
                15=>{s.bodies[3].target=None;s.bodies[3].spin=1.;},
                16=>b.v.x=f32::INFINITY,
                17=>b.spin=f32::NAN,
                18=>s.bodies[2].v.y=f32::NEG_INFINITY,
                19=>{b.wake=true;b.spin=-0.;},
                20=>b.v=V::new(0.1,0.1),
                21=>b.saved.quiet_ticks=0,
                22=>{s.bodies[1].wake=true;s.bodies[0].saved.quiet_ticks=1;},
                23=>s.bodies[3].rigid.motion_kind=0,
                24=>b.rigid.ccd_mode=127,
                25=>{b.v.x=f32::from_bits(1);b.spin=f32::from_bits(1);config.angular_sleep_speed=0.;},
                26=>b.saved.quiet_ticks=3,
                27=>b.rigid.ccd_mode=129,
                28=>s.bodies[3].prescribed_linear=V::X,
                29=>{s.bodies[3].prescribed_linear=V::X;s.rows[1].ids=[2,3];},
                30=>{b.v=V::ZERO;config.linear_sleep_speed=f32::NAN;},
                _=>{b.spin=f32::INFINITY;}
            }
        }
        let inputs:Vec<_>=s.bodies.iter().zip(&s.roots).map(|(v,&root)|words!(root as u32,
            v.rigid.motion_kind,v.rigid.ccd_mode,v.wake,v.target.is_some(),v.prescribed_linear,
            v.v,v.spin,v.saved.quiet_ticks,v.saved.flags,vec2(v.saved.linear),v.saved.angular)).collect();
        let edges:Vec<_>=s.rows.iter().map(|r| r.ids).collect();
        let (status,used)=match s.oracle_sleep(config) {
            Ok(())=>(0,s.bodies.len()),
            Err(StepError::Invalid("nonfinite scalar"))=>{
                let i=s.bodies.iter().position(|v| v.dynamic()&&(!v.v.x.is_finite()||!v.v.y.is_finite()||!v.spin.is_finite())).unwrap();
                (i+3,i)
            },
            other=>panic!("unexpected sleep result {other:?}")
        };
        let saved:Vec<_>=s.bodies[..used].iter().flat_map(|v|words!(v.saved.quiet_ticks,v.saved.flags,
            vec2(v.saved.linear),v.saved.angular)).collect();
        println!(r#"["sleep",[{inputs:?},{edges:?},{},{},{},false,false,{}],[[{status}],{saved:?}]]"#,
            config.linear_sleep_speed.to_bits(),config.angular_sleep_speed.to_bits(),config.quiet_ticks,5*s.bodies.len());
    }
}
