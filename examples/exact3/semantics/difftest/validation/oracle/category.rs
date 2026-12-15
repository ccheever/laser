fn category(line:&str)->String {
    let mut dst=vec![0;line.len()*5+8];
    let n=crate::dt_ffi::dt_lower_category(line.as_bytes(),&mut dst).unwrap();
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}
