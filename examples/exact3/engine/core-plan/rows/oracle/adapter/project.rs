fn cd_projection(p:&Plan) -> (Vec<u32>,Vec<u8>,Vec<u32>,Vec<u32>,Vec<u32>,Vec<u32>){
    let mut rows=Vec::new();
    let mut code=Vec::new();
    for r in &p.derives {
        let bytes=p.code(r.body);
        rows.extend([u32::try_from(code.len()).unwrap(),u32::try_from(bytes.len()).unwrap(),r.owner.map_or(u32::MAX,|x|x.0),u32::from(r.unsettled),r.ty.0]);
        code.extend_from_slice(bytes);
    }
    let pages=p.resource_pages.iter().map(|r|r.resource.0).collect();
    let mut resources=Vec::new();
    for r in &p.resources { resources.extend([r.ty.0,r.args.start,r.args.len,0,0]); }
    let mut types=Vec::new();
    for ty in &p.types {types.extend([u32::try_from(ty.kind as usize).unwrap(),ty.elem.map_or(u32::MAX,|v|v.0),ty.fields.start,ty.fields.len]);}
    let fields=p.fields.iter().map(|f|f.ty.0).collect();
    (rows,code,pages,resources,types,fields)
}
