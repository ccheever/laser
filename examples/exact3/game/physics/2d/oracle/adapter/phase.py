from . import patch,replace,Path

def span(src,module,first,last,new):
    path=src/(module+'.rs')
    code=path.read_text()
    start=code.index(first)
    finish=code.index(last,start)
    path.write_text(code[:start]+new+'\n'+code[finish:])

def phase(src):
    patch(src,'solver/lanes','(c, h): (&PhysicsConfig, f32),','settings: (&PhysicsConfig, f32),')
    replace(src,'solver/lanes','kernel',Path(__file__).with_name('packed.rs').read_text())
    from overlay import add
    add(src/'assembly.rs',Path('oracle/adapter/path.rs').read_text())
    replace(src,'assembly','owner','''let mut node=e;
        let mut state=initial_path();
        loop {
            let rigid=w.has::<RigidBody2D>(node);
            let parent=if rigid {None} else {w.parent(node)};
            let pose=parent.and_then(|_|w.get::<Transform>(node).map(|t|t.0)).unwrap_or(Pose::IDENTITY);
            state=k::p2_path(&state,&k::pose(pose),true,rigid,parent.is_some()).unwrap();
            match state.action {
                0=>return Ok(Some((node,unpack_path(state)?))),
                1=>node=parent.unwrap(),
                2=>return Ok(None),
                _=>unreachable!()
            }
        }''')
    span(src,'assembly','                let centre =','                solids.push(','''                let centre=k::unpack(k::p2_centroid(&k::pose(local),k::v(xy(c.offset)),k::v(m.centre)).unwrap());
''')
    span(src,'assembly','            if w.has::<RigidBody2D>(child)', '        }\n    }\n    if !solids', '''            let rigid=w.has::<RigidBody2D>(child);
            let pose=if rigid {Pose::IDENTITY} else {w.get::<Transform>(child).map_or(Pose::IDENTITY,|t|t.0)};
            let next=k::p2_path(&path_from(local),&k::pose(pose),false,rigid,true).unwrap();
            if next.action==1 {walk.push((child,unpack_path(next)));}
''')
    span(src,'assembly','    if !solids.iter().any(', '\n}', '''    let words=solids.iter().flat_map(|(key,m)| [*key,m.area.to_bits(),m.centre.x.to_bits(),
            m.centre.y.to_bits(),m.inertia.to_bits()]).collect::<Vec<_>>();
    let mut data=vec![0; words.len()];
    let mut tmp=vec![0; words.len()];
    let r=k::p2_compound(root.index,&words,&mut data,&mut tmp).unwrap();
    match r.status {
        0=>Ok(Some(MassProps2D{local_centre:[r.centre.x,r.centre.y],inv_mass:r.inverse,inv_inertia:r.angular})),
        1=>Err(StepError::Invalid("nonfinite scalar")),
        2=>Err(StepError::Invalid("compound area and inertia")),
        3=>Ok(None),
        _=>unreachable!()
    }''')
    span(src,'authored','    let k = if reach','    let solids:','    let scale=k::p2_mass_scale(reach).unwrap();')
    span(src,'authored','    if solids.is_empty()', '\n}',
        '    k::mass(solids.into_iter(),density,scale,true)')
    replace(src,'authored','validate_mass','''valid(k::p2_validate_mass(k::v(vec2(mass.local_centre)),
        mass.inv_mass,mass.inv_inertia,motion==Motion::Dynamic).unwrap(),"body mass properties")''')
    replace(src,'authored','inertia','Ok(k::p2_inertia(mass.inv_inertia).unwrap())')
    replace(src,'authored','velocity','''let r=k::p2_velocity(k::v(linear),angular).unwrap();
        valid(r.ok,"nonfinite scalar")?;
        Ok(Velocity{linear:[r.v.x,r.v.y],angular:r.spin,..Default::default()})''')
    replace(src,'authored','forces','''let r=k::p2_velocity(k::v(force),torque).unwrap();
        valid(r.ok,"nonfinite scalar")?;
        Ok(Forces{force:[r.v.x,r.v.y],torque:r.spin})''')
    replace(src,'authored','integrate_prescription','''let r=k::p2_integrate(&k::pose(pose),k::v(linear),angular,dt).unwrap();
        valid(r.ok,"kinematic velocity turns at least half a turn")?;
        let t=r.pose.t; pose.translation=Vec3::new(t.x,t.y,t.z);pose.rotation=k::quat(r.pose.q);Ok(pose)''')
    span(src,'step','        let active = active\n','        let cold_parts =', '''        let flags=k::p2_pair_flags(active,selected.is_some_and(|s|!s.is_empty()),
            a.body.moving_prescription(),b.body.moving_prescription(),a.collider.is_some_and(|c|!c.sensor),
            b.collider.is_some_and(|c|!c.sensor),a.body.dynamic(),b.body.dynamic()).unwrap();
        let (active,mechanical,blocking)=(flags.active,flags.mechanical,flags.blocking);''')
    span(src,'step','                let core = |end:', '                if let Some(((m, _)', '''                let place=|i:usize,point:V,b:&Body,n:V| k::unpack(k::p2_anchor(swept,r.disc_radius[i],k::v(b.p),
                    k::v(shift),k::v(pt.core[i]),k::v(point),k::v(n),k::v(b.rot)).unwrap());
                r.anchors[0][i]=place(0,pt.a,&a.body,-p.n);
                r.anchors[1][i]=place(1,pt.b,&b.body,p.n);''')
    span(src,'step','            let t_new = tangent_2d(p.n);','            for (i, pt)', '')
    span(src,'step','                        let impulse = check_vec2(old * v.jn[j]', '                    }','''                        let seed=k::p2_seed(k::v(old),v.jn[j],v.jt[j],k::v(p.n),mu).unwrap();
                        valid(seed.ok,"nonfinite scalar")?;
                        jn[i]=seed.j.x; jt[i]=seed.j.y;''')
    span(src,'step','    let bytes = l.scratch_bytes(admitted, sweeps','    scratch.solve(','''    let cost=k::p2_charge(l.max_scratch_bytes,admitted,sweeps,rows,scratch.rolls.len() as u64).unwrap();
    let bytes=k::charge(cost,"scratch bytes","max_scratch_bytes",l.max_scratch_bytes.into())?;''')
    span(src,'commit','    let size = (w.resource::<ManifoldMetas2D>()','    capacity(\n        "max_map_row_slots"', '''    let limit=u64::from(l.max_manifolds);
    let r=k::p2_cardinality(w.resource::<ManifoldMetas2D>().0.len() as u64,remove.len() as u64,s.inserted,limit).unwrap();
    let size=k::charge(r,"manifolds","max_manifolds",limit)?;''')
    patch(src,'commit','if was && *present && ground.discontinuous(*p) {','''let action=k::p2_observation(was,*present,was && *present && ground.discontinuous(*p)).unwrap();
        if action==3 {''')
    patch(src,'commit','        was != *present','        matches!(action,1|2)')
    span(src,'commit','    let count = (touching_set.', '    #[cfg(test)]','''    let limit=u64::from(l.max_touching_pairs);
    let r=k::p2_cardinality(touching_set.0.len() as u64,removed as u64,added as u64,limit).unwrap();
    drop(observed);
    drop(touching_set);
    k::charge(r,"touching","max_touching_pairs",limit)?;''')
    replace(src,'ccd','carrier_rate','k::unpack(k::p2_carrier(k::v(c.prescribed_linear),k::v(at),k::v(c.origin()),c.spin).unwrap())')
    replace(src,'ccd','displacement','''let r=k::p2_displacement(k::v(body.p),k::v(body.v),body.spin,h).unwrap();
        r.ok.then(||(space(k::unpack(r.v)),r.spin))''')
    patch(src,'ccd/search','a >= 0. && b >= 0. && error <= a + b + 2. * exact_game_math::sqrt(a * b)',
        'k::p2_clearance(a,b,error).unwrap()')
    span(src,'ccd/search','    if clear(left)?','\n}', '''    let mut cursor=k::P2Bracket{dt:left,..Default::default()};
    while cursor.stage!=3 {
        cursor=k::p2_bracket(&cursor,clear(cursor.dt)?).unwrap();
    }
    Ok(cursor.dt)''')
    span(src,'ccd/search','        if (beta <= 0.', '        if let Some((vn, (contact, raw)))', '''        if k::p2_clear_path(beta,sigma,left,eps,room,allowance,slop,owes_impact,segment).unwrap() {
            return Ok(None);
        }''')
    span(src,'ccd/search','        let floor = prescribed_roots', '\n    }\n    unreachable!()', '''        let next=k::p2_search_step(prescribed_roots,turning,time,sigma,room,beta,straight,
            remain,advances,budget,tiny).unwrap();
        if next.clamp {return Ok(Some((next.time,Event::Clamp(p.n),advances)));}
        tiny=next.tiny;
        time=next.time;''')
    replace(src,'source_geometry','feature','k::p2_feature(names[0].ordinal,names[1].ordinal,raw).unwrap()')
    span(src,'source_geometry','        if p.n != next.n','\n    }\n}', '''        match k::p2_merge_choice(k::v(p.n),k::v(next.n),old,dist).unwrap() {
            0=>continue,
            1=>{*p=next;continue;}
            _=>{}
        }
        let [a,b]=p.points;
        let [c,d]=next.points;
        let parts=[a,b,c,d];
        let r=k::p2_extremes(k::v(p.n),k::v(a.a),k::v(b.a),k::v(c.a),k::v(d.a),
            p.count as u32,next.count as u32).unwrap();
        p.points=[parts[r.lo as usize],parts[r.hi as usize]];
        p.count=r.count as usize;''')
