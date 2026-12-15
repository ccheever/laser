fn build_cached(
    root: &Path,
    dir: &Path,
    compile: impl FnOnce(&Path, &Path) -> Result<PathBuf, String>,
) -> Result<PathBuf, String> {
    let exe = dir.join(format!("carrier{}", std::env::consts::EXE_SUFFIX));
    let lock_path = root.join("build.lock");
    let mut lock = None;
    let mut compile = Some(compile);
    let mut product = PathBuf::new();
    let mut fresh = PathBuf::new();
    let mut error = String::new();
    let mut attempt = 0;
    let mut state = 0;
    let mut event = 0;
    loop {
        state = ffi::ec_cache(state, event).unwrap();
        let at = |path: &Path, e: std::io::Error| format!("{}: {e}", path.display());
        let result = match state {
            1 | 5 => Ok(u32::from(exe.is_file())),
            2 => std::fs::create_dir_all(root)
                .map(|()| 0)
                .map_err(|e| at(root, e)),
            3 => std::fs::OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(false)
                .open(&lock_path)
                .map(|f| {
                    lock = Some(f);
                    0
                })
                .map_err(|e| at(&lock_path, e)),
            4 => lock
                .as_ref()
                .unwrap()
                .lock()
                .map(|()| 0)
                .map_err(|e| at(&lock_path, e)),
            6 => std::fs::create_dir_all(dir)
                .map(|()| 0)
                .map_err(|e| at(dir, e)),
            7 => compile.take().unwrap()(dir, &root.join("target")).map(|p| {
                product = p;
                0
            }),
            8 => {
                fresh = dir.join(format!("carrier.{}.{attempt}.new", std::process::id()));
                attempt += 1;
                match std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&fresh)
                {
                    Ok(_) => Ok(0),
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Ok(1),
                    Err(e) => Err(at(&fresh, e)),
                }
            }
            9 => std::fs::copy(&product, &fresh)
                .map(|_| 0)
                .map_err(|e| e.to_string()),
            10 => std::fs::rename(&fresh, &exe)
                .map(|()| 0)
                .map_err(|e| e.to_string()),
            11 => {
                let _ = std::fs::remove_file(&fresh);
                Ok(0)
            }
            12 => return Ok(exe),
            _ => return Err(error),
        };
        event = result.unwrap_or_else(|e| {
            error = e;
            2
        });
    }
}
