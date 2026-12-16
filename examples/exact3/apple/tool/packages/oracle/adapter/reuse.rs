    let mut s=u32::try_from(args.len()).unwrap().to_le_bytes().to_vec();
    let path=artifact(out,2);
    let raw=out.as_os_str().as_encoded_bytes();
    s.extend(u32::try_from(raw.len()).unwrap().to_le_bytes());
    s.extend_from_slice(raw);
    for dir in [api.as_path(),path.as_path()] {
        super::bridge::field(&mut s,&dir.display().to_string());
    }
    for arg in args {super::bridge::field(&mut s,arg);}
    for src in sources {super::bridge::field(&mut s,&src.display().to_string());}
    let bytes=super::bridge::write(|dst|
        super::bridge::ffi::at_host_object(0,&s,dst));
    let mut command=super::bridge::strings(&bytes);
    if !super::bridge::ffi::at_packages_cached(&bytes).unwrap() {
