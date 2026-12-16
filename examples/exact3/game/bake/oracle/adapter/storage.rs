    let mut dst=vec![0;world.len()+64];
    let n=k::gb_none(world.as_bytes(),target as u32,&mut dst).unwrap();
    write_atomic(meta,&dst[..n as usize])
}

fn write_atomic(path:&Path,bytes:&[u8])->Result<(),String>{
    let parent=path.parent().filter(|p|!p.as_os_str().is_empty());
    let name=path.file_name().and_then(|n|n.to_str()).unwrap_or_default();
    let mut dst=vec![0;name.len()+32];
    let n=k::gb_temp(name.as_bytes(),std::process::id(),&mut dst).unwrap();
    let tmp=path.with_file_name(std::str::from_utf8(&dst[..n as usize]).unwrap());
    let mut request=0;
    let mut result=Ok(());
    loop{
        request=k::gb_write(request,parent.is_some(),result.is_ok()).unwrap();
        result=match request {
            1=>std::fs::create_dir_all(parent.unwrap())
                .map_err(|e|format!("create directory {}: {e}",parent.unwrap().display())),
            2=>std::fs::write(&tmp,bytes).map_err(|e|format!("write {}: {e}",tmp.display())),
            3=>std::fs::rename(&tmp,path)
                .map_err(|e|format!("rename {} -> {}: {e}",tmp.display(),path.display())),
            4=>{let _=std::fs::remove_file(&tmp);result}
            5|6=>return result,
            _=>unreachable!()
        };
    }
}

