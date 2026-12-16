from . import replace,patch,Path
from overlay import add

def solver(src):
    replace(src,'solver','wide_bytes','k::p2_wide_bytes(rows.try_into().unwrap(),bodies.try_into().unwrap()).unwrap()')
    replace(src,'solver','resist','''let [a,z]=row.ids;
        let r=k::p2_resist(self.arm,self.spent,row.j.x,row.j.y,b[a].spin,b[z].spin,
            b[a].mass.inv_inertia,b[z].mass.inv_inertia).unwrap();
        self.spent=r.spent; b[a].spin=r.first; b[z].spin=r.second;''')
    def row(name,body):replace(src,'solver/row',name,body)
    add(src/'solver/row.rs',Path(__file__).with_name('row.rs').read_text())
    row('new','''unpack(k::p2_axis(k::v(arm[0]),k::v(arm[1]),a.mass.inv_mass,b.mass.inv_mass,
        a.mass.inv_inertia,b.mass.inv_inertia).unwrap())''')
    row('speed','k::unpack(k::p2_speed(&pack(*self),&k::endpoint(a),&k::endpoint(b),k::v(n)).unwrap())')
    row('product','k::unpack(k::p2_product(&pack(*self),k::v(j)).unwrap())')
    row('normal','k::unpack(k::p2_normal(k::v(self.diag),self.off,k::v(rhs),k::v(old),enabled[0],enabled[1],joint).unwrap())')
    row('refresh_contact_axes','''let [[a,b],[c,d]]=anchors;
        let r=k::p2_refresh(k::v(a),k::v(b),k::v(c),k::v(d),k::v(vec2(disc_radius)),
            k::v(pa),k::v(rota),k::v(pz),k::v(rotz),k::v(n),k::v(t),im_sum,iia,iiz,count.try_into().unwrap(),swept,thin,slop,
            start,*touching,closing_gap[0],closing_gap[1],false,0.).unwrap();
        *touching=r.touching;
        (k::unpack(r.gap),k::unpack(r.geom),unpack(r.normal),unpack(r.tangent))''')
    row('capture_point_2d','''let r=k::p2_capture(vn,gap,swept_rest,h,threshold,*approach,*responded,k::IEEE_ZERO).unwrap();
        *closing=r.closing; *approach=r.approach; *responded=r.responded; r.bounce''')
    row('bounce_point_2d','''let state=|v:BodyVel,b:&Body|k::P2BodyVel{v:k::v(v.v),spin:v.spin,..k::endpoint(b)};
        let r=k::p2_bounce(k::v(ba.p),k::v(bz.p),&state(*va,ba),&state(*vz,bz),
            k::v(n),k::v(vec2(arm)),k_diag,rest,approach,geom_gap).unwrap();
        for (dst,v) in [(va,r.pair.a),(vz,r.pair.b)] { dst.v=k::unpack(v.v); dst.spin=v.spin; }
        r.accepted''')
    row('apply','''let mut state=*self;
        state.j=j;
        state.t=t;
        let (ids,pair)=transition(&mut state,b,5,k::P2Config::default(),false).unwrap();
        k::velocities(b,ids,pair);''')
    row('width','k::p2_width(self.count.try_into().unwrap(),self.joint.is_some()).unwrap()')
    row('bears_load','''k::p2_bears_load(self.swept,self.joint.is_some(),self.count.try_into().unwrap(),
        k::v(self.j),k::v(self.geometric_gap),self.depth).unwrap()''')
    row('refresh','let _=transition(self,b,0,k::P2Config{slop,..Default::default()},start);')
    row('capture','let _=transition(self,b,1,k::P2Config{h,threshold,..Default::default()},false);')
    for method,op,config in [('warm',2,'k::P2Config::default()'),('solve_inner',3,'k::settings(c,h,relax)'),
                             ('bounce',4,'k::settings(c,0.,false)')]:
        row(method,f'''let Some((ids,pair))=transition(self,b,{op},{config},false) else {{return}};
        k::velocities(b,ids,pair);''')
    from .phase import span
    add(src/'solver.rs',Path(__file__).with_name('scalar_pass.rs').read_text())
    span(src,'solver','        for &i in &sequence[skip..]', '    }\n    #[cfg(physics_profile)]\n    {\n        total', '''        let _work=scalar_pass(rows,b,sequence,rolls,c,h,relax,skip,1,with_roll);
        #[cfg(test)]
        { *solver_visits+=_work; }
        #[cfg(physics_profile)]
        { total+=_work; }''')
    add(src/'solver.rs',Path(__file__).with_name('batch.rs').read_text())
    add(src/'solver/lanes.rs',Path(__file__).with_name('lane_fields.rs').read_text())
    span(src,'solver','        for g in &groups[skip..]', '    } else {\n        let _work=scalar_pass', """
        #[cfg(not(physics_lanes_check))]
        let _work=batch_pass(groups,packs,rows,b,vels,c,h,relax,skip,1,false);
        #[cfg(physics_lanes_check)]
        let _work={
            let mut work=0;
            for g in &groups[skip..] {
                work+=batch_pass(std::slice::from_ref(g),packs,rows,b,vels,c,h,relax,0,1,false);
                shadow.group(op,g,(packs,aux),rows,vels,poses,|r,b|r.solve_inner(b,c,h,relax));
            }
            work
        };
        #[cfg(test)]
        { *solver_visits+=_work; }
        #[cfg(physics_profile)]
        { total+=_work; }""")
    span(src,'solver','            if wide {\n                for g in groups {\n                    if g.lanes {\n                        visit!(g, rows);\n                        packs[g.pack as usize].warm(vels);',
         '            } else {\n                for &i in sequence {\n                    visit!(rows[i]);\n                    rows[i].warm(b);', """
            if wide {
                #[cfg(not(physics_lanes_check))]
                let _work=batch_pass(groups,packs,rows,b,vels,c,h,false,0,1,true);
                #[cfg(physics_lanes_check)]
                let _work={
                    let mut work=0;
                    for g in groups {
                        work+=batch_pass(std::slice::from_ref(g),packs,rows,b,vels,c,h,false,0,1,true);
                        check!(Warm,g,|r,b|r.warm(b));
                    }
                    work
                };
                #[cfg(test)]
                { self.solver_visits+=_work; }
                tally!(warmed,_work);""")
    # Preserve per-iteration timing and the seed_skip_row profile control.
    # Normal scalar runs keep the entire iteration range inside one call.
    for head,tail,relax,steps,roll in [
        ('0..c.velocity_iterations','            if wide {\n                for (body, vel)', 'false','c.velocity_iterations','c.relaxation_iterations==0'),
        ('1..c.relaxation_iterations','            if episodes {','true','c.relaxation_iterations.saturating_sub(1)','true')]:
        old='            for _iteration in '+head+' {'
        text=(src/'solver.rs').read_text()
        begin=text.index(old)
        section=text[begin:text.index(tail,begin)]
        patch(src,'solver',section,'''            if !cfg!(physics_profile) && !cfg!(physics_lanes_check) {
                let _visits=if wide {
                    batch_pass(groups,packs,rows,b,vels,c,h,'''+relax+',0,'+steps+''',false)
                } else {
                    scalar_pass(rows,b,sequence,rolls,c,h,'''+relax+',0,'+steps+','+roll+''')
                };
                #[cfg(test)]
                { self.solver_visits+=_visits; }
            } else {
'''+section+'            }\n')

    span(src,'solver','        let minimum = &mut self.minimum;', '        profile_end!(sleep,',
         Path(__file__).with_name('sleep.rs').read_text())
