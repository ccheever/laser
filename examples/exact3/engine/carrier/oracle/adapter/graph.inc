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
            self.words.resize(crate::extent(self.words.len(),2,0).expect("path count"), 0);
            self.bytes.resize(crate::extent(self.bytes.len(),2,u32::try_from(s.len()).unwrap()).expect("path length"), 0);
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
        hash.path(1, &root, &[]);
        let mut ancestors = Paths::new();
        ancestors.add(root.clone());
        hash_dir(&root, hash, &mut ancestors)?;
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
fn hash_dir(root: &Path, hash: &mut CacheKey, ancestors: &mut Paths) -> Result<(), String> {
    let mut frames = vec![(root.to_owned(), Paths::new())];
    let mut state = vec![0; 16];
    let mut path = root.to_owned();
    let mut data = Vec::new();
    let mut result = 0;
    loop {
        let op = ffi::ec_walk(
            &mut state,
            result,
            path.file_name().unwrap_or_default().as_encoded_bytes(),
        )
        .unwrap();
        let fail = |e: std::io::Error| format!("{}: {e}", path.display());
        match op {
            u32::MAX => state.resize(crate::extent(state.len(),2,0)?, 0),
            1 => {
                let (dir, names) = frames.last_mut().unwrap();
                for entry in std::fs::read_dir(&dir).map_err(fail)? {
                    names.add(PathBuf::from(entry.map_err(fail)?.file_name()));
                }
            }
            2 => {
                let (dir, names) = frames.last_mut().unwrap();
                result = match names.next(2) {
                    Some(name) => {
                        path = dir.join(name);
                        1
                    }
                    None => 0,
                };
            }
            3 => result = kind(std::fs::symlink_metadata(&path).map_err(fail)?.file_type()),
            4 => result = kind(std::fs::metadata(&path).map_err(fail)?.file_type()),
            5 => result = ancestors.canonical(&path)? as u32,
            6 => data = std::fs::read(&path).map_err(fail)?,
            7 | 11 => {
                hash.path(op, path.strip_prefix(root).unwrap_or(&path), &data);
                if op == 7 {
                    frames.push((path.clone(), Paths::new()));
                }
            }
            8 | 9 => {
                frames.pop();
                if op == 9 {
                    ancestors.pop()
                }
            }
            10 => return Ok(()),
            _ => unreachable!(),
        }
    }
}
impl CacheKey {
    fn path(&mut self, op: u32, path: &Path, bytes: &[u8]) {
        assert!(ffi::ec_frame_path(
            op,
            path.as_os_str().as_encoded_bytes(),
            bytes,
            &mut self.0,
            &mut self.1,
            &mut self.2
        )
        .unwrap());
    }
}
