    let mut rows=vec![0;24];
    let n=loop {
        let count=k::lo_checks_includes(text.as_bytes(),&mut rows).unwrap();
        let n=usize::try_from(count).unwrap();
        if n*3<=rows.len(){break n;}
        rows.resize(3*n,0);
    };
    let dir=&units.packages[package].directory;
    for row in rows[..3*n].chunks_exact(3) {
        let number=row[0] as usize - 1;
        let value=super::span(&text,row[2]);
        let mut dst=vec![0;file.len()+dir.len()+value.len()+1];
        let count=k::lo_checks_target(file.as_bytes(),dir.as_bytes(),value.as_bytes(),
                                      row[1] as u32,&mut dst).unwrap();
        let target=(count>=0).then(|| String::from_utf8(dst[..count as usize].to_vec()).unwrap());
        let Some(target) = target else {
