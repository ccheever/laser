    use std::os::unix::ffi::OsStrExt;
    let cargo=std::env::var_os("CARGO_HOME");
    let home=std::env::var_os("HOME");
    let a=cargo.as_deref().unwrap_or_default().as_bytes();
    let b=home.as_deref().unwrap_or_default().as_bytes();
    let dir=root.as_os_str().as_bytes();
    let mut buf=vec![0;dir.len()+a.len()+b.len()+8];
    let n=k::ffi::lo_process_home(dir,a,b,cargo.is_some(),home.is_some(),&mut buf).unwrap();
    configuration_digest(root,(n!=0).then(||Path::new(std::ffi::OsStr::from_bytes(&buf[..n as usize-1]))))
