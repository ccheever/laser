pub(crate) fn cast_shape(w:&World,source:ShapeSource,pose:Pose)->Result<Convex,StepError>{
    let pose=rigid_pose(pose)?;
    let shape=BodyShape{pose,..BodyShape::new(source)};
    let reference=shape.rows().1;
    valid(kg::p3_cast_shape(reference.is_some(),reference.map_or(0,|r|r.table_kind)).unwrap(),"convex query shape")?;
    let geometry=authored::shape_geometry(w,shape,Motion::Dynamic)?;
    geometry.query_checked(pose,true)
}

pub(crate) fn query_leaves(index:&Derived,_:&World,bounds:Aabb,visit:impl FnMut(u32)){
    index.tree.query(bounds,visit)
}

pub(crate) fn query_parts(p:&Proxy,bounds:Aabb,mut visit:impl FnMut(Convex)){
    let g=&p.parts;
    let area=kg::P3Box{lo:kv(bounds.min),hi:kv(bounds.max)};
    let mut start=0;
    loop {
        let part=kg::p3_query_parts(&k_frame(g),k_store(g),&k_pose(p.body.pose),&area,start).unwrap();
        match part.mode {
            0=>return,
            1=>visit(g.query_core(p.body.pose)),
            2=>visit(Convex::spatial([part.a,part.b,part.c].map(point).into(),
                [vec![0,1,2]],vec![[0,1],[1,2],[2,0]],false)),
            _=>unreachable!(),
        }
        start=part.next;
    }
}
