    let first=sites.next();
    let repeated=first.is_some_and(|(site,_)|crate::projection::props::idref::repeated_site(plan,site));
    let count=u32::from(first.is_some())+u32::from(sites.next().is_some());
    let dir=row["dir"].as_str();
    let result=crate::kw::k::web_world_bundle_select(count,static_only.into(),repeated.into(),dir.is_some().into(),
        first.is_some_and(|(_,s)|s.mode==SurfaceArgsMode::Named).into(),first.map_or(0,|(_,s)|s.args.len)).unwrap();
    match result {
        0=>return Ok(None),
        -5=>return Err("a bundled world needs a live standalone document".into()),
        -6=>return Err("a bundled surface name needs one canvas outside a repeated region".into()),
        -7=>return Err("declare a bundle directory".into()),
        -8=>return Err("a bundled world takes named literal options".into()),
        _=>assert_eq!(result,1)
    }
    let (site,surface)=first.unwrap();
    let dir=dir.unwrap();
