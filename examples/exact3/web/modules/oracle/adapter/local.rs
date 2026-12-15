    let api=api.to_string();
    let mut asset=vec![0;bytes.len()+api.len()+32];
    let mut written=[0];
    let name=crate::kw::text("local_bundle",|dst| crate::kw::k::web_modules_local_bundle(
        slug.as_bytes(),bytes.as_bytes(),api.as_bytes(),&mut asset,&mut written,dst));
    asset.truncate(written[0] as usize);
    assets.insert(name.clone(),asset);
