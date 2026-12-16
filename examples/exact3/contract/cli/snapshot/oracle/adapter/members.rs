fn snapshot_members(file: &File) -> Result<(), CompileError> {
    let mut offsets=Vec::new();
    let mut strings=Vec::new();
    for component in &file.components {
        if let Some(line)=component.members.lines.first() {
            let at=u32::try_from(strings.len()).unwrap();
            strings.extend(line.path.as_bytes());
            offsets.extend([at,u32::try_from(strings.len()).unwrap()]);
        } else {offsets.extend([u32::MAX,0]);}
    }
    let name=file.members.as_ref().map_or(&[][..],|b| b.name.as_bytes());
    let mut origin=[0];
    let mut dst=vec![0;256];
    loop {
        let n=cli_k::cli_snapshot_members(&offsets,&strings,file.members.is_some(),name,
                                         &mut origin,&mut dst).unwrap();
        if n==0 {return Ok(())}
        if n==-1 {
            assert!(dst.len()<u32::MAX as usize);
            dst.resize(dst.len().saturating_mul(2).min(u32::MAX as usize),0);
            continue
        }
        let (id,message)=std::str::from_utf8(&dst[..usize::try_from(n).unwrap()]).unwrap().split_once('\0').unwrap();
        let span=match origin[0] {
            u32::MAX=>file.members.as_ref().unwrap().span,
            c=>file.components[c as usize].members.lines[0].span,
        };
        return Err(crate::sources::name_error(id,message.to_owned(),span));
    }
}
