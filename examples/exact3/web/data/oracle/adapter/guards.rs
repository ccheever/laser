fn mark(b:&mut PlanBuilder,selected:&[bool])->Vec<(usize,exact_plan::Code)> {
    let plan=b.plan();
    let mut data=Vec::new();
    let mut span=|s:&[u8]| {
        let row=[data.len() as u32,s.len() as u32];
        data.extend_from_slice(s);
        row
    };
    let mut derives=Vec::new();
    for d in &plan.derives {
        derives.extend(span(plan.str(d.name).as_bytes()));
        derives.extend(span(plan.code(d.body)));
    }
    let mut resources=Vec::new();
    for row in &plan.resources {resources.extend(span(plan.bytes(row.initial)))}
    let mut regions=Vec::new();
    for row in &plan.regions {
        regions.push(u32::from(row.kind==exact_plan::RegionKind::When));
        regions.extend(span(plan.code(row.subject)));
    }
    let mut out=vec![0;regions.len()];
    let flags:Vec<_>=selected.iter().map(|b|u8::from(*b)).collect();
    let n=k::web_baked_mark(&data,&derives,&resources,&regions,&flags,&mut out).unwrap();
    assert!(n>=0);
    let mut codes=[None,None];
    out[..n as usize*3].chunks_exact(3).map(|row|{
        let code=codes[row[1] as usize].get_or_insert_with(||{
            let mut buf=[0;64];
            let len=k::web_baked_guard(row[1],row[2],&mut buf).unwrap() as usize;
            let name=std::str::from_utf8(&buf[..len-9]).unwrap();
            let ty=b.primitive(TypeKind::Bool);
            let body=b.constant(&Value::Bool(buf[len-8]!=0));
            let id=b.derive(name,ty,body);
            assert_eq!(id.0,row[2]);
            let mut asm=Asm::new();
            asm.load_derive(id);
            b.code(asm)
        });
        (row[0] as usize,*code)
    }).collect()
}
