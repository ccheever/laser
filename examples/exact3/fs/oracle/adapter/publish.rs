use super::*;
#[derive(Clone, Debug)]
pub struct AppDirectories {
    pub(crate) roots: Arc<Vec<Option<File>>>,
    paths: Arc<Vec<PathBuf>>,
}
pub(crate) fn app_error(p: &str) -> FsError {
    let mut detail = [0; 96];
    let n = efs_app_error(p.as_bytes(), &mut detail).unwrap();
    error(6, std::str::from_utf8(&detail[..n as usize]).unwrap())
}
impl AppDirectories {
    pub fn new(a: impl AsRef<Path>, b: impl AsRef<Path>, c: impl AsRef<Path>) -> Answer<Self> {
        Self::open([a.as_ref(), b.as_ref(), c.as_ref()], false)
    }
    pub fn snapshot(a: impl AsRef<Path>, b: impl AsRef<Path>, c: impl AsRef<Path>) -> Answer<Self> {
        Self::open([a.as_ref(), b.as_ref(), c.as_ref()], true)
    }
    fn open(paths: [&Path; 3], snapshot: bool) -> Answer<Self> {
        let mut roots = Vec::new();
        let mut physical = Vec::new();
        for p in paths {
            if efs_snapshot(p.is_absolute(), snapshot, 0).unwrap() != 0 {
                return Err(error(8, "filesystem: app directory must be absolute"));
            }
            let opened = OpenOptions::new()
                .read(true)
                .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW)
                .open(p.components().as_path());
            match opened {
                Ok(f) => {
                    physical.push(p.canonicalize()?);
                    roots.push(Some(f));
                }
                Err(e) => {
                    if efs_snapshot(true, snapshot, efs_io_error(code(&e)).unwrap()).unwrap() != 0 {
                        return Err(e.into());
                    }
                    physical.push(p.into());
                    roots.push(None);
                }
            }
        }
        Ok(Self {
            roots: Arc::new(roots),
            paths: Arc::new(physical),
        })
    }
    pub(crate) fn root(&self, p: &str) -> Answer<File> {
        let index = efs_app_root(p.as_bytes(), false).unwrap();
        if index == 0 {
            return Err(app_error(p));
        }
        Ok(self.roots[index as usize - 1]
            .as_ref()
            .ok_or_else(|| io::Error::from_raw_os_error(libc::ENOENT))?
            .try_clone()?)
    }
    fn checked(&self, g: &GrantSet, p: &str, mask: u32) -> Answer<Parent> {
        let status = efs_single(p.as_bytes(), permissions(g, p), mask).unwrap();
        if status == 6 {
            return Err(app_error(p));
        }
        if status != 0 {
            return Err(error(status, p));
        }
        let par = walk(self.root(p)?, p, efs_offset(p.as_bytes()).unwrap(), false)?;
        if mask != 1 {
            par.leaf()
                .map_err(|_| error(9, "filesystem: operation needs a path below the app root"))?;
        }
        Ok(par)
    }
    pub fn prepare_atomic(&self, g: &GrantSet, p: &str) -> Answer<AtomicTarget> {
        Ok(AtomicTarget(self.checked(g, p, 2)?))
    }
    pub fn stage(&self, g: &GrantSet, p: &str) -> Answer<Staged> {
        let mut staged = Staged::new(self.checked(g, p, 2)?);
        staged.drive(0, true, false, b"", || Ok(()))?;
        Ok(staged)
    }
    pub fn open_file(&self, g: &GrantSet, p: &str) -> Answer<File> {
        let f = self.checked(g, p, 1)?.open()?;
        let status = efs_step(19, 4, 0, kind(&f.metadata()?)).unwrap();
        if status != 26 {
            return Err(error(9, "filesystem: read needs a regular file"));
        }
        Ok(f)
    }
    pub fn read_capped(&self, g: &GrantSet, p: &str, cap: u64) -> Answer<Vec<u8>> {
        self.read_bounded(g, p, cap, &|| false)
    }
    pub fn read_bounded(
        &self,
        g: &GrantSet,
        p: &str,
        cap: u64,
        cancel: &dyn Fn() -> bool,
    ) -> Answer<Vec<u8>> {
        Ok(read_bounded_file(self.open_file(g, p)?, cap, cancel)?)
    }
    pub fn publish_file(&self, g: &GrantSet, p: &str, source: &Path) -> Answer<bool> {
        let target = self.checked(g, p, 2)?;
        let mut state = [0; 4];
        use std::os::unix::ffi::OsStrExt;
        let bytes = source.as_os_str().as_bytes();
        let mut span = [0; 3];
        let mut from = None;
        let mut reason = 0;
        let mut file = None;
        let mut event = 0;
        let leaf = |span: [u32; 3]| -> io::Result<&str> {
            std::str::from_utf8(&bytes[span[1] as usize..span[2] as usize])
                .map_err(|_| io::ErrorKind::InvalidInput.into())
        };
        loop {
            let answer: io::Result<u32> = (|| {
                match event {
                    0 => {}
                    1 => file = Some(target.open()?),
                    11 => return Ok(kind(&file.take().unwrap().metadata()?)),
                    2 => {
                        reason = efs_publish_source(bytes, &mut span).unwrap();
                        return Ok(reason);
                    }
                    13 => {
                        let path =
                            Path::new(std::ffi::OsStr::from_bytes(&bytes[..span[0] as usize]));
                        from = Some(
                            OpenOptions::new()
                                .read(true)
                                .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW)
                                .open(path)?,
                        );
                        return Ok(reason);
                    }
                    3 => {
                        file = Some(at(
                            from.as_ref().unwrap(),
                            leaf(span)?,
                            libc::O_NONBLOCK,
                            0,
                        )?)
                    }
                    12 => return Ok(kind(&file.as_ref().unwrap().metadata()?)),
                    4 => file.take().unwrap().sync_all()?,
                    5 => rename(from.as_ref().unwrap(), leaf(span)?, &target.0, &target.1)?,
                    6 => target.0.sync_all()?,
                    7 => from.as_ref().unwrap().sync_all()?,
                    _ => unreachable!(),
                }
                Ok(0)
            })();
            let err = answer
                .as_ref()
                .err()
                .map_or(0, |e| efs_io_error(code(e)).unwrap());
            event = efs_transfer(
                &mut state,
                event,
                err,
                answer.as_ref().copied().unwrap_or(0),
            )
            .unwrap();
            match event {
                8 => return Ok(state[2] != 0),
                9 => return Err(answer.unwrap_err().into()),
                14..=17 => {
                    let mut buf = [0; 96];
                    let n = efs_publish_diagnostic(event, &mut buf).unwrap();
                    return Err(error(
                        state[3],
                        String::from_utf8(buf[..n as usize].to_vec()).unwrap(),
                    ));
                }
                _ => {}
            }
        }
    }
}
pub(crate) fn rename(a: &File, name: &str, b: &File, dest: &str) -> io::Result<()> {
    let (from, to) = (c(name)?, c(dest)?);
    check(unsafe { libc::renameat(a.as_raw_fd(), from.as_ptr(), b.as_raw_fd(), to.as_ptr()) })
}
pub struct AtomicTarget(pub(crate) Parent);
impl AtomicTarget {
    pub fn extended(mut self, suffix: &str) -> Self {
        let mut dst = vec![0; self.0 .1.len() + suffix.len() + 1];
        let n = efs_extend(self.0 .1.as_bytes(), suffix.as_bytes(), &mut dst).unwrap();
        dst.truncate(n as usize);
        self.0 .1 = String::from_utf8(dst).unwrap();
        self
    }
    pub fn write(self, data: &[u8]) -> Answer<()> {
        Staged::new(self.0).drive(0, false, false, data, || Ok(()))
    }
}
pub struct Staged {
    target: Parent,
    state: [u32; 4],
    temp: String,
    file: Option<File>,
}
impl Staged {
    fn new(target: Parent) -> Self {
        Self {
            target,
            state: [0; 4],
            temp: String::new(),
            file: None,
        }
    }
    pub fn write_all(&mut self, bytes: &[u8]) -> Answer<()> {
        Ok(self
            .file
            .as_mut()
            .ok_or_else(|| error(9, "staged file already published"))?
            .write_all(bytes)?)
    }
    pub fn publish(self) -> Answer<()> {
        self.publish_if(|| Ok(()))
    }
    pub fn publish_if(mut self, f: impl FnOnce() -> Answer<()>) -> Answer<()> {
        self.drive(4, true, false, b"", f)
    }
    fn drive(
        &mut self,
        mut event: u32,
        staged: bool,
        exclusive: bool,
        data: &[u8],
        admit: impl FnOnce() -> Answer<()>,
    ) -> Answer<()> {
        let mut admit = Some(admit);
        let mut failure = None;
        loop {
            let answer: Answer<()> = (|| {
                match event {
                    0 | 4 | 14 => {}
                    1 => {
                        let kind = kind(&self.target.open()?.metadata()?);
                        if efs_step(19, 4, 0, kind).unwrap() != 26 {
                            return Err(error(9, "write needs a regular file"));
                        }
                    }
                    2 => {
                        let mut random = [0; 16];
                        let n = efs_entropy(false, false, random.len() as u32).unwrap();
                        let result = getrandom::fill(&mut random[..n as usize]);
                        if efs_entropy(true, result.is_err(), n).unwrap() != 0 {
                            return Err(error(9, result.unwrap_err().to_string()));
                        }
                        let mut name = [0; 47];
                        let n = efs_temp(&random, staged, &mut name).unwrap();
                        self.temp = String::from_utf8(name[..n as usize].to_vec()).unwrap();
                    }
                    3 => {
                        self.file = Some(at(
                            &self.target.0,
                            &self.temp,
                            libc::O_WRONLY | libc::O_CREAT | libc::O_EXCL,
                            0o600,
                        )?)
                    }
                    5 => self.write_all(data)?,
                    6 => self.file.as_ref().unwrap().sync_all()?,
                    7 => admit.take().unwrap()()?,
                    8 | 13 => drop(self.file.take()),
                    9 => rename(&self.target.0, &self.temp, &self.target.0, &self.target.1)?,
                    10 => {
                        let dir = self.target.0.as_raw_fd();
                        let a = c(&self.temp)?;
                        let b = c(&self.target.1)?;
                        // Both names and the held parent remain live until the call returns.
                        #[cfg(target_os = "linux")]
                        let rc = unsafe {
                            libc::renameat2(
                                dir,
                                a.as_ptr(),
                                dir,
                                b.as_ptr(),
                                libc::RENAME_NOREPLACE,
                            )
                        };
                        #[cfg(target_os = "macos")]
                        let rc = unsafe {
                            libc::renameatx_np(dir, a.as_ptr(), dir, b.as_ptr(), libc::RENAME_EXCL)
                        };
                        check(rc)?;
                    }
                    11 => self.target.0.sync_all()?,
                    12 => {
                        drop(self.file.take());
                        let name = c(&self.temp)?;
                        check(unsafe {
                            libc::unlinkat(self.target.0.as_raw_fd(), name.as_ptr(), 0)
                        })?;
                    }
                    _ => unreachable!(),
                }
                Ok(())
            })();
            let err = match &answer {
                Ok(()) => 0,
                Err(FsError::NotFound(_)) => 2,
                Err(FsError::PermissionDenied(_)) => 4,
                Err(_) => 9,
            };
            let next = efs_atomic(&mut self.state, staged, exclusive, event, err).unwrap();
            if self.state[1] != 0 && failure.is_none() {
                failure = answer.err();
            }
            match next {
                0 | 4 => return Ok(()),
                15 => return Err(failure.unwrap()),
                16 => return Err(error(9, "invalid staging transition")),
                _ => event = next,
            }
        }
    }
}
impl Drop for Staged {
    fn drop(&mut self) {
        if self.state[2] != 0 {
            drop(self.drive(14, true, false, b"", || Ok(())));
        }
    }
}
pub fn resolve_sqlite(g: &GrantSet, d: Option<&AppDirectories>, p: &str) -> Answer<PathBuf> {
    if !p.starts_with("app:") {
        let path = normalize(p)?;
        if permissions(g, path.to_str().unwrap()) & 4 == 0 {
            return Err(error(11, p));
        }
        let real = realize(&path);
        if mapped(g, &real.to_string_lossy(), true) & 4 == 0 {
            return Err(error(11, p));
        }
        return Ok(real);
    }
    if permissions(g, p) & 4 == 0 {
        return Err(error(11, p));
    }
    let d = d.ok_or_else(|| error(9, "app directories are not configured"))?;
    let parent = d.checked(g, p, 4)?;
    let index = efs_app_root(p.as_bytes(), false).unwrap() as usize - 1;
    let mut dst = vec![0; p.len()];
    let n = gr_path(p.as_bytes(), &mut dst).unwrap();
    let canonical = &dst[..n as usize];
    let rel = &canonical[efs_offset(canonical).unwrap() as usize + 1..];
    let physical = d.paths[index].join(std::str::from_utf8(rel).unwrap());
    let a = physical.parent().unwrap().metadata()?;
    let b = parent.0.metadata()?;
    let leaf = match std::fs::symlink_metadata(parent.entry()?) {
        Ok(m) => kind(&m),
        Err(e) if e.kind() == io::ErrorKind::NotFound => 0,
        Err(e) => return Err(e.into()),
    };
    match efs_sqlite(a.dev(), a.ino(), b.dev(), b.ino(), leaf).unwrap() {
        0 => {}
        6 => return Err(error(6, "filesystem: app directory was replaced")),
        _ if leaf == 3 => return Err(io::Error::from_raw_os_error(libc::ELOOP).into()),
        _ => return Err(error(9, "filesystem: database is not a regular file")),
    }
    Ok(physical)
}

