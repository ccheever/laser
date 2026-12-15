fn preflight(json:&Json)->Result<()>{
    let Json::Document(_,t,text)=json else{unreachable!()};
    let mut state=[0;2];
    let code=ab_bridge::ab_motion_preflight(t,text,&mut state).unwrap();
    let [m,p]=state;
    let prim=||format!("meshes[{m}].primitives[{p}]");
    match code{
        0=>Ok(()),
        1=>Err(model_fault("expected an array")),
        2=>Err(no("A-model-morph",&format!("meshes[{m}]"),"morph targets are unsupported")),
        3=>Err(no("A-model-morph",&prim(),"morph targets are unsupported")),
        4=>Err(no("A-model-influences",&prim(),"at most four influences per vertex")),
        5=>Err(no("A-model-morph",&format!("nodes[{m}]"),"morph weights are unsupported")),
        _=>unreachable!(),
    }
}
