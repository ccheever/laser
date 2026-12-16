pub fn digest(bytes: &[u8]) -> String {
    let mut dst=[0;64];
    assert_eq!(crate::fs_ffi::cli_digest(bytes,&mut dst).unwrap(),64);
    String::from_utf8(dst.to_vec()).unwrap()
}

fn protocol() -> String {
    let mut dst=[0;16];
    let n=crate::fs_ffi::cli_fs_protocol(&mut dst).unwrap();
    String::from_utf8(dst[..n as usize].to_vec()).unwrap()
}
