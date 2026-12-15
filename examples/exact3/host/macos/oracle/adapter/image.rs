    let image=tmp.path().join(format!("{stem}.dmg"));
    let dmg=out_dir.join(format!("{stem}.dmg"));
    let raw=tmp.path().join(".source.dmg");
    let mut dmg_bytes=0;
    let mut previous=0;
    let mut result=Ok(());
    loop{
        previous=crate::adapter::k::mac_image_job(previous,product.signed,product.hardened_runtime,
            identity.is_some(),notary.is_some(),result.is_ok()).unwrap();
        result=match previous {
            0=>return Err(result.unwrap_err()),
            1|3=>verify(&staged_app),
            2=>checked(Command::new("/usr/bin/codesign")
                .args(["--force","--options","runtime","--timestamp","--sign",identity.unwrap()])
                .arg(&staged_app),"sign staged app").map(drop),
            4=>{
                #[cfg(unix)]
                std::os::unix::fs::symlink("/Applications",stage.join("Applications"))
                    .map_err(|e|format!("create Applications link: {e}"))?;
                Ok(())
            }
            5=>run_disk_image(Command::new("/usr/bin/hdiutil").args(["makehybrid","-hfs","-hfs-volume-name",stem,"-o"])
                .arg(&raw).arg(&stage),tmp.path(),Duration::from_secs(120)),
            6=>run_disk_image(Command::new("/usr/bin/hdiutil").args(["convert","-format","UDZO","-o"])
                .arg(&image).arg(&raw),tmp.path(),Duration::from_secs(120)),
            7=>run_disk_image(Command::new("/usr/bin/hdiutil").arg("verify").arg(&image),tmp.path(),Duration::from_secs(120)),
            8=>checked(Command::new("/usr/bin/codesign").args(["--force","--timestamp","--sign",identity.unwrap()])
                .arg(&image),"sign disk image").map(drop),
            9=>verify(&image),
            10=>notarize(&image,notary.unwrap()),
            11=>fs::metadata(&image).map(|m|dmg_bytes=m.len()).map_err(|e|e.to_string()),
            12=>fs::rename(&image,&dmg).map_err(|e|format!("publish disk image: {e}")),
            13=>break,
            _=>panic!("invalid package operation")
        }
    }
