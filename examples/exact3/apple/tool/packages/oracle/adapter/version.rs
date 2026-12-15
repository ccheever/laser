fn version(text:&str)->Result<[u32;3],String>{
    let mut v=[0;3];
    super::bridge::ffi::at_packages_version(text.as_bytes(),&mut v).unwrap()
        .then_some(v).ok_or_else(||format!("invalid minimum OS version {text:?}"))
}
