    let mut desc=vec![0;header.len()+6];
    let size=match st_k::st_header(header,&mut desc).unwrap(){
        -1=>return Err(bad()),
        -2=>return Err(("request","a request exceeds 64 MiB: split its files".into())),
        n=>usize::try_from(n).unwrap(),
    };
    desc.truncate(size);
    let total=desc[2] as usize;
    let mut bytes=vec![0;total];
    input.read_exact(&mut bytes).map_err(|_|("frame","the counted payload ended early: send every byte and restart the checker".to_owned()))?;
    for i in 0..3{
        let mut b=[0u8];
        let received=if input.read_exact(&mut b).is_err(){256}else{u32::from(b[0])};
        if !st_k::st_end_mark(i,received).unwrap(){
            return Err(("frame","the frame end mark does not follow its counted bytes: correct the counts and restart the checker".into()));
        }
    }
    let invalid=st_k::st_payload(&bytes,&desc).unwrap();
    if invalid!=-1{
        return Err(("request",format!("invalid UTF-8 at payload byte {invalid}: encode the text as UTF-8")));
    }
    let mut start=0;
    let mut texts=desc[3..].iter().map(|&end|{
        let part=std::str::from_utf8(&bytes[start..end as usize]).unwrap().to_owned();
        start=end as usize;
        part
    });
    let description=texts.next().unwrap();
    let path=texts.next().unwrap();
    let value=texts.next().unwrap();
    let mut files=vec![];
    while let Some(name)=texts.next(){files.push((name,texts.next().unwrap()))}
    Ok(Request{
        op:std::str::from_utf8(&header[..desc[0] as usize]).unwrap().into(),
        description,path,value:(desc[1]!=0).then_some(value),files,
    })
}

pub(crate) fn q(s:impl AsRef<str>)->String{
    let bytes=s.as_ref().as_bytes();
    let limit = u32::MAX as usize;
    let mut buf = vec![0; bytes.len().saturating_add(2).min(limit)];
    loop {
        let n = st_k::st_quote(bytes, &mut buf).unwrap();
        if n != -1 {
            buf.truncate(usize::try_from(n).unwrap());
            return String::from_utf8(buf).unwrap();
        }
        let next = buf.len().saturating_mul(2).min(limit);
        assert!(next > buf.len(), "quoted text exceeds K slice limit");
        buf.resize(next, 0);
    }
}
