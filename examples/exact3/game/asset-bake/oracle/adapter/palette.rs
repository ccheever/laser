    let Json::Document(_,t,text)=json else{unreachable!()};
    let parents=rig.iter().map(|n|n.parent).collect::<Vec<_>>();
    let origin=rig.iter().map(|n|n.source).collect::<Vec<_>>();
    let mut state=[0;6];
    let (mut starts,mut refs,mut palette)=(vec![],vec![],vec![]);
    loop{
        let c=ab_bridge::ab_palette(t,text,bin,&origin,&parents,&mut state,&mut starts,&mut refs,&mut palette).unwrap();
        let [_,_,s,j,index,_]=state;
        let context=format!("skins[{s}]");
        let joint=format!("{context}.joints[{j}]");
        let at=format!("{joint} nodes[{index}]");
        let msg=crate::gltf_document::MESSAGES;
        match c{
            0=>break,
            254=>{starts.resize(state[1]as usize,0);refs.resize(state[5]as usize,0);palette.resize(state[5].min(256)as usize*14,0);}
            1=>return Err(no("A-model-skin",&context,"expected an array")),
            2=>return Err(no("A-model-joint-limit",&context,"a skin needs 1 to 256 joints")),
            3=>return Err(model_fault("expected a bounded unsigned integer")),
            4=>return Err(no("A-model-bind",&context,"inverse binds must contain at least one float MAT4 per joint")),
            5=>return Err(no("A-model-joint",&at,"joint is outside the selected model")),
            6=>return Err(no("A-model-joint",&joint,"duplicate joint")),
            7=>return Err(no("A-model-bind",&context,"inverse bind is not affine")),
            8=>return Err(no("A-model-joint-limit",&at,"the model exceeds 256 distinct node and inverse bind pairs")),
            9=>return Err(model_fault("expected an array")),
            c if c>=200=>return Err(no("A-model-bind",&joint,msg[(c-200)as usize])),
            c=>return Err(no("A-model-bind",&format!("{context}.inverseBindMatrices accessors[{index}]"),msg[(c-100)as usize])),
        }
    }
    palette.truncate(state[0]as usize*14);
