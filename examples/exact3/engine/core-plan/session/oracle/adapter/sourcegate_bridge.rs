    let feed=|phase,flags,text:&[u8]| port::native::ffi::cp_session_sourcegate_step(
        DATA,SELECT,p.resources.len() as u32,p.fetches.len() as u32,phase,flags,text,
    ).unwrap();
    let mut source_flags=feed(0,0,&[]);
    for key in used.keys() {
        source_flags=feed(1,source_flags,key.as_bytes());
    }
    for view in p.views.iter() {
        if source_flags&1!=0 {break;}
        source_flags=feed(2,source_flags,p.str(view.package).as_bytes());
    }
    assert!(source_flags<16);
    let failure_readers = if source_flags&2!=0 {
