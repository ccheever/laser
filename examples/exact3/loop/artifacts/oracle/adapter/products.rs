        let mut bytes=vec![0;output.log.len().max(256)];
        let mut layout=[0;3];
        loop {
            let status=art_abi::lo_artifacts_products(metadata.as_bytes(),output.log.as_bytes(),
                cargo.run,cargo.build_only,&mut decoded,&mut vec![0;output.log.len()],&mut bytes,&mut layout).unwrap();
            match status {
                0=>break,
                1=>return Err("artifact has no manifest_path".into()),
                2=>return Err("artifact package is absent from metadata".into()),
                3=>return Err("artifact has no src_path".into()),
                4=>return Err("artifact-build: Cargo emitted no test executables; declare builds for this command".into()),
                u32::MAX=>bytes.resize(evidence::grow(bytes.len()),0),
                _=>unreachable!()
            }
        }
        let mut rest=&bytes[..layout[2] as usize];
        let mut next=||{
            let n=u32::from_le_bytes(rest[..4].try_into().unwrap()) as usize;
            let word=std::str::from_utf8(&rest[4..4+n]).unwrap();
            rest=&rest[4+n..];
            word
        };
        for _ in 0..layout[0] {
            let exe=next();
            let cwd=PathBuf::from(next());
            let header=next().to_owned();
            let mut env=cargo.env.clone();
            env.push(("RUSTUP_TOOLCHAIN".into(),toolchain.clone()));
            loop {
                let key=next();
                if key.is_empty(){break}
                env.push((key.into(),next().into()));
            }
            let parent=Path::new(exe).parent().unwrap();
            for key in ["LD_LIBRARY_PATH", "DYLD_FALLBACK_LIBRARY_PATH"] {
                let paths=std::env::var_os(key).unwrap_or_default();
                let joined=std::env::join_paths(std::iter::once(parent.to_owned()).chain(std::env::split_paths(&paths)))
                    .map_err(|e|e.to_string())?;
                env.push((key.into(),joined.to_string_lossy().into()));
            }
            let snapshot=tempfile::NamedTempFile::new_in(parent).map_err(|e|e.to_string())?.into_temp_path();
            std::fs::copy(exe,&snapshot).map_err(|e|e.to_string())?;
            result.runs.push((snapshot.to_path_buf(),if cargo.run {root.into()} else {cwd},env,header));
            result.snapshots.push(std::sync::Arc::new(snapshot));
        }
        for _ in 0..layout[1] {
            let pair=(next().to_owned(),next().to_owned());
            for run in &mut result.runs {run.2.push(pair.clone())}
        }
        result.binaries=next().to_owned();
        assert!(rest.is_empty());
