    let text = file.1.get(v.span.0..v.span.1);
    let raw=text.unwrap_or_default().as_bytes();
    let mut buf=vec![0;(raw.len()+8).max(2*checked.bytes.len())];
    let n=st_k::st_canonical(&checked.bytes,raw,ctx.faults.is_empty(),&mut buf).unwrap();
    buf.truncate(usize::try_from(n).unwrap());
    let canonical=String::from_utf8(buf).unwrap();
    let (p,f,text)=(q(path),q(&file.0),opt(text));
    let field=&path[st_k::st_field_start(path.as_bytes()).unwrap() as usize..];
