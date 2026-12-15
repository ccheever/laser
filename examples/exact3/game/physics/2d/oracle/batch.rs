// Exercise the stock pack layout, including unused slots, with a
// singleton before or after it. Every comparison includes the two
// body tables. A packed write only updates the compact one.
pub(crate) fn probe_batches(generated:bool) {
    let mut seed=0x7820a2cdu32;
    let mut rand=||{seed=seed.wrapping_mul(1103515245).wrapping_add(12345);seed};
    let special=[-0.,0.,f32::INFINITY,f32::NEG_INFINITY,f32::NAN,f32::from_bits(1),
        -f32::from_bits(1),f32::MAX,-f32::MAX];
    let directed=36*special.len();
    let probes=if generated {(0..2048+2*directed).collect::<Vec<_>>()}else{
        (2*directed..2*directed+24).chain([26,27,54,55,62,63].map(|f|f*special.len()+4)).collect()
    };
    for sample in probes {
        let mode=if sample<2*directed {2}else if generated {rand()%256}else{(sample-2*directed) as u32};
        let mut c=PhysicsConfig::default();
        let mut h=c.dt/c.substeps as f32;
        let relax=mode&1!=0;
        let warm=mode%3==0;
        let skip=usize::from(mode&4!=0);
        let steps=if warm{1u32}else{1+mode%3};
        let n=2+(mode/2%3) as usize;
        let mut b=[Body::default();8];
        for (i,v) in b.iter_mut().enumerate() {
            v.rot=V::X;
            v.p=V::new(0.02*i as f32,-0.01);
            v.mass.inv_mass=0.5+i as f32*0.25;
            v.mass.inv_inertia=if i==0 {0.}else{0.25};
            v.v=V::new(2.-i as f32,i as f32-0.5);
            v.spin=1.-2.*i as f32;
        }
        let poses=b.map(|v|BodyPose{p:v.p,rot:v.rot});
        let mut vels=b.map(|v|BodyVel{v:v.v+V::Y,spin:v.spin-0.25});
        let mut rows=[Row::default();5];
        for (i,r) in rows.iter_mut().enumerate(){
            r.ids=if i==4 {[1,0]}else{[if mode&8!=0 {0}else{2*i},2*i+1]};
            r.n=V::X;
            r.count=1+i%2;
            r.swept=i%2==0;
            r.mu=0.3;
            r.depth=0.002;
            r.j=V::new(0.125,0.25);
            r.t=V::new(0.1,-0.05);
            if i!=2 {r.coeff=Some(SoftCoeffs::compute(h,6.,0.75));}
            if i==4 && mode&2!=0 {r.joint=Some(EntityKey::default().to_entity());}
            r.anchors=[[V::Y,-V::Y];2];
            r.refresh(&b,c.slop,true);
        }
        let mut pack=Pack::default();
        let mut aux=PackAux::default();
        let ids=[0,1,2,3];
        pack.fill(&mut aux,&rows,&ids[..n],&b,&poses,c.slop);
        let mut groups=[Group{rows:ids,len:n as u8,lanes:true,pack:0}, Group::single(4)];
        if mode&16!=0 {groups.reverse();}
        if sample<2*directed {
            if sample>=directed {
                pack.gap[0].0[0]=-0.01;
                pack.gap[1].0[0]=-0.02;
                pack.two[0]=u32::MAX;
                rows[0].count=2;
            }
            let p=&mut pack;
            let v=&mut vels[0];
            let mut field=0;
            macro_rules! vary { ($($value:expr),+) => {
                $(if field==(sample%directed)/special.len() {$value=special[sample%special.len()];}
                  field+=1;)+
            }}
            vary!(v.v.x,v.v.y,v.spin,p.inv_mass[0].0[0],p.inv_inertia[0].0[0],p.nx.0[0],p.ny.0[0],
                p.n_arm[0][0].0[0],p.n_arm[0][1].0[0],p.n_arm[1][0].0[0],p.n_arm[1][1].0[0],
                p.n_diag[0].0[0],p.n_diag[1].0[0],p.n_off.0[0],
                p.t_arm[0][0].0[0],p.t_arm[0][1].0[0],p.t_arm[1][0].0[0],p.t_arm[1][1].0[0],
                p.t_diag[0].0[0],p.t_diag[1].0[0],p.t_off.0[0],
                p.mu.0[0],p.depth.0[0],p.mass_scale.0[0],p.impulse_scale.0[0],p.bias_rate.0[0],
                p.gap[0].0[0],p.gap[1].0[0],p.j[0].0[0],p.j[1].0[0],p.t[0].0[0],p.t[1].0[0],
                c.max_push_out_speed,c.restitution_threshold,c.slop,h);
            assert_eq!(field,36);
            b[0].mass.inv_mass=p.inv_mass[0].0[0];
            b[0].mass.inv_inertia=p.inv_inertia[0].0[0];
            let tangent=tangent_2d(V::new(p.nx.0[0],p.ny.0[0]));
            p.tx.0[0]=tangent.x;
            p.ty.0[0]=tangent.y;
        }else if generated {
            for v in &mut vels {
                v.spin=(rand() as i32 as f32)*1e-8;
                v.v.x=(rand() as i32 as f32)*1e-9;
            }
            for i in 0..n{
                pack.gap[0].0[i]=(rand() as i32 as f32)*1e-12;
                pack.gap[1].0[i]=(rand() as i32 as f32)*1e-12;
                pack.j[0].0[i]=(rand() as f32)*1e-10;
            }
        }
        let mut inputs:Vec<_>=rows.iter().map(|r|{
            let s=r.coeff.unwrap_or(SoftCoeffs{mass_scale:0.,impulse_scale:0.,bias_rate:0.});
            words!(r.ids[0] as u32,r.ids[1] as u32,r.count as u32,r.joint.is_some(),r.swept,
                r.coeff.is_some(),r.n,r.normal,r.tangent,r.mu,r.depth,s.mass_scale,s.impulse_scale,
                s.bias_rate,r.gap,r.j,r.t,r.responded[0],r.responded[1],0u32,0u32)
        }).collect();
        for i in 0..L {
            let p=&pack;
            let axis=|arm:[[F;2];2],diag:[F;2],off:F|Axis{
                arm:arm.map(|a|V::new(a[0].0[i],a[1].0[i])),diag:V::new(diag[0].0[i],diag[1].0[i]),off:off.0[i]};
            inputs.push(words!(p.ends[0][i],p.ends[1][i],1+u32::from(p.two[i]!=0),
                0u32,p.swept[i],1u32,p.nx.0[i],p.ny.0[i],axis(p.n_arm,p.n_diag,p.n_off),axis(p.t_arm,p.t_diag,p.t_off),
                p.mu.0[i],p.depth.0[i],p.mass_scale.0[i],p.impulse_scale.0[i],p.bias_rate.0[i],
                p.gap[0].0[i],p.gap[1].0[i],p.j[0].0[i],p.j[1].0[i],p.t[0].0[i],p.t[1].0[i],
                p.responded[0][i],p.responded[1][i],0u32,0u32));
        }
        let bodies:Vec<_>=vels.iter().zip(b).map(|(v,a)|words!(v.v,v.spin,a.mass.inv_mass,a.mass.inv_inertia)).collect();
        let order=groups.map(|g|words!(g.len,g.lanes,g.pack,g.rows[0] as u32));
        let cfg=words!(rows.len() as u32,c.max_push_out_speed,c.restitution_threshold,c.slop,h,relax,skip as u32,steps,warm);
        let work=groups[skip..].iter().flat_map(|g|g.rows()).map(|&i| rows[i].width()).sum::<u64>()*u64::from(steps);
        if warm {
            for g in &groups[skip..]{
                if g.lanes{pack.warm(&mut vels);}
                else{
                    let r=&mut rows[g.rows[0]];
                    load_ends(r.ids,&vels,&mut b);
                    r.warm(&mut b);
                    store_ends(r.ids,&mut vels,&b);
                }
            }
        }else{
            for _ in 0..steps {
                run_solve_pass(true,&groups,&[],std::slice::from_mut(&mut pack),&mut rows,&mut [],
                               &mut b,&mut vels,c,h,relax,skip,false);
            }
        }
        let mut j:Vec<_>=rows.iter().flat_map(|r|words!(r.j,r.t,r.responded[0],r.responded[1],0u32)).collect();
        for i in 0..L{
            j.extend(words!(pack.j[0].0[i],pack.j[1].0[i],pack.t[0].0[i],pack.t[1].0[i],
                pack.responded[0][i]!=0,pack.responded[1][i]!=0,0u32));
        }
        let mirror=groups[skip..].iter().any(|g|!g.lanes);
        let mut m=Vec::new();
        for (i,(v,a)) in vels.iter().zip(b).enumerate(){
            let set=mirror&&i<2;
            m.extend(words!(v.v,v.spin,set));
            if set {m.extend(words!(a.v,a.spin));}else{m.extend([0;3]);}
        }
        println!(r#"["batch",[{inputs:?},{bodies:?},{order:?},{},{},{}],[[0,{work}],{j:?},{m:?}]]"#,
            cfg.iter().map(u64::to_string).collect::<Vec<_>>().join(","),j.len(),m.len());
    }
}
