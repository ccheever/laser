use super::*;
use std::os::unix::ffi::OsStrExt;
impl From<PathBuf> for KnownFolder {
    fn from(path: PathBuf) -> Self {
        Self {
            path,
            directory: None,
        }
    }
}
impl From<(PathBuf, File)> for KnownFolder {
    fn from((path, directory): (PathBuf, File)) -> Self {
        Self {
            path,
            directory: Some(directory),
        }
    }
}
pub fn copy_io_error(e: &io::Error) -> io::Error {
    let mut dst = [0];
    let raw = e.raw_os_error();
    if efs_copy_error(raw.is_some(), raw.unwrap_or(0), &mut dst).unwrap() {
        io::Error::from_raw_os_error(dst[0] as i32)
    } else {
        io::Error::new(e.kind(), e.to_string())
    }
}
impl FsRoots {
    pub fn resolve_known_folder(&self, path: &str) -> Answer<PathBuf> {
        let (root, relative) = self.resolve_parts(path)?;
        let mut result = root.path;
        if !relative.is_empty() {
            result.push(relative)
        }
        Ok(result)
    }
    fn resolve_parts(&self, path: &str) -> Answer<(KnownFolder, String)> {
        let mut dest = vec![0; path.len()];
        let span = efs_resolve(path.as_bytes(), &mut dest).unwrap();
        let name = (span >> 32) as usize;
        if span >> 56 == 8 {
            return Err(error(8, path));
        }
        if span >> 56 == 6 {
            return Err(error(6, "TypeError: path has a . or .. part or NUL"));
        }
        let role = &path[..name];
        let resolver = self.known_folder.as_ref().ok_or_else(|| {
            error(
                7,
                "NotSupportedError: well-known folders are unavailable on this host",
            )
        })?;
        let root = resolver(role).map_err(|e| FsError::from_io(role, e))?;
        let status =
            efs_resolver_status(true, root.path.is_absolute(), root.directory.is_some()).unwrap();
        if status > 1 {
            return Err(error(status, root.path.display().to_string()));
        }
        dest.truncate(span as u32 as usize);
        Ok((root, String::from_utf8(dest).unwrap()))
    }
    pub fn create_known(
        &self,
        ctx: &FsContext,
        op: FsOp,
        source: &str,
        destination: Option<&str>,
        data: &[u8],
    ) -> Answer<FsResult> {
        let target = destination.unwrap_or(source);
        let (root, relative) = self.resolve_parts(target)?;
        let (file, physical) = match root.directory {
            Some(file) => (file, root.path),
            None => (
                OpenOptions::new()
                    .read(true)
                    .custom_flags(libc::O_DIRECTORY)
                    .open(&root.path)?,
                root.path.canonicalize()?,
            ),
        };
        let request = efs_known_effect(op as u32).unwrap();
        if request == 1 {
            let at = host::walk(file, &relative, 0, false)?;
            let info = if at.1.is_empty() {
                at.0.metadata()?
            } else {
                std::fs::symlink_metadata(at.entry()?)?
            };
            if efs_locate_next(1, kind(&info), 0).unwrap() != 2 {
                return Err(io::Error::from_raw_os_error(libc::ELOOP).into());
            }
            return Ok(FsResult::Text(
                physical.join(relative).display().to_string(),
            ));
        }
        let input = if request == 2 {
            Some(open_read(ctx.grants, ctx.directories, ctx.roots, source)?)
        } else {
            None
        };
        private_create(op, file, &relative, input, data)
    }
    pub fn guard_known_folders(
        &mut self,
        grants: &GrantSet,
        settings: &[(&'static str, PathBuf)],
        app_roots: &[PathBuf],
    ) -> Option<KnownFolderGuard> {
        let resolve = self.known_folder.take()?;
        let guard = KnownFolderGuard(Arc::new(Mutex::new(Protected {
            entries: Table::new(),
            settings: Table::new(),
            home: self.home.clone(),
        })));
        guard.protect(grants, settings, app_roots);
        let shared = guard.clone();
        self.known_folder = Some(Arc::new(move |name| {
            let mut state = shared.0.lock().unwrap_or_else(|e| e.into_inner());
            state.refresh();
            let refusal =
                efs_guard_lookup(&state.settings.rows, &state.settings.bytes, name.as_bytes())
                    .unwrap();
            if efs_guard_route(true, false, refusal).unwrap() == 4 {
                return Err(io::Error::from_raw_os_error(libc::EACCES));
            }
            let folder = resolve(name)?;
            if efs_guard_route(true, folder.directory.is_some(), refusal).unwrap() == 0 {
                return Ok(folder);
            }
            if efs_resolver_status(true, folder.path.is_absolute(), false).unwrap() == 8 {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "folder path is relative",
                ));
            }
            let mut ids = Vec::new();
            let entries: Vec<_> = state
                .entries
                .indices()
                .map(|at| state.entries.path(at).to_owned())
                .collect();
            for entry in &entries {
                if let Ok(m) = entry.metadata() {
                    ids.extend([m.dev(), m.ino()])
                }
            }
            let (mut file, mut at, tail) = native::reach(
                &folder.path,
                &ids,
                Some(&entries),
                &folder.path.to_string_lossy(),
                1,
            )?;
            let mut rest = tail.as_bytes();
            loop {
                let span = efs_reach_next(rest).unwrap();
                if span == 0 {
                    break;
                }
                let end = (span >> 32) as usize;
                let component = std::str::from_utf8(&rest[span as u32 as usize..end]).unwrap();
                rest = &rest[end..];
                file = host::at(&file, component, libc::O_DIRECTORY, 0)?;
                at.push(component);
            }
            Ok((at, file).into())
        }));
        Some(guard)
    }
}
#[derive(Clone)]
pub struct KnownFolderGuard(Arc<Mutex<Protected>>);
struct Table {
    rows: Vec<u32>,
    bytes: Vec<u8>,
}
impl Table {
    fn new() -> Self {
        Self {
            rows: vec![0; 3],
            bytes: Vec::new(),
        }
    }
    fn insert(&mut self, role: &str, path: &Path) -> usize {
        let text = path.as_os_str().as_bytes();
        loop {
            let at =
                efs_guard_insert(&mut self.rows, &mut self.bytes, role.as_bytes(), text).unwrap();
            assert_ne!(at, u32::MAX);
            if at != 0 {
                return at as usize;
            }
            let used = self.rows[1] as usize;
            if self.rows[0] as usize == (self.rows.len() - 3) / 7 {
                let cap = self.rows[0].max(1) as usize * 2;
                self.rows.resize(3 + 7 * cap, 0);
            }
            let need = used + role.len() + text.len();
            if need > self.bytes.len() {
                self.bytes.resize(need.max(self.bytes.len() * 2), 0);
            }
        }
    }
    fn indices(&self) -> impl Iterator<Item = usize> + use<> {
        (0..self.rows[0] as usize).map(|i| 3 + i * 7)
    }
    fn path(&self, at: usize) -> &Path {
        Path::new(std::ffi::OsStr::from_bytes(
            &self.bytes[self.rows[at + 1] as usize..self.rows[at + 2] as usize],
        ))
    }
}
struct Protected {
    entries: Table,
    settings: Table,
    home: Option<PathBuf>,
}
impl Protected {
    fn refresh(&mut self) {
        for at in self.settings.indices() {
            let links = self.settings.path(at).metadata().map_or(0, |m| m.nlink());
            assert!(efs_guard_refresh(&mut self.settings.rows, at as u32, links).unwrap());
        }
    }
}
impl KnownFolderGuard {
    pub fn protect(
        &self,
        g: &GrantSet,
        settings: &[(&'static str, PathBuf)],
        app_roots: &[PathBuf],
    ) {
        let mut table = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let home = table.home.clone();
        let mut register = |p: &Path| {
            table.entries.insert("", p);
            let (parent, leaf, _) = parts(p);
            if efs_guard_alias(parent.is_some(), leaf.is_some()).unwrap() {
                let alias = realize(parent.unwrap()).join(leaf.unwrap());
                table.entries.insert("", &alias);
            }
        };
        for p in app_roots {
            register(p)
        }
        let home = home.as_deref();
        for grant in g.iter() {
            let Grant::FsWrite(prefix) = grant else {
                continue;
            };
            let text = grants::spelling(prefix);
            match efs_root_target(text.as_bytes(), home.is_some()).unwrap() {
                1 => register(Path::new(&text)),
                6 => register(&home.unwrap().join(&text[6..])),
                _ => {}
            }
        }
        let Protected {
            entries,
            settings: records,
            ..
        } = &mut *table;
        for (role, path) in settings {
            let at = records.insert(role, path);
            for row in entries.indices() {
                let entry = entries.path(row);
                assert!(efs_guard_check(
                    &mut records.rows,
                    at as u32,
                    0,
                    path.as_os_str().as_bytes(),
                    realize(path).as_os_str().as_bytes(),
                    entry.as_os_str().as_bytes(),
                    realize(entry).as_os_str().as_bytes()
                )
                .unwrap());
            }
        }
        table.refresh();
    }
}

impl std::fmt::Debug for FsRoots {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FsRoots")
            .field("home", &self.home)
            .field("bundle", &self.bundle)
            .field("known_folder", &self.known_folder.is_some())
            .finish()
    }
}
