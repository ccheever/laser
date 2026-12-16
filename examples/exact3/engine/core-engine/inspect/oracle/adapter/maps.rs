fn inspect_map(plan:&Plan, map:&SourceMap, editing:bool,
    mut replace:impl FnMut(&[u8])->Result<(),String>)->Result<(String,Locations),String> {
    let capture=map.captures_callers();
    let mut command=0;
    let (mut bytes,mut image,mut uses,mut table,mut declarations)=
        (Vec::new(),Vec::new(),None,None,String::new());
    loop {
        command=k::ce_compiled_mapped(command,true,editing,capture).unwrap();
        match command {
            1=>bytes=plan.encode(),
            2=>declarations=map.declarations_json()?,
            3=>image=map.development_table_with_uses(&bytes,false)?,
            4=>uses=Some(map.component_locations()?),
            5=>image=map.verification_table(&bytes)?,
            6=>table=Some(SourceMap::read_development_table(&image,&bytes)?),
            7=>replace(&bytes)?,
            8=>return Ok((declarations,Locations{table:table.unwrap(),uses})),
            _=>unreachable!()
        }
    }
}

fn inspect_relative<'a>(directory:&Path,file:&'a Path)->&'a Path{
    use std::os::unix::ffi::OsStrExt;
    let path=file.as_os_str().as_bytes();
    let pos=k::ce_inspect_relative(directory.as_os_str().as_bytes(),path).unwrap();
    Path::new(std::ffi::OsStr::from_bytes(&path[pos as usize..]))
}
