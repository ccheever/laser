    use super::art_abi::*;
    // Project just the unit fields used by identify. An empty label is
    // enough for the exclusive-list presence test. A catalog is bounded,
    // so concatenate independently valid projections for larger lists.
    let mut text=Vec::new();
    let mut catalog=Vec::new();
    let mut span=|s:&str|{
        let offset=u32::try_from(text.len()).unwrap();
        text.extend_from_slice(s.as_bytes());
        (u64::from(offset)<<32)|u64::from(u32::try_from(s.len()).unwrap())
    };
    const NONE:u64=u64::MAX;
    for batch in units.chunks(65535) {
        let n=batch.len() as u64;
        catalog.extend([6+28*n,n,0,0,1,0]);
        for u in batch {
            catalog.extend([span(&u.id),NONE,span(&u.check),u.prepare.as_deref().map_or(NONE,&mut span),
                u.build_prepare.as_deref().map_or(NONE,&mut span),u.tool_build.as_deref().map_or(NONE,&mut span),
                NONE,u.builds.as_deref().map_or(NONE,&mut span),NONE,NONE,NONE,NONE,
                (!u.exclusive.is_empty()) as u64,0,0,0,NONE,0,0,0,0,0,0,0,0,0,0,u32::MAX as u64]);
        }
        catalog.push(0);
    }
    let mut words=vec![0;units.len()*3];
    let mut names=vec![0;units.len()*2];
    let mut bytes=vec![0;text.len()];
    let mut size=text.len().max(32);
    let n=loop {
        let count=lo_artifacts_candidates(&text,&catalog,&mut vec![0;size],&mut vec![0;size],
            &mut bytes,&mut names,&mut words).unwrap();
        if count==u32::MAX {size=super::evidence::grow(size);continue}
        assert_ne!(count,u32::MAX-1);
        break count as usize
    };
    if n==0 {return Ok(())}
    let tracked=process::capture(root,&["git","ls-files","--cached","-z","--",":(glob)**/Cargo.toml"],&[],deadline)?;
    let mut roots=vec![NONE,0];
    let mut paths=vec![];
    for &name in &names[..n] {
        let result=resolve(root,&tracked,super::evidence::unpack(&bytes,name),deadline,environment)?;
        roots.push(result.map_or(NONE,|path|{
            let start=u32::try_from(paths.len()).unwrap();
            let raw=path.as_os_str().as_encoded_bytes();
            paths.extend_from_slice(raw);
            (u64::from(start)<<32)|u64::from(u32::try_from(raw.len()).unwrap())
        }));
    }
    assert!(lo_artifacts_assign(&paths,&roots,&mut words).unwrap());
    let path=|id:u32|(id!=u32::MAX).then(||PathBuf::from(super::evidence::unpack(&paths,roots[id as usize])));
    for (unit,row) in units.iter_mut().zip(words.chunks_exact(3)) {
        unit.workspaces.mismatched=row[2]&1!=0;
        if !unit.workspaces.mismatched {
            unit.workspaces.check=path(row[0]);
            if row[2]&4!=0 {unit.workspaces.shell_prepare=path(row[1])}
        }
    }
    Ok(())
}
