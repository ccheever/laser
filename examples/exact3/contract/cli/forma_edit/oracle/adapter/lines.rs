pub(crate) fn depth(text:&str)->usize{
    crate::fe::cli_depth(text.as_bytes()).unwrap().try_into().unwrap()
}
pub(crate) fn inverse(before:&str,after:&str)->Op{
    let mut m=[0;6];
    assert_eq!(crate::fe::cli_inverse(before.as_bytes(),after.as_bytes(),&mut m),Ok(6));
    let lines=before[m[3] as usize..m[4] as usize].split('\n').take(m[2] as usize).map(str::to_owned).collect();
    Op::Restore{line:m[0],remove:m[1],lines,newline:m[5]!=0}
}
pub(crate) fn restore(text:&str,op:&Op)->Result<String,String>{
    let Op::Restore{line,remove,lines,newline}=op else{return Err("an inverse is the restores an edit returned".into())};
    let put=lines.join("\n");
    let mut dst=vec![0;text.len()+put.len()+2];
    let n=crate::fe::cli_restore(text.as_bytes(),put.as_bytes(),*line,*remove,lines.len().try_into().unwrap(),*newline as u32,&mut dst).unwrap();
    if n == -4 {return Err("a restore names lines the file does not have".into())}
    dst.truncate(n.try_into().unwrap());
    Ok(String::from_utf8(dst).unwrap())
}
fn file_diff(path:&str,a:&str,b:&str)->String{
    // Path bytes are opaque to diff layout. For an oversized repeated
    // field borrow a single marker, then expand just the two header slots.
    // NULs in the body or the original path remain untouched.
    if path.len()>65536 {
        let bytes=crate::fe_packet::write(a.len()+b.len(),|dst|crate::fe::cli_file_diff(b"\0",a.as_bytes(),b.as_bytes(),dst));
        let mut parts=bytes.splitn(3,|c|*c==0);
        let mut result=Vec::new();
        for _ in 0..2{
            result.extend_from_slice(parts.next().unwrap());
            result.extend_from_slice(path.as_bytes());
        }
        result.extend_from_slice(parts.next().unwrap());
        return String::from_utf8(result).unwrap()
    }
    let bytes=crate::fe_packet::write(a.len()+b.len(),|dst|crate::fe::cli_file_diff(path.as_bytes(),a.as_bytes(),b.as_bytes(),dst));
    String::from_utf8(bytes).unwrap()
}
