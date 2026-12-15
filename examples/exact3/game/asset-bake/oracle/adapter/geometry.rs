fn model_error(code:u32)->&'static str{
    if code>=100{crate::gltf_document::MESSAGES[(code-100)as usize]}else{MODEL_ERRORS[code as usize]}
}

pub(crate) fn geometry(json:&Json,bin:&[u8],path:&str,animated:bool)->Result<(BakedModel,Vec<u32>)>{
    let Json(t,text)=json;
    let (materials,table,names,pictures)=material_rows(json,path)?;
    let mut s=[0;9];
    let (mut offsets,mut desc,mut pos,mut stack,mut rows)=(vec![],vec![],vec![],vec![],vec![]);
    loop{
        match ab_bridge::ab_model_open(t,text,bin,animated,&materials,pictures.len()as u32,
            &mut s,&mut offsets,&mut desc,&mut pos,&mut stack,&mut rows).unwrap(){
            0=>break,
            252=>{offsets.resize(s[0]as usize,0);desc.resize(s[1]as usize,0);}
            253=>{pos.resize(s[0]as usize,0);stack.resize(s[2]as usize*2,0);rows.resize(s[0]as usize*37,0);}
            c=>return Err(model_error(c)),
        }
    }
    let (mut groups,mut vertices,mut indices,mut parts,mut bindings)=(vec![],vec![],vec![],vec![],vec![]);
    let (mut mats,mut packed,mut handles,mut record)=(vec![],vec![],vec![],vec![]);
    loop{
        match ab_bridge::ab_model_emit(&rows,&offsets,&desc,bin,animated,&materials,&table,&names,&mut s,
            &mut groups,&mut vertices,&mut indices,&mut parts,&mut bindings,&mut mats,&mut packed,
            &mut handles,&mut record).unwrap(){
            0=>return Ok((BakedModel{record,pictures,clips:Vec::new()},bindings)),
            254=>{
                groups.resize(s[2]as usize*8,0);
                vertices.resize(s[0]as usize,0);
                indices.resize(s[1]as usize,0);
                mats.resize(materials.len(),0);
                packed.resize(s[3]as usize*20,0);
                handles.resize(pictures.len(),0);
            }
            253=>{parts.resize(s[7]as usize*11,0);bindings.resize(s[7]as usize,0);}
            252=>record.resize(s[8]as usize,0),
            c=>return Err(model_error(c)),
        }
    }
}
