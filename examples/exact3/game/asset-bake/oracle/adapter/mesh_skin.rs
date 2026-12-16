    let mut state=[0u32;8];
    let mut mesh_skin=vec![];
    let mut indices=vec![0;origin.len()];
    loop{
        let code=ab_bridge::ab_mesh_skins(t,text,&origin,starts.len()as u32-1,&mut state,&mut mesh_skin,&mut indices).unwrap();
        let [n,source,mesh,skin,..]=state;
        match code{
            0=>break,
            254=>mesh_skin.resize(n as usize,0),
            1=>return Err(model_fault("expected an array")),
            2=>return Err(model_fault("expected a bounded unsigned integer")),
            3=>return Err(no("A-model-mesh",&format!("nodes[{source}].mesh[{mesh}]"),"missing mesh")),
            4=>return Err(no("A-model-skin",&format!("nodes[{source}].skin[{skin}]"),"missing skin")),
            5=>return Err(no("A-model-skin-conflict",&format!("meshes[{mesh}] nodes[{source}]"),"one mesh names different skins")),
            _=>unreachable!(),
        }
    }
    let (mut baked,part_nodes)=geometry(json,bin,path,true).map_err(model_fault)?;
    let (mut bindings,mut weights)=(Vec::new(),Vec::new());
    loop{
        let code=ab_bridge::ab_mesh_bindings(t,text,bin,&baked.record,&mesh_skin,&indices,&starts,&refs,&part_nodes,
            &mut state,&mut bindings,&mut weights).unwrap();
        let [nw,nb,mesh,primitive,index,v,j,_]=state;
        let context=format!("meshes[{mesh}].primitives[{primitive}]");
        let location=format!("{context}.vertices[{v}]");
        let msg=crate::gltf_document::MESSAGES;
        match code{
            0=>{weights.truncate(nw as usize);break;}
            254=>{weights.resize(nw as usize,0);bindings.resize(nb as usize,0);}
            1=>return Err(model_fault("invalid geometry")),
            2=>return Err(model_fault("expected an array")),
            3=>return Err(no("A-model-influences",&context,"joint attributes require a skin on the mesh node")),
            4=>return Err(no("A-model-influences",&context,"expected a bounded unsigned integer")),
            5=>return Err(model_fault("missing part")),
            6=>return Err(model_fault("part order differs from node order")),
            201=>return Err(no("A-model-influences",&context,"use matching VEC4 joint and weight accessors")),
            202=>return Err(no("A-model-joint",&format!("{location}.JOINTS_0[{j}]"),"joint index is past its skin")),
            203=>return Err(no("A-model-weights",&location,"weights must be finite, nonnegative and have a positive sum")),
            c if c>=400=>return Err(no("A-model-weights",&location,msg[(c-400)as usize])),
            c if c>=300=>return Err(no("A-model-joint",&location,msg[(c-300)as usize])),
            c=>return Err(no("A-model-influences",&format!("{context} accessors[{index}]"),msg[(c-100)as usize])),
        }
    }
