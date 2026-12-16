        let [ax,bx]=[0,1].map(|j|{
            let index=ids[j];
            let f=flight[index];
            let m=[a,z][j];
            let v=[va,vz][j];
            let motion=ks::P3PlaneMotion{origin:body::kv(m.origin()),centre:body::kv(vec3(m.mass.local_centre)),
                offset:body::kv(m.centre_offset()),linear:body::kv(v),rate:rates[j].length(),
                reach:[ra,rz][j],swept:m.rigid.ccd_mode & !NO_SLEEP == CcdMode::SWEPT};
            let root=f.carrier.map_or(index,|p|p.0);
            let parent=b[root];
            let wide::Point([x,y,z])=f.carrier.map_or(wide::Point([0.;3]),|p|p.1.offset);
            let straight=ks::PcStraight{origin:body::kv(parent.origin()),p:body::kv(parent.p),
                offset:body::kv(parent.centre_offset()),clamped:flight[root].clamped,
                swept:parent.rigid.ccd_mode & !NO_SLEEP == CcdMode::SWEPT,target:parent.target.is_some(),
                velocity:body::kv(v),start:motion.origin,carried:f.carrier.is_some(),carry:ks::PcPoint{x,y,z},at:flight[root].at};
            ks::P3AxisBody{motion,straight,rotating_anchor:f.carrier.is_some_and(|p|!p.1.translating),spin:body::kv(rates[j]),at:f.at}
        });
        let axis_input=ks::P3AxisInput{prescribed,roots:prescribed_roots,contact,budget,slop,allowance,inscribed,turning,
            clock,elapsed:time,remain,dt:config.dt};
        let reserve=|n:V,rest:f32|ks::p3_reserve(&ax.motion,&bx.motion,body::kv(n),config.dt,rest,prescribed).unwrap();
        let grant=|n:V,sigma:f32,eps:f32,share:f32,region:bool|{
            let exact=if region{sigma}else{plane(n)};
            let g=ks::p3_axis_grant(&axis_input,&ax,&bx,body::kv(n),sigma,exact,snap(n),eps,share,closing(n,region),region).unwrap();
            g.present.then_some(g.t)
        };
