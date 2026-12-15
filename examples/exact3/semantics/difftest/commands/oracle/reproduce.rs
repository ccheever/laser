    let mut bytes=vec![0;name.len()+32];
    let n=crate::dt_ffi::dt_quick_reproduce(name.as_bytes(),&mut bytes).unwrap();
    bytes.truncate(n as usize);
    String::from_utf8(bytes).unwrap()
