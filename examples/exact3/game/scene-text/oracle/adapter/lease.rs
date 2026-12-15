fn lock_bundle(
    out: &str,
    seeds: Seeds,
) -> Result<(Option<std::fs::File>, Option<std::path::PathBuf>), String> {
    use std::fs;
    let flags = u32::from(seeds.has(Seed::BundleUnlocked))
        | (u32::from(seeds.has(Seed::EmptyParentAsIs)) << 1)
        | (u32::from(seeds.has(Seed::BroadStagingCleanup)) << 2)
        | (u32::from(seeds.has(Seed::StageBesideDestination)) << 3);
    let path = format!("{out}.lock");
    let out = Path::new(out);
    let parent = bundle_parent(out, seeds);
    let base = out
        .file_name()
        .map(|name| name.to_string_lossy())
        .unwrap_or_default();
    let staging = parent.join(format!(".{base}.staging"));
    let mut file = None;
    let mut op = 0;
    let mut error = None;
    let mut status = 0;
    loop {
        op = st_k::st_lease(op, flags, status).unwrap();
        let result =
            match op {
                1 => fs::File::create(&path).map(|f| file = Some(f)),
                2 => match file.as_ref().unwrap().try_lock() {
                    Ok(()) => Ok(()),
                    Err(fs::TryLockError::WouldBlock) => {
                        status = 2;
                        continue;
                    }
                    Err(fs::TryLockError::Error(e)) => Err(e),
                },
                3 => fs::read_dir(parent).map(drop),
                4 => (|| {
                    let prefix = format!("{base}.");
                    for entry in fs::read_dir(parent)? {
                        let entry = entry?;
                        let name = entry.file_name();
                        let name = name.to_string_lossy();
                        if name.starts_with(&prefix) && name.ends_with(".part") {
                            fs::remove_file(entry.path())?
                        }
                    }
                    Ok(())
                })(),
                5 => fs::remove_dir_all(&staging),
                6 => fs::create_dir(&staging),
                7 => return Ok((file, None)),
                8 => return Ok((file, Some(staging))),
                11 => return Ok((None, None)),
                9 => return Err(format!(
                    "{path}: another bake is writing this bundle; bake again once it has finished"
                )),
                10 => return Err(error.unwrap()),
                _ => unreachable!(),
            };
        status = 0;
        if let Err(e) = result {
            status = if e.kind() == std::io::ErrorKind::NotFound {
                3
            } else {
                1
            };
            let target = if op >= 5 {
                staging.display().to_string()
            } else {
                path.clone()
            };
            error = Some(format!("{target}: {e}"))
        }
    }
}
