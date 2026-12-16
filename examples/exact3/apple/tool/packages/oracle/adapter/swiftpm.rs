        let copied=sdk_path(9,&root);
        let metadata=[lock.is_symlink() as u8,lock.is_file() as u8,copied.is_file() as u8];
        match swiftpm(6,&metadata)[0]{
            0=>{},
            1=>return Err(format!("{} may not be a symlink",lock.display())),
            2=>{fs::copy(lock,&copied).map_err(|e|e.to_string())?;},
            3=>fs::remove_file(&copied).map_err(|e|e.to_string())?,
            _=>unreachable!(),
        }
        let mut params=vec![];
        for v in [&root.display().to_string(),ctx.triple,ctx.sdk]{bridge::field(&mut params,v);}
        let args=bridge::strings(&swiftpm(0,&params));
        BUILD_CALL
        let args=bridge::strings(&swiftpm(1,&params));
        let bin=PathBuf::from(run("xcrun",&args).map_err(|e|format!("{e:?}"))?);
        let archive=sdk_path(4,&bin);
        ARCHIVE_CHECK
        Ok(bridge::strings(&swiftpm(2+u8::from(sdk_path(10,&bin).is_dir()),bin.as_os_str().as_encoded_bytes())))
