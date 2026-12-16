    use crate::adapter::k;
    let mut hash=[0;75];
    let mut dst=[0;64];
    assert_eq!(k::mac_cache_header(env!("CARGO_PKG_VERSION").as_bytes(),
        option_env!("EXACT_SOURCE_REVISION").unwrap_or_default().as_bytes(),
        minimum_os.as_bytes(), macos_target_triple().as_bytes(),
        crate::adapter::image_pixels().as_bytes(), &mut hash, &mut dst).unwrap(), 1);
    let mut feed=|tag,bytes:&[u8]|k::mac_cache_part(tag,bytes,&mut hash,&mut dst).unwrap();
    if swift_dir.is_dir(){
        let mut paths=Vec::new();
        for entry in fs::read_dir(swift_dir).map_err(|e|format!("read {}: {e}",swift_dir.display()))?.flatten(){
            let path=entry.path();
            if !k::mac_cache_swift(entry.file_name().as_encoded_bytes()).unwrap(){continue}
            paths.push(path);
        }
        for path in crate::adapter::ordered(paths){
            if let Some(name)=path.file_name(){assert_eq!(feed(2,name.as_encoded_bytes()),1)}
            let data=fs::read(&path).map_err(|e|format!("read {}: {e}",path.display()))?;
            for part in data.chunks(1<<20){assert_eq!(feed(1,part),1)}
            assert_eq!(feed(3,&[]),1);
        }
    }
    assert_eq!(feed(4,&[]),2);
    Ok(String::from_utf8(dst.to_vec()).unwrap())
