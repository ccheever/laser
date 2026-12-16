    let mut b=crate::fp::Packet::new(0);
    let compiled:Vec<_>=map["sources"].as_array().into_iter().flatten().filter_map(|s|{
        let (file,digest)=(s["file"].as_str()?,s["sha256"].as_str()?);
        Some(cli_k::CliFpDigest{file:b.string(file),digest:b.string(digest)})
    }).collect();
    let loaded:Vec<_>=sources.digested().map(|(path,digest)|cli_k::CliFpDigest{
        file:b.string(&path.to_string_lossy()),digest:b.string(digest)
    }).collect();
    let i=cli_k::cli_fp_changed(&b.0,&compiled,&loaded).unwrap();
    if i!=u32::MAX {
        let path=sources.digested().nth(i as usize).unwrap().0;
        let name=shown(path,app.parent().unwrap_or(app));
        let mut buf=vec![0;name.len()+64];
        let n=cli_k::cli_fp_changed_text(name.as_bytes(),&mut buf).unwrap();
        buf.truncate(n.try_into().unwrap());
        return Err(String::from_utf8(buf).unwrap())
    }
