    let at=[span.source_id,span.line,span.col,span.end_col,u32::MAX];
    let mut row=[0;9];
    let mut bytes=vec![0;data.len()];
    let origin=cl_ffi::cl_attrs_message(data,0,&at,&mut row,&mut bytes).unwrap();
    assert_eq!(origin,0);
    assert_eq!(row[4..],at);
    let slice=|from:u32,to:u32|std::str::from_utf8(&bytes[from as usize..to as usize]).unwrap();
    let id=slice(row[0],row[1]);
    let message=slice(row[2],row[3]);
