fn import_metadata(src:&str)->Option<(Option<String>,Option<String>,bool)> {
    let mut fields=[0u32;5];
    let mut buf=vec![0;src.len()];
    let n=cli_k::metadata::cli_import_metadata(src.as_bytes(),&mut buf,&mut fields).unwrap();
    if n == -2 {return None}
    buf.truncate(usize::try_from(n).unwrap());
    let get=|i:usize|{
        (fields[i]!=u32::MAX).then(||{
            let start=fields[i] as usize;
            String::from_utf8(buf[start..start+fields[i+1] as usize].to_vec()).unwrap()
        })
    };
    Some((get(0),get(2),fields[4]!=0))
}
