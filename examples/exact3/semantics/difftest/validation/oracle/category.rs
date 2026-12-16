fn category(line:&str)->String {
    if line.len()>65536 {return category_parts(line,65536)}
    let mut dst=vec![0;5*line.len()+8];
    let n=crate::dt_ffi::dt_lower_category(line.as_bytes(),&mut dst).unwrap();
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}

fn category_parts(line:&str,width:usize)->String {
    let mut job=[0;8];
    let mut output=Vec::new();
    let mut dst=vec![0;5*line.len().min(width)+8];
    for _ in 0..2 {
        let mut bytes=line.as_bytes();
        loop {
            let (s,rest)=bytes.split_at(width.min(bytes.len()));
            let n=crate::dt_ffi::dt_lower_part(s,rest.is_empty(),&mut job,&mut dst).unwrap();
            output.extend_from_slice(&dst[..n as usize]);
            if rest.is_empty(){break}
            bytes=rest;
        }
    }
    String::from_utf8(output).unwrap()
}
