fn literal(s:&str)->String {
    gallery_string(|dst|cli_k::gallery::cli_gallery_literal(s.as_bytes(),dst).unwrap())
}

fn line_of(message:&str)->String {
    let n=cli_k::gallery::cli_gallery_line(message.as_bytes()).unwrap();
    message[..n as usize].to_owned()
}

fn unique(want:&str,taken:&mut HashSet<String>)->String {
    let mut names=Vec::new();
    let mut ends=Vec::new();
    for key in taken.iter() {
        names.extend_from_slice(key.as_bytes());
        ends.push(names.len().try_into().unwrap());
    }
    let name=gallery_string(|dst|cli_k::gallery::cli_gallery_unique(want.as_bytes(),&names,&ends,dst).unwrap());
    taken.insert(name.clone());
    name
}

fn gallery_string(mut call:impl FnMut(&mut [u8])->i64)->String {
    let mut buf=vec![0;128];
    loop {
        let n=call(&mut buf);
        if n==-1 && buf.len()<u32::MAX as usize {
            buf.resize(buf.len().saturating_mul(2).min(u32::MAX as usize),0);
            continue;
        }
        buf.truncate(n.try_into().unwrap());
        return String::from_utf8(buf).unwrap();
    }
}
