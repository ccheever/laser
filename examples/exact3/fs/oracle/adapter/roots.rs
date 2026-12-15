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
        let mut path = root.path;
        if !dest.is_empty() {
            path.push(String::from_utf8(dest).unwrap())
        }
        Ok(path)
    }
    pub fn guard_known_folders(
        &mut self,
        grants: &GrantSet,
        settings: &[(&'static str, PathBuf)],
        app_roots: &[PathBuf],
    ) -> Option<KnownFolderGuard> {
        let resolve = self.known_folder.take()?;
        let guard = KnownFolderGuard(Arc::new(Mutex::new(Protected {
            entries: vec![],
            settings: vec![],
            refused: 0,
            home: self.home.clone(),
        })));
        guard.protect(grants, settings, app_roots);
        let shared = guard.clone();
        self.known_folder = Some(Arc::new(move |name| {
            let mut state = shared.0.lock().unwrap();
            state.refresh();
            if efs_guard_disposition(state.refused, name.as_bytes(), false).unwrap() == 4 {
                return Err(io::Error::from_raw_os_error(libc::EACCES));
            }
            let folder = resolve(name)?;
            if efs_guard_disposition(state.refused, name.as_bytes(), folder.directory.is_some())
                .unwrap()
                == 0
            {
                return Ok(folder);
            }
            if efs_resolver_status(true, folder.path.is_absolute(), false).unwrap() == 8 {
                return Err(io::ErrorKind::InvalidInput.into());
            }
            let mut ids = Vec::new();
            for entry in &state.entries {
                if let Ok(m) = entry.metadata() {
                    ids.extend([m.dev(), m.ino()])
                }
                if let Ok(m) = entry.symlink_metadata() {
                    ids.extend([m.dev(), m.ino()])
                }
            }
            let (mut file, mut at, tail) = native::reach(&folder.path, &ids, Some(&state.entries))
                .map_err(|e| io::Error::other(e.to_string()))?;
            for component in tail.split('/').filter(|part| !part.is_empty()) {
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
struct Protected {
    entries: Vec<PathBuf>,
    settings: Vec<(&'static str, PathBuf)>,
    refused: u32,
    home: Option<PathBuf>,
}
impl Protected {
    fn refresh(&mut self) {
        for (role, file) in &self.settings {
            let links = file.metadata().map_or(0, |m| m.nlink());
            self.refused = efs_protect(
                self.refused,
                efs_role(role.as_bytes()).unwrap(),
                links,
                b"",
                b"",
                b"",
                b"",
            )
            .unwrap();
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
        let mut table = self.0.lock().unwrap();
        let mut entries = app_roots.to_vec();
        for grant in g.iter() {
            let Grant::FsWrite(prefix) = grant else {
                continue;
            };
            let text = grants::spelling(prefix);
            match efs_root_target(text.as_bytes(), table.home.is_some()).unwrap() {
                1 => entries.push(text.into()),
                6 => entries.push(table.home.as_ref().unwrap().join(&text[6..])),
                _ => {}
            }
        }
        let start = entries.len();
        for i in 0..start {
            if let (Some(dir), Some(name)) = (entries[i].parent(), entries[i].file_name()) {
                entries.push(realize(dir).join(name));
            }
        }
        table.entries.extend(entries);
        table.settings.extend_from_slice(settings);
        table.refresh();
        for (role, path) in settings {
            for i in 0..table.entries.len() {
                let entry = &table.entries[i];
                let refusal = efs_protect(
                    table.refused,
                    efs_role(role.as_bytes()).unwrap(),
                    0,
                    path.as_os_str().as_bytes(),
                    realize(path).as_os_str().as_bytes(),
                    entry.as_os_str().as_bytes(),
                    realize(entry).as_os_str().as_bytes(),
                )
                .unwrap();
                table.refused = refusal;
            }
        }
    }
}
