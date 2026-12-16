// Call the unmodified scalar run_solve_pass. Its non-profile build returns
// zero, so observe work separately through the original Row::width.
pub(super) fn probe_passes(generated:bool) {
    let mut seed=0x94d049bbu32;
    let mut rand=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed};
    let special=[-0.,0.,f32::INFINITY,f32::NEG_INFINITY,f32::NAN,f32::from_bits(1),
        -f32::from_bits(1),f32::MAX,-f32::MAX];
    let float_fields=5+27+2+4;
    let directed=float_fields*special.len();
    for sample in 0..if generated {directed+4096}else{34} {
        // Freeze both directed signs of zero for the rolling arm.
        let sample=if !generated && sample>=32 {32*special.len()+sample-32}else{sample};
        let directed_case=generated || sample>=32;
        let mode=if directed_case && sample<directed {1}else if generated {rand()%64}else{sample as u32};
        let mut c=PhysicsConfig::default();
        let mut h=c.dt/c.substeps as f32;
        let relax=mode&1!=0;
        let rolling=mode&2==0;
        let skip=if mode==5 {3}else{usize::from(mode&4!=0)};
        let steps=if mode==6 {0}else{1+(mode%3)};
        let mut order:[usize;3]=[2,0,1];
        if mode&8!=0 {order.reverse();}
        if mode==7 {order=[1,0,1];}
        let mut b=[Body::default();4];
        for (i,v) in b.iter_mut().enumerate() {
            v.rot=V::X;
            v.mass.inv_mass=0.5+i as f32*0.25;
            v.mass.inv_inertia=if i==0 {0.}else{0.25};
            v.v=V::new(2.-i as f32,i as f32-0.5);
            v.spin=1.-2.*i as f32;
        }
        let mut rows=[Row::default();3];
        let mut rolls=[Roll::default();3];
        for (i,r) in rows.iter_mut().enumerate(){
            r.ids=if mode&16!=0 && i==0 {[1,1]}else{[i,i+1]};
            r.n=V::X;
            r.count=if i==1 {1}else{2};
            r.mu=0.3;
            r.swept=i==2;
            r.depth=0.002;
            r.j=V::new(0.125,0.25);
            r.t=V::new(0.1,-0.05);
            r.responded=[i==1,i==0];
            if i!=2 {r.coeff=Some(SoftCoeffs::compute(h,6.,0.75));}
            if i==1 && mode%3==0 {r.joint=Some(EntityKey::default().to_entity());}
            if i==1 && mode>=24 {
                r.joint=Some(EntityKey::default().to_entity());
                r.coeff=if mode%4<2 {None}else{Some(SoftCoeffs::HARD)};
            }
            r.anchors=[[V::Y,-V::Y];2];
            r.refresh(&b,c.slop,true);
            r.gap=V::new(-0.003,0.001);
            rolls[i]=Roll{arm:if mode==3 {0.}else{0.5},spent:0.015*(i+1) as f32};
        }
        if directed_case {
            let v=&mut b[0];
            let r=&mut rows[0];
            let a=&mut r.normal;
            let [a0,a1]=&mut a.arm;
            let t=&mut r.tangent;
            let [t0,t1]=&mut t.arm;
            let s=r.coeff.as_mut().unwrap();
            let roll=&mut rolls[0];
            let params=[
                &mut v.v.x,&mut v.v.y,&mut v.spin,&mut v.mass.inv_mass,&mut v.mass.inv_inertia,
                &mut r.n.x,&mut r.n.y,
                &mut a0.x,&mut a0.y,&mut a1.x,&mut a1.y,&mut a.diag.x,&mut a.diag.y,&mut a.off,
                &mut t0.x,&mut t0.y,&mut t1.x,&mut t1.y,&mut t.diag.x,&mut t.diag.y,&mut t.off,
                &mut r.mu,&mut r.depth,&mut s.mass_scale,&mut s.impulse_scale,&mut s.bias_rate,&mut r.gap.x,&mut r.gap.y,
                &mut r.j.x,&mut r.j.y,&mut r.t.x,&mut r.t.y,&mut roll.arm,&mut roll.spent,
                &mut c.max_push_out_speed,&mut c.restitution_threshold,&mut c.slop,&mut h
            ];
            assert_eq!(params.len(),float_fields);
            if sample<directed {
                *params[sample/special.len()]=special[sample%special.len()];
            }else{
                for _ in 0..3 {
                    let i=rand() as usize%float_fields;
                    *params[i]=(rand() as i32 as f32)*1e-9;
                }
            }
        }
        let inputs:Vec<_>=rows.iter().zip(rolls).map(|(r,q)|{
            let s=r.coeff.unwrap_or(SoftCoeffs{mass_scale:0.,impulse_scale:0.,bias_rate:0.});
            words!(r.ids[0] as u32,r.ids[1] as u32,r.count as u32,r.joint.is_some(),r.swept,
                r.coeff.is_some(),r.n,r.normal,r.tangent,r.mu,r.depth,s.mass_scale,s.impulse_scale,
                s.bias_rate,r.gap,r.j,r.t,r.responded[0],r.responded[1],q.arm,q.spent)
        }).collect();
        let bodies=b.map(|x|words!(Endpoint(x)));
        let cfg=words!(c.max_push_out_speed,c.restitution_threshold,c.slop,h,relax,skip as u32,steps,rolling);
        let work=order[skip..].iter().map(|&i| rows[i].width()).sum::<u64>()*u64::from(steps);
        for _ in 0..steps {
            run_solve_pass(false,&[],&order,&mut [],&mut rows,&mut rolls,&mut b,&mut [],c,h,relax,skip,rolling);
        }
        let j:Vec<_>=rows.iter().zip(rolls).flat_map(|(r,q)|words!(r.j,r.t,r.responded[0],r.responded[1],q.spent)).collect();
        let m:Vec<_>=b.iter().flat_map(|x|words!(x.v,x.spin)).collect();
        println!(r#"["pass",[{inputs:?},{bodies:?},{order:?},{},{},{}],[[0,{work}],{j:?},{m:?}]]"#,
            cfg.iter().map(u64::to_string).collect::<Vec<_>>().join(","),j.len(),m.len());
    }
}
