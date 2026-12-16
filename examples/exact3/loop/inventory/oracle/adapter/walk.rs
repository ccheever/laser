    use std::os::unix::ffi::OsStrExt;
    let mut s=[0;40];
    let mut r=[0;6];
    let mut b=Vec::new();
    let mut action=0;
    let root_bytes=root.as_os_str().as_bytes();
    loop {
        let op=crate::inventory::lo_inventory_step(action,1,root_bytes,&mut s,&mut b,&r).unwrap();
        if op==0 {break}
        action=1;
        r=[s[1],0,0,s[2],s[3],0];
        let path=Path::new(std::ffi::OsStr::from_bytes(&b[s[7] as usize..(s[7]+s[8]) as usize]));
        let result=match op {
            1=>{b.resize(s[6] as usize,0);continue}
            20=>work.listing(root,tree,deadline).map(String::into_bytes),
            19=>fs::read_link(root.join(path)).map(|p|p.as_os_str().as_bytes().to_vec()).map_err(|e|e.to_string()),
            32=>root.join(path).canonicalize().map(|p|p.as_os_str().as_bytes().to_vec()).map_err(|e|e.to_string()),
            _=>panic!("op {op}"),
        };
        let data=result.unwrap_or_else(|e|{r[2]=1;e.into_bytes()});
        let start=s[9] as usize;
        r[5]=u64::try_from(data.len()).unwrap();
        assert!(r[5]<=s[10]);
        b.resize(b.len().max(start+data.len()),0);
        b[start..start+data.len()].copy_from_slice(&data);
    }
    let text=|start:u64,len:u64|std::str::from_utf8(&b[start as usize..(start+len) as usize]).unwrap();
    if s[11]!=0 {
        let value=text(s[9],s[10]);
        return Err(match s[15] {
            1=>value.into(),
            10=>"invalid tree entry".into(),
            11=>format!("{value}: gate inputs must be regular files; materialize the link or submodule before running the gate"),
            12=>format!("{value}: link escapes the repository"),
            13=>format!("{value}: link target is not UTF-8"),
            14=>format!("{value}: link target is not a source input; track its target before running the gate"),
            15=>format!("{}: resolve source link: {value}",text(s[23],s[24])),
            code=>format!("inventory storage failure {code}"),
        })
    }
    let mut inputs=BTreeMap::new();
    let mut row=s[9] as usize;
    while row!=0 {
        let word=|off|u32::from_le_bytes(b[row+off..row+off+4].try_into().unwrap()) as usize;
        let span=|off|&b[word(off)..word(off)+word(off+4)];
        let field=|off|std::str::from_utf8(span(off)).unwrap().to_string();
        let link=(word(24)!=0).then(||(PathBuf::from(std::ffi::OsStr::from_bytes(span(28))),field(36)));
        inputs.insert(field(4),Input {
            bytes:std::sync::OnceLock::new(),
            root:root.to_path_buf(),
            oid:field(12),
            deadline,
            work:work.clone(),
            executable:word(20)!=0,
            fingerprint:text((row+44) as u64,64).to_owned(),
            link,
        });
        row=word(0);
    }
    Ok(inputs)