// Oracle entry for create_below. A caller supplies the already admitted
// directory handle, exactly as at the private Unix boundary.
pub fn private_create(
    op: FsOp,
    mut dir: File,
    path: &str,
    mut src: Option<File>,
    data: &[u8],
) -> Answer<FsResult> {
    let mut state = [0; 4];
    let mut event = 0;
    let mut out = None;
    loop {
        let part = &path[state[1] as usize..state[2] as usize];
        let result: Answer<u32> = (|| {
            match event {
                0 => {}
                1 => {
                    let name = c(part)?;
                    check(unsafe { libc::mkdirat(dir.as_raw_fd(), name.as_ptr(), 0o700) })?;
                }
                2 | 8 => dir = at(&dir, part, libc::O_DIRECTORY, 0)?,
                3 => {
                    return Ok(kind(
                        &src.as_ref().ok_or_else(|| error(9, path))?.metadata()?,
                    ))
                }
                4 => {
                    out = Some(at(
                        &dir,
                        part,
                        libc::O_WRONLY | libc::O_CREAT | libc::O_EXCL,
                        0o600,
                    )?)
                }
                5 => {
                    io::copy(src.as_mut().unwrap(), out.as_mut().unwrap())?;
                }
                6 => out.as_mut().unwrap().write_all(data)?,
                7 => Staged::new(Parent(dir.try_clone()?, part.into())).drive(
                    0,
                    false,
                    true,
                    data,
                    || Ok(()),
                )?,
                _ => unreachable!(),
            }
            Ok(0)
        })();
        event = efs_create_io(
            &mut state,
            path.as_bytes(),
            op as u32,
            event,
            if result.is_err() { 9 } else { 0 },
            result.as_ref().copied().unwrap_or(0),
        )
        .unwrap();
        if event == 0 {
            return Ok(FsResult::Done);
        }
        if event >= 100 {
            return Err(result
                .err()
                .unwrap_or_else(|| error(event - 100, "filesystem: copy needs a regular file")));
        }
    }
}
