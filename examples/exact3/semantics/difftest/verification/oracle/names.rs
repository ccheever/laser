fn names(values:&[String])->String {
    let (text,ends)=crate::script::dt_lines(values);
    let mut buf=vec![0;4+text.len()+2*ends.len()];
    let n=crate::dt_ffi::dt_receipt_names(&text,&ends,&mut buf).unwrap();
    buf.truncate(n as usize);
    String::from_utf8(buf).unwrap()
}
