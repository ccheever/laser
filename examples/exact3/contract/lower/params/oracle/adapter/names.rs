pub fn token_name(identity: &str, param: &str) -> String {
    let mut dst=vec![0;identity.len()+param.len()+17];
    let len=cl_ffi::cl_params_token_name(identity.as_bytes(),param.as_bytes(),&mut dst).unwrap();
    String::from_utf8(dst[..len as usize].to_vec()).unwrap()
}
pub fn full_name(identity: &str, param: &str) -> String {
    let mut dst=vec![0;identity.len()+param.len()+1];
    let len=cl_ffi::cl_params_full_name(identity.as_bytes(),param.as_bytes(),&mut dst).unwrap();
    String::from_utf8(dst[..len as usize].to_vec()).unwrap()
}
