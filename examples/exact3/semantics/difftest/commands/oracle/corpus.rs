    let corpus_dir=semantics.join("corpus");
    let mut files=Vec::new();
    let mut mask=0;
    for f in watched {
        let mut bytes=vec![0;f.len()];
        let n=crate::dt_ffi::dt_quick_change(f.as_bytes(),&mut mask,&mut bytes).unwrap();
        if n>0 {
            let p=root.join(std::str::from_utf8(&bytes[..n as usize]).unwrap());
            if p.is_file(){files.push(p);}
        }
    }
    if mask&0x80000000!=0 {return Ok(vec![corpus_dir]);}
    for i in 0..=17 {
        let mut bytes=[0;32];
        let n=crate::dt_ffi::dt_quick_area(mask,i,&mut bytes).unwrap();
        if n==0 {continue;}
        let p=corpus_dir.join(std::str::from_utf8(&bytes[..n as usize]).unwrap());
        if i==17 || p.is_dir(){files.push(p);}
    }
    files.sort();
    files.dedup();
    Ok(files)
