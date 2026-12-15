fn readable(line:&str)->String{
    let mut buf=vec![0;2*line.len()];
    let n=crate::dt_ffi::dt_verify_readable(line.as_bytes(),&mut buf).unwrap();
    buf.truncate(n as usize);
    assert_eq!(buf.len() as u64,n);
    String::from_utf8(buf).unwrap()
}
