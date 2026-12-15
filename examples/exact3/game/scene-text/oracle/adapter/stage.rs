fn stage_bundle(
    bundle: Bundle,
    seeds: Seeds,
    staging: Option<&Path>,
    between: &mut dyn FnMut(&Path),
) -> Result<Staged, ()> {
    use std::fs::{self, OpenOptions};
    use std::io::Write;
    let direct = seeds.has(Seed::DirectBundleWrite);
    let mut job = [0; 4];
    let paths = [bundle.out.clone(), format!("{}.keys", bundle.out)];
    let mut staged = vec![];
    let mut part = std::path::PathBuf::new();
    let mut file = None;
    let mut error = None;
    let mut status = 0;
    loop {
        let op = st_k::st_files(&mut job, false, direct, staging.is_some(), status).unwrap();
        let i = job[1] as usize;
        status = 0;
        match op {
            1 => {
                let path = Path::new(&paths[i]);
                if let Some(dir) = staging {
                    let mut name = path.file_name().unwrap_or_default().to_os_string();
                    name.push(".part");
                    part = dir.join(name);
                } else {
                    let mut name = path.as_os_str().to_owned();
                    name.push(format!(".{}-{}.part", std::process::id(), job[2]));
                    part = name.into();
                }
                match OpenOptions::new().write(true).create_new(true).open(&part) {
                    Ok(f) => file = Some(f),
                    Err(e) => {
                        status = if e.kind() == std::io::ErrorKind::AlreadyExists {
                            2
                        } else {
                            1
                        };
                        error = Some(e)
                    }
                }
            }
            2 => {
                if let Err(e) = file
                    .as_mut()
                    .unwrap()
                    .write_all([&bundle.bytes, &bundle.keys][i])
                {
                    status = 1;
                    error = Some(e)
                }
            }
            3 => drop(file.take()),
            4 => between(Path::new(&paths[i])),
            5 => {
                if fs::metadata(&paths[i]).is_ok_and(|m| m.is_dir()) {
                    error = Some(std::io::Error::other("destination is a directory"));
                    status = 1;
                } else {
                    staged.push((part.clone(), paths[i].clone()))
                }
            }
            6 => {
                let _ = fs::remove_file(&part);
            }
            7 => {
                let _ = fs::remove_file(&staged[0].0);
            }
            8 => {
                let _ = fs::remove_dir(staging.unwrap());
            }
            9 => {
                eprintln!("{}: {}", paths[i], error.unwrap());
                return Err(());
            }
            10 => return Ok(Staged::Direct(bundle)),
            14 => {
                return Ok(Staged::Files(
                    bundle,
                    staging.map(Path::to_path_buf),
                    staged,
                ))
            }
            _ => unreachable!(),
        }
    }
}

fn publish_bundle(
    staged: Staged,
    assets_published: bool,
    between: &mut dyn FnMut(&Path),
) -> Option<u8> {
    use std::io::Write;
    let (bundle, staging, files, direct) = match staged {
        Staged::Direct(b) => (b, None, vec![], true),
        Staged::Files(b, s, f) => (b, s, f, false),
    };
    let paths = [bundle.out.clone(), format!("{}.keys", bundle.out)];
    let mut job = [0; 4];
    let mut error = None;
    let mut file = None;
    loop {
        let op = st_k::st_files(
            &mut job,
            true,
            direct,
            staging.is_some(),
            u32::from(error.is_some()),
        )
        .unwrap();
        let i = job[1] as usize;
        match op {
            11 => error = std::fs::rename(&files[i].0, &paths[i]).err(),
            12 | 16 => between(Path::new(&paths[i])),
            13 => error = std::fs::remove_dir(staging.as_ref().unwrap()).err(),
            14 => {
                println!(
                    "bundle {:#018x}, {} bytes",
                    bundle.digest,
                    bundle.bytes.len()
                );
                return None;
            }
            15 => match std::fs::File::create(&paths[i]) {
                Ok(f) => file = Some(f),
                Err(e) => error = Some(e),
            },
            17 => {
                error = file
                    .take()
                    .unwrap()
                    .write_all([&bundle.bytes, &bundle.keys][i])
                    .err()
            }
            18 => {
                if job[3] == 13 {
                    eprintln!("{}: {}", staging.unwrap().display(), error.unwrap())
                } else {
                    publication_failed(&paths[i], error.unwrap(), assets_published, i)
                }
                return Some(2);
            }
            _ => unreachable!(),
        }
    }
}
