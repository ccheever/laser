from . import replace,patch

def geometry(src):
    replace(src,'broadphase','bounds','''let b=k::p2_bounds(&k::words(points),radius).unwrap();
        Aabb { min:space(k::unpack(b.lo)), max:space(k::unpack(b.hi)) }''')
    replace(src,'broadphase','allows','''let layers=|p:&Self|p.collider.map_or((0,0),|c|(c.on,c.touches));
        let (a,x)=layers(self);
        let (b,y)=layers(q);
        k::p2_allows(a,x,b,y).unwrap()''')
    replace(src,'broadphase','predict','''let b=&self.body;
        let base=self.resting_bound(c.slop);
        let (v,radius)=b.sweep_motion(b.radius);
        let bounds=k::P2Bounds{lo:k::v(xy(base.min)),hi:k::v(xy(base.max))};
        let r=k::p2_predict(bounds,b.awake()||b.wake,b.dynamic(),k::v(g),b.rigid.gravity_scale,
            k::v(vec2(b.force.force)),b.mass.inv_mass,b.force.torque,b.mass.inv_inertia,c.dt,
            k::P2Sweep{v:k::v(v),radius},b.spin).unwrap();
        valid(r.ok,"nonfinite scalar")?;
        Ok(Aabb {min:space(k::unpack(r.bounds.lo)),max:space(k::unpack(r.bounds.hi))})''')
    replace(src,'geometry','moment','''let m=k::p2_moment(&k::words(self.vertices()),self.chain,self.radius,scale).unwrap();
        m.present.then_some(assembly::Moment {area:m.area,centre:k::unpack(m.centre),inertia:m.inertia})''')
    replace(src,'geometry','len','k::p2_parts(self.vertices().len().try_into().unwrap(),self.chain).unwrap() as usize')
    replace(src,'geometry','part','''let v=self.vertices();
        let h=k::p2_part(v.len().try_into().unwrap(),self.chain,i.try_into().unwrap(),
            self.interior_ends[0],self.interior_ends[1]).unwrap();
        let start=h.start as usize;
        Hull {v:&v[start..start+h.size as usize],ghosts:self.chain.then(||[v[i],v[i+3]]),
            exposed:[h.first,h.last],radius:self.radius,axis:self.axis}''')
    replace(src,'geometry','turn','k::p2_turn(&k::words(self.vertices()),k::v(centre)).unwrap()')
    replace(src,'geometry','part_turn','k::p2_turn(&k::words(self.part(i).v),k::v(centre)).unwrap()')
    replace(src,'geometry','closest','k::unpack(k::p2_closest(k::v(p),k::v(a),k::v(b)).unwrap())')
    for expr,origin,rot,v in [('at + rotate(b.rot, v)','at','b.rot','v'),('origin + rotate(b.rot, v)','origin','b.rot','v'),
                              ('xy(local.translation) + rotate(turn, *p)','xy(local.translation)','turn','*p')]:
        patch(src,'geometry',expr,f'k::unpack(k::p2_place(k::v({origin}),k::v({rot}),k::v({v})).unwrap())')
    patch(src,'query_shapes','!matches!(source, ShapeSource::Sealed(reference) if reference.table_kind == 2)',
        '''match source {
            ShapeSource::Sealed(r)=>k::p2_query_allowed(true,r.table_kind.into()).unwrap(),
            _=>k::p2_query_allowed(false,0).unwrap()
        }''')
    patch(src,'query_shapes','point.0.iter().all(|v| v.is_finite())',
        'k::p2_query_finite(k::P2Point{x:point.0[0],y:point.0[1]}).unwrap()')
    replace(src,'query_shapes','query_core','''let points=k::words(self.v);
        let mut vertices=Vec::with_capacity(self.v.len());
        let mut at=0;
        loop {
            let r=k::p2_query_vertex(&points,at,k::v(xy(origin)),k::v(rot)).unwrap();
            if !r.present {break}
            vertices.push(Point([r.point.x,r.point.y,0.]));
            at=r.next;
        }
        Convex::planar(vertices,self.radius.into())''')

def contacts(src):
    from overlay import add
    from pathlib import Path
    add(src/'geometry.rs',Path('oracle/adapter/hull.rs').read_text())
    replace(src,'geometry','covers',
        'k::p2_cover(&k::words(self.v),&k::words(other.v),other.radius).unwrap()')
    replace(src,'geometry','separating_axis',
        'k::unpack(k::p2_separating_axis(&k::words(self.v),&k::words(other.v),self.radius,other.radius,k::v(first)).unwrap())')
    replace(src,'geometry','support',
        'k::p2_support(&k::words(self.v),k::v(n)).unwrap() as usize')
    for name in ['patch','sweep_patch']:
        replace(src,'geometry',name,f'''unpack_patch(k::p2_{name}(&k::words(a.v),&k::words(b.v),
            &descriptor(a),&descriptor(b),k::v(last)).unwrap())''')
    replace(src,'geometry','obstacle','''let (s,o)=if end==0 {(a,b)}else{(b,a)};
        unpack_patch(k::p2_obstacle(&k::words(s.v),&k::words(o.v),&descriptor(s),&descriptor(o),
            k::v(last),end!=0,swept).unwrap())''')
