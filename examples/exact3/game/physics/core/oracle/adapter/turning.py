from .settings import replace
def overlay(src):
    p=src/'tier_sweep_paths.rs'
    code=p.read_text()
    code=code.replace('(p.body.rigid.ccd_mode | q.body.rigid.ccd_mode) & !NO_SLEEP == CcdMode::SWEPT','pc_abi::pc_swept(p.body.rigid.ccd_mode.into(),q.body.rigid.ccd_mode.into()).unwrap()')
    a=code.index('            let rest = |bound: &Aabb|')
    b=code.index('\n        });',a)
    code=code[:a]+'''
            let pack=|(id,t):&(u32,Aabb)|[t.min.x.to_bits(),*id,t.min.y.to_bits(),t.min.z.to_bits(),t.max.x.to_bits(),t.max.y.to_bits(),t.max.z.to_bits()];
            pc_abi::pc_path_less(&pack(a),&pack(b)).unwrap()'''+code[b:]
    a=code.index('            let sign = if a.dot(q)')
    b=code.index('\n        }\n    }\n    Ok(move |n|',a)
    code=code[:a]+'''
            let quat=|q:exact_game_math::Quat|pc_abi::GMQuat{x:q.x,y:q.y,z:q.z,w:q.w};
            angular+=pc_abi::pc_snap_angle(quat(a),quat(q),reach[j],carrier.map_or(0.,|c|c.1.offset.length())).unwrap();'''+code[b:]
    code=code.replace('Ok(move |n| -wide::lower(-(relative.dot(wide_vector(n)).max(0.) + angular)))','''
    let point=|v:wide::Point|{let [x,y,z]=v.0;pc_abi::PcPoint{x,y,z}};
    Ok(move |n|pc_abi::pc_snap_charge(&point(relative),&point(wide_vector(n)),angular).unwrap())''')
    a=code.index('    if !error.is_finite()',code.index('fn prescribed_end'))
    b=code.index('\n}',a)
    code=code[:a]+'''
    let mut c=pc_abi::pc_end_begin(from,end,error).unwrap();
    while c.action!=0{
        let t=if c.action==2{c.limit}else{c.clock};
        let bodies=at(f32::from_bits(t))?;
        let fail=c.action==1 && last && gap(bodies.map(|mut b|{b.pose=b.target.unwrap_or(b.pose);b}))<0.;
        let room=if fail{0.}else{gap(bodies)};
        c=pc_abi::pc_end_step(&c,room,fail).unwrap();
    }
    #[cfg(test)]{*work+=c.work;}
    Ok(c.ok)'''+code[b:]
    a=code.index('    let from = clock + elapsed;',code.index('fn turning_cells'))
    b=code.index('    let certify = ',a)
    code=code[:a]+code[b:]
    a=code.index('        let mut room =',code.index('fn turning_cells'))
    b=code.index('\n}',a)
    code=code[:a]+'''
        let safe=pc_abi::pc_turn_safe(pc_v(n),pc_v(a[0].origin()),pc_v(a[1].origin()),pc_v(z[0].origin()),pc_v(z[1].origin()),
            start_gap,depth,snap(n),speed,dt,radius).unwrap();
        (safe,gap(&z),start_gap)
    };
    let mut c=pc_abi::pc_turn_begin(clock,elapsed,end,depth).unwrap();
    let mut a=initial;
    while c.action!=0{
        if c.action==3{a=at(c.lo)?;}
        let z=at(c.hi)?;
        let (safe,endpoint,start)=certify(a,z,c.dt);
        if c.action==1 && safe{a=z;}
        c=pc_abi::pc_turn_step(&c,safe,endpoint,start).unwrap();
    }
    Ok(c.result)'''+code[b:]
    p.write_text(code)
