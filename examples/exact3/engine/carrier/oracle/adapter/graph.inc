struct Paths {
    words: Vec<u32>,
    bytes: Vec<u8>,
    paths: Vec<PathBuf>,
}
impl Paths {
    fn new() -> Self {
        Self {
            words: vec![0; 16],
            bytes: vec![0; 256],
            paths: vec![],
        }
    }
    fn step(&mut self, op: u32, s: &[u8]) -> u32 {
        loop {
            let r = ffi::ec_path(op, s, &mut self.words, &mut self.bytes).unwrap();
            if r != u32::MAX {
                return r;
            }
            self.words.resize(self.words.len() * 2, 0);
            self.bytes.resize(self.bytes.len() * 2 + s.len(), 0);
        }
    }
    fn add(&mut self, path: PathBuf) -> bool {
        if self.step(0, path.as_os_str().as_encoded_bytes()) == 0 {
            return false;
        }
        self.paths.push(path);
        true
    }
    fn canonical(&mut self, path: &Path) -> Result<bool, String> {
        Ok(self.add(
            path.canonicalize()
                .map_err(|e| format!("{}: {e}", path.display()))?,
        ))
    }
    fn next(&mut self, op: u32) -> Option<PathBuf> {
        let id = self.step(op, &[]);
        if id == 0 {
            None
        } else {
            Some(self.paths[id as usize - 1].clone())
        }
    }
    fn pop(&mut self) {
        self.step(3, &[]);
        self.paths.pop();
    }
}
fn hash_crate_graph(hash: &mut CacheKey, roots: &[PathBuf]) -> Result<(), String> {
    let mut paths = Paths::new();
    for path in roots {
        paths.canonical(path)?;
    }
    while let Some(dir) = paths.next(1) {
        let path = dir.join("Cargo.toml");
        let manifest =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        for rel in manifest_path_deps(&manifest).map_err(|e| format!("{}: {e}", path.display()))? {
            paths.canonical(&dir.join(rel))?;
        }
    }
    while let Some(root) = paths.next(2) {
        hash.frame(b"crate");
        hash.frame(root.as_os_str().as_encoded_bytes());
        let mut ancestors = Paths::new();
        ancestors.add(root.clone());
        hash_dir(&root, &root, hash, &mut ancestors)?;
    }
    Ok(())
}
fn kind(ty: std::fs::FileType) -> u32 {
    if ty.is_dir() {
        1
    } else if ty.is_file() {
        2
    } else if ty.is_symlink() {
        3
    } else {
        0
    }
}
fn hash_dir(
    dir: &Path,
    root: &Path,
    hash: &mut CacheKey,
    ancestors: &mut Paths,
) -> Result<(), String> {
    let fail = |e: std::io::Error| format!("{}: {e}", dir.display());
    let mut names = Paths::new();
    for e in std::fs::read_dir(dir).map_err(fail)? {
        names.add(PathBuf::from(e.map_err(fail)?.file_name()));
    }
    while let Some(name) = names.next(2) {
        let bytes = name.as_os_str().as_encoded_bytes();
        if ffi::ec_entry(bytes, 1, false).unwrap() == 0 {
            continue;
        }
        let path = dir.join(&name);
        let relative = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .as_os_str()
            .as_encoded_bytes();
        let fail = |e: std::io::Error| format!("{}: {e}", path.display());
        let ty = std::fs::symlink_metadata(&path).map_err(fail)?.file_type();
        let mut action = ffi::ec_follow(kind(ty), false, false).unwrap();
        let mut pushed = false;
        loop {
            match action {
                0 => break,
                1 => {
                    hash.frame(b"dir");
                    hash.frame(relative);
                    hash_dir(&path, root, hash, ancestors)?;
                    if pushed {
                        ancestors.pop()
                    }
                    break;
                }
                2 => {
                    let data = std::fs::read(&path).map_err(fail)?;
                    hash.frame(b"file");
                    hash.frame(relative);
                    hash.frame(&data);
                    break;
                }
                3 => {
                    let ty = std::fs::metadata(&path).map_err(fail)?.file_type();
                    action = ffi::ec_follow(kind(ty), true, false).unwrap()
                }
                4 => {
                    pushed = ancestors.canonical(&path)?;
                    action = ffi::ec_follow(1, !pushed, !pushed).unwrap()
                }
                _ => unreachable!(),
            }
        }
    }
    Ok(())
}
