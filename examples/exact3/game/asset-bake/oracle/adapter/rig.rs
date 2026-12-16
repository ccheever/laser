    let Json(t,text)=json;
    let hierarchy=crate::gltf::node_rows(json,true).map_err(model_fault)?;
    let n=hierarchy.len()/37;
    let (mut parents,mut origin,mut rest)=(vec![0;n],vec![0;n],vec![0;5*n]);
    let (mut rows,mut names,mut info)=(vec![0;13*n],vec![0;text.len()],[0;2]);
    let code=ab_bridge::ab_rig(t,text,&hierarchy,&mut parents,&mut origin,&mut rest,&mut rows,&mut names,&mut info).unwrap();
    drop(hierarchy);
    if code!=0{
        let why=match code{
            1=>"export a singular matrix as TRS",
            2=>"node matrix has shear; export a TRS hierarchy",
            8=>"wrong vector length",
            9=>"expected a finite float",
            253=>"does not fit in memory",
            _=>"expected an array",
        };
        return Err(no("A-model-pose",&format!("nodes[{}]",info[1]),why));
    }
    names.truncate(info[0]as usize);
