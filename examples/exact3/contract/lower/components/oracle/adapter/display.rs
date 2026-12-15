fn display_only(c:&Component,classes:bool)->bool{
    let mut text=Vec::new();
    let mut rows=Vec::new();
    view_events(c,&mut text,&mut rows);
    let answer=cl_ffi::ffi::cl_components_frames(&text,&rows,classes,false).unwrap();
    assert_ne!(answer,u32::MAX);
    answer!=0
}
