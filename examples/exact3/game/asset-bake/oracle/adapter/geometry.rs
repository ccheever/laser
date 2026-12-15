fn model_error(code:u32)->&'static str{
    if code>=100{crate::gltf_document::MESSAGES[(code-100)as usize]}else{MODEL_ERRORS[code as usize]}
}

pub(crate) fn geometry(json:&Json,bin:&[u8],path:&str,animated:bool)->Result<(BakedModel,Vec<u32>)>{
    let Json::Document(_,t,text)=json else{unreachable!()};
    let (materials,table,names,pictures)=material_rows(json,path)?;
    let mut s=[0;4];
    let (mut offsets,mut desc)=(Vec::new(),Vec::new());
    loop{
        match ab_bridge::ab_meshes(t,text,bin,animated,&materials,&mut s,&mut offsets,&mut desc).unwrap(){
            0=>break,
            252=>{offsets.resize(s[0]as usize,0);desc.resize(s[1]as usize,0);}
            c=>return Err(model_error(c)),
        }
    }
    let rows=node_rows(json,animated)?;
    let c=ab_bridge::ab_geometry_size(&rows,&offsets,&desc,animated,(materials.len()/23)as u32,pictures.len()as u32,&mut s).unwrap();
    if c!=0{return Err(model_error(c));}
    let mut groups=vec![0;s[2]as usize*8];
    let count=ab_bridge::ab_groups(&rows,&offsets,&desc,animated,&mut groups).unwrap()as usize;
    let mut vertices=vec![0;s[0]as usize];
    let mut indices=vec![0;s[1]as usize];
    let c=ab_bridge::ab_vertices(&rows,&offsets,&desc,bin,animated,&mut groups,&mut vertices,&mut indices).unwrap();
    if c!=0{return Err(model_error(c));}
    let mut parts=vec![0;count*11];
    let mut bindings=vec![0;count];
    assert_eq!(ab_bridge::ab_parts(&groups,&vertices,&mut parts,&mut bindings).unwrap()as usize,count);
    let mut mats=vec![0;materials.len()];
    let mut packed=vec![0;s[3]as usize*20];
    let mut handles=vec![0;pictures.len()];
    ab_bridge::ab_model_tables(&materials,&rows,&table,&names,&mut mats,&mut packed,&mut handles).unwrap();
    let mut record=Vec::new();
    loop {
        let c=ab_bridge::ga_write_model(&vertices,&indices,&parts,&mats,&packed,&handles,&mut record,&mut s).unwrap();
        if c!=0{return Err(model_error(42));}
        if !record.is_empty(){break}
        record.resize(s[0]as usize,0);
    }
    Ok((BakedModel{record,pictures,clips:Vec::new()},bindings))
}
