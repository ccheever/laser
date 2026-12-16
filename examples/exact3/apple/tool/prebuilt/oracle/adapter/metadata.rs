fn k_graph(raw:&str, workspace:&Path, names:&[&str]) -> std::result::Result<(Vec<String>,Vec<u8>),String> {
    let mut flat=Vec::new();
    let mut ends=Vec::new();
    for name in names {
        flat.extend_from_slice(name.as_bytes());
        ends.push(flat.len().try_into().map_err(|_|"package names exceed a K slice")?);
    }
    let mut buf=vec![0;raw.len().saturating_add(flat.len()).saturating_add(128).min(u32::MAX as usize)];
    let code=loop {
        let result=k::at_prebuilt_metadata(raw.as_bytes(),workspace.as_os_str().as_encoded_bytes(),
            &flat,&ends,&mut buf).map_err(|e|format!("{e:?}"))?;
        if result!=u64::MAX {break result}
        if buf.len()==u32::MAX as usize {return Err("metadata exceeds a K slice".into())}
        buf.resize((2*buf.len()).min(u32::MAX as usize),0);
    };
    buf.truncate(code as u32 as usize);
    if code>>32!=0 {return Err(String::from_utf8(buf).unwrap())}
    let mut cursor=buf.as_slice();
    fn length(s:&mut &[u8])->usize {
        let (n,rest)=s.split_at(8);
        *s=rest;
        u64::from_le_bytes(n.try_into().unwrap()) as usize
    }
    let mut roots=Vec::new();
    for _ in 0..length(&mut cursor) {
        let n=length(&mut cursor);
        let (path,rest)=cursor.split_at(n);
        roots.push(String::from_utf8(path.to_vec()).unwrap());
        cursor=rest;
    }
    Ok((roots,cursor.to_vec()))
}
