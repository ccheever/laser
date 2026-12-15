    use crate::adapter::k;
    let mut hash=[0;75];
    let mut dst=[0;64];
    let mut feed=|tag,bytes:&[u8]|k::mac_cache_part(tag,bytes,&mut hash,&mut dst).unwrap();
    for field in [env!("CARGO_PKG_VERSION"),option_env!("EXACT_SOURCE_REVISION").unwrap_or_default(),
                  minimum_os,macos_target_triple()]{
        assert_eq!(feed(0,field.as_bytes()),1);
    }
    assert_eq!(feed(1,crate::adapter::image_pixels().as_bytes()),1);
    if swift_dir.is_dir(){
        let mut paths=Vec::new();
        let mut names=Vec::new();
        for entry in fs::read_dir(swift_dir).map_err(|e|format!("read {}: {e}",swift_dir.display()))?.flatten(){
            let path=entry.path();
            if !k::mac_cache_swift(entry.file_name().as_encoded_bytes()).unwrap(){continue}
            let raw=path.as_os_str().as_encoded_bytes();
            let i=k::mac_launch_insert(&names,raw).unwrap() as usize;
            let mut offset=0;
            for _ in 0..i{
                offset+=4+u32::from_le_bytes(names[offset..offset+4].try_into().unwrap()) as usize;
            }
            names.splice(offset..offset,u32::try_from(raw.len()).unwrap().to_le_bytes().into_iter().chain(raw.iter().copied()));
            paths.insert(i,path);
        }
        for path in paths{
            if let Some(name)=path.file_name(){assert_eq!(feed(2,name.as_encoded_bytes()),1)}
            let data=fs::read(&path).map_err(|e|format!("read {}: {e}",path.display()))?;
            for part in data.chunks(1<<20){assert_eq!(feed(1,part),1)}
            assert_eq!(feed(3,&[]),1);
        }
    }
    assert_eq!(feed(4,&[]),2);
    Ok(String::from_utf8(dst.to_vec()).unwrap())
