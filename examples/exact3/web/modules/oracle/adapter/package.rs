            let slices=slices_by_pkg.get(pkg);
            let selected=slices.filter(|s|s.len()==1).and_then(|s|s.first()).copied().unwrap_or("");
            let key=|provider:u8,index:u32| {
                let mut dst=vec![0;2*(pkg.len()+ext.len())+64];
                let n=crate::kw::k::web_modules_read(ext.as_bytes(),pkg.as_bytes(),selected.as_bytes(),provider,index,&mut dst).unwrap();
                crate::kw::observed("package");
                if n<0 {return Err(n)}
                dst.truncate(n as usize);
                Ok(String::from_utf8(dst).unwrap())
            };
            match key(0,0) {
                Err(-4)=>{
                    let (path,activation)=local::bundle(app,pkg,&mut views,assets,&mut local_grants)?;
                    needs_activation|=activation;
                    loaders.insert(ext.to_owned(),path);
                }
                Err(-5)=>{
                    let Some(path)=resolve_interface_provider(plan,map,app,ext,pkg)? else{
                        return Err(format!("Package {pkg} ({ext}) has no web implementation available"));
                    };
                    let bytes=std::fs::read(&path).map_err(|e|format!("Package {pkg} web provider {}: {e}",path.display()))?;
                    let emitted=key(1,0).unwrap();
                    crate::kw::publication::publish(assets,0,&emitted,&bytes);
                    loaders.insert(ext.to_owned(),emitted);
                }
                Err(n)=>panic!("unexpected package status {n}"),
                Ok(entry)=>{
                    for index in 0..3 {
                        let asset=if index==0{entry.clone()}else{key(0,index).unwrap()};
                        if asset.is_empty(){break}
                        let (slug,file)=asset.strip_prefix("exact-pkg/").unwrap().split_once('/').unwrap();
                        let path=sdk_root.join("modules/packages").join(slug).join("web").join(file);
                        let kind=if index==0{"web adapter"}else{"slice"};
                        let bytes=std::fs::read(&path).map_err(|e|format!("Package {pkg} {kind} {}: {e}",path.display()))?;
                        needs_auth_callback|=matches!(slug,"auth-session"|"oauth");
                        crate::kw::publication::publish(assets,0,&asset,&bytes);
                    }
                    loaders.insert(ext.to_owned(),entry);
                }
            }
