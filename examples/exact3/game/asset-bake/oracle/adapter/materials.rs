const MODEL_ERRORS:&[&str]=&[
    "", "truncated URI escape","invalid URI escape","invalid picture URI",
    "picture URI must be a relative PNG path","picture URI escapes assets",
    "picture is not a PNG; export a PNG beside the model","expected an array","wrong vector length",
    "expected a finite float","index past its array","expected a bounded unsigned integer",
    "invalid sampler addressing","export sampler magFilter LINEAR (9729) and minFilter LINEAR_MIPMAP_LINEAR (9987)",
    "only TEXCOORD_0 is supported; export that coordinate set","expected text","invalid alpha mode",
    "expected a boolean","too many materials","model has no material or primitive",
    "too many nodes","node index past nodes","node has a cycle or more than one parent",
    "rigid nodes cannot name a skin or morph weights","node mixes matrix and TRS",
    "node matrix is not affine","node quaternion is not unit length","node edges exceed a tree",
    "expected glTF 2.0","required extensions are unsupported",
    "export triangles without morph targets","export rigid geometry without joint or weight attributes",
    "POSITION and NORMAL must be matching float VEC3 accessors","invalid colour or texture coordinate accessor",
    "material index past materials","material names TEXCOORD_0 but its mesh lacks it",
    "indices must be unsigned triangle indices","index past its vertices","node names a missing mesh",
    "flattened model exceeds 128 MiB or has no geometry","singular node transform",
    "degenerate or non-finite transformed vertex","flattened record violates its limits",
];

fn materials(json:&Json,path:&str)->Result<(Vec<Material>,Vec<PictureSource>)>{
    let (rows,_,_,pictures)=material_rows(json,path)?;
    let materials=rows.chunks_exact(23).map(|r|Material{
        base:std::array::from_fn(|i|f32::from_bits(r[i])),
        emissive:std::array::from_fn(|i|f32::from_bits(r[4+i])),
        metallic:f32::from_bits(r[7]),roughness:f32::from_bits(r[8]),cutoff:f32::from_bits(r[9]),
        flags:r[10],normal_scale:f32::from_bits(r[11]),occlusion_strength:f32::from_bits(r[12]),
        pictures:std::array::from_fn(|i|[r[13+2*i],r[14+2*i]]),
    }).collect();
    Ok((materials,pictures))
}

fn material_rows(json:&Json,path:&str)->Result<(Vec<u32>,Vec<u32>,Vec<u8>,Vec<PictureSource>)>{
    let Json::Document(_,t,text)=json else{unreachable!()};
    let mut s=[0;4];
    let mut rows=Vec::new();
    let mut table=Vec::new();
    let mut names=Vec::new();
    let mut decoded=vec![0;text.len()];
    loop{
        match ab_bridge::ab_materials(t,text,path.as_bytes(),&mut s,&mut rows,&mut table,&mut names,&mut decoded).unwrap(){
            0=>break,
            252=>{rows.resize(s[0]as usize*23,0);table.resize(s[0]as usize*15,0);}
            253=>names.resize((s[3]as usize).max(names.len()*2),0),
            254=>return Err("picture paths exceed portable address range"),
            c=>return Err(MODEL_ERRORS[c as usize]),
        }
    }
    let pictures=table[..s[1]as usize*3].chunks_exact(3).map(|r|PictureSource{
        path:String::from_utf8(names[r[0]as usize..r[1]as usize].to_vec()).unwrap(),srgb:r[2]!=0,
    }).collect();
    table.truncate(s[1]as usize*3);
    Ok((rows,table,names,pictures))
}
