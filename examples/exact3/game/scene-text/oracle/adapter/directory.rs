    let mut files = Vec::new();
    let mut entries = None;
    let mut current = None;
    let mut error = None;
    let inject = seeds.has(Seed::DirectoryEntryError);
    let mut request = st_k::st_directory(0, 0, &[], inject).unwrap();
    loop {
        let mut name = std::ffi::OsString::new();
        let status = match request {
            0 => break,
            1 => match std::fs::read_dir(dir) {
                Ok(iter) => { entries = Some(iter); 1 }
                Err(e) => { error = Some(e); 2 }
            },
            2 => match entries.as_mut().unwrap().next() {
                None => 3,
                Some(Ok(entry)) => { name = entry.file_name(); current = Some(entry.path()); 1 }
                Some(Err(e)) => { error = Some(e); 2 }
            },
            3 => {
                let path = current.as_ref().unwrap();
                match std::fs::read_to_string(path) {
                    Ok(text) => { files.push((path.display().to_string(), text)); 1 }
                    Err(e) => { error = Some(e); 2 }
                }
            }
            4 => { eprintln!("{dir}: {}", error.unwrap()); return 2; }
            5 => { eprintln!("{dir}: seeded directory entry error"); return 2; }
            6 => { eprintln!("{}: {}", current.unwrap().display(), error.unwrap()); return 2; }
            _ => unreachable!("directory request"),
        };
        request = st_k::st_directory(request, status, name.as_encoded_bytes(), inject).unwrap();
    }
    drop(entries);
