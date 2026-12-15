fn hex(bytes:&[u8])->String {
    let mut dst=vec![0;bytes.len()*2];
    let n=crate::dt_ffi::dt_lower_hex(bytes,&mut dst).unwrap();
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}
