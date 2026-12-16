fn display_only(c:&Component,ct:&contract_types::ComponentTypes,classes:bool)->bool{
    let mut text=Vec::new();
    let mut rows=Vec::new();
    let facts=checked_values(ct.props.iter().chain(&ct.derives)).0;
    for (i,[_,flags]) in facts.into_iter().enumerate() {
        if i<ct.props.len() && flags&6!=0 {rows.extend([2,0,0,0]);}
        rows.extend([1,flags&1,0,0]);
    }
    view_events(c,&mut text,&mut rows);
    let answer=cl_ffi::ffi::cl_components_frames(&text,&rows,classes,false).unwrap();
    assert_ne!(answer,u32::MAX);
    answer!=0
}
