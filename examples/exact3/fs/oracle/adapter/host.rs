use super::*;
pub(crate) fn unix_detail(reason: u32) -> String {
    let mut dst = [0; 96];
    let n = efs_unix_detail(reason, &mut dst).unwrap();
    String::from_utf8(dst[..n as usize].to_vec()).unwrap()
}
const LOAN: usize = 1 << 20;
fn decode(mut bytes: &[u8], trim: bool) -> String {
    let mut state = [0u64; 2];
    let mut output = Vec::new();
    let mut buffer = vec![0; bytes.len().min(LOAN + 3) * 3];
    while !bytes.is_empty() {
        let until = bytes.len().min(LOAN);
        let chunk = &bytes[..bytes.len().min(until + 3)];
        let span = efs_decode_part(chunk, until as u32, trim, &mut state, &mut buffer).unwrap();
        assert_ne!(span, u64::MAX);
        output.extend_from_slice(&buffer[..span as u32 as usize]);
        bytes = &bytes[(span >> 32) as usize..];
    }
    output.truncate(state[1] as usize);
    String::from_utf8(output).unwrap()
}
fn numeric(mut data: &[u8]) -> std::borrow::Cow<'_, [u8]> {
    if data.len() <= LOAN {
        return data.into();
    }
    let mut state = [0; 2];
    let mut compact = vec![0; 21];
    while !data.is_empty() {
        let until = data.len().min(LOAN);
        let chunk = &data[..data.len().min(until + 3)];
        let n = efs_decimal_part(chunk, until as u32, &mut state, &mut compact).unwrap();
        if n == u32::MAX {
            return Vec::new().into();
        }
        data = &data[n as usize..];
    }
    compact.truncate(state[0] as usize);
    compact.into()
}
fn argument(bytes: &[u8]) -> String {
    if bytes.len() > LOAN {
        return decode(bytes, true);
    }
    let mut decoded = vec![0; bytes.len() * 3];
    let span = efs_argument(bytes, &mut decoded).unwrap();
    assert_ne!(span, u64::MAX);
    decoded.truncate((span >> 32) as usize);
    decoded.drain(..span as u32 as usize);
    String::from_utf8(decoded).unwrap()
}
// Read the kernel's current spelling only when the operation requests it.
#[cfg(target_os = "linux")]
pub(crate) fn file_path(file: &File) -> io::Result<PathBuf> {
    std::fs::read_link(format!("/proc/self/fd/{}", file.as_raw_fd()))
}
#[cfg(target_os = "macos")]
pub(crate) fn file_path(file: &File) -> io::Result<PathBuf> {
    use std::os::unix::ffi::OsStrExt;
    let mut buffer = [0u8; libc::PATH_MAX as usize];
    // The fd is held and F_GETPATH writes at most PATH_MAX bytes.
    check(unsafe { libc::fcntl(file.as_raw_fd(), libc::F_GETPATH, buffer.as_mut_ptr()) })?;
    let end = buffer.iter().position(|&b| b == 0).unwrap_or(buffer.len());
    Ok(PathBuf::from(std::ffi::OsStr::from_bytes(&buffer[..end])))
}
#[cfg(target_os = "linux")]
pub(crate) fn directory_path(dir: &File) -> io::Result<PathBuf> {
    Ok(PathBuf::from(format!("/proc/self/fd/{}", dir.as_raw_fd())))
}
#[cfg(target_os = "macos")]
pub(crate) fn directory_path(dir: &File) -> io::Result<PathBuf> {
    file_path(dir)
}
// The third field is the K reason for a missing leaf.
pub(crate) struct Parent(pub File, pub String, pub u32);
pub(crate) fn c(s: &str) -> io::Result<CString> {
    Ok(CString::new(s)?)
}
pub(crate) fn check(n: i32) -> io::Result<()> {
    if n < 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}
pub(crate) fn at(dir: &File, s: &str, flags: i32, mode: u32) -> io::Result<File> {
    let name = c(s)?;
    // The parent and terminated single component remain live. A successful
    // openat transfers its new descriptor to File exactly once.
    unsafe {
        let fd = libc::openat(
            dir.as_raw_fd(),
            name.as_ptr(),
            flags | libc::O_NOFOLLOW | libc::O_CLOEXEC,
            mode,
        );
        check(fd)?;
        Ok(File::from_raw_fd(fd))
    }
}
fn mkdir(dir: &File, s: &str, mode: u32) -> io::Result<()> {
    let name = c(s)?;
    check(unsafe { libc::mkdirat(dir.as_raw_fd(), name.as_ptr(), mode as libc::mode_t) })
}
fn directory(dir: &File, part: &str, create: bool, mode: u32) -> io::Result<File> {
    let mut event = efs_directory_step(0, 0, create).unwrap();
    loop {
        let response = match event {
            1 => mkdir(dir, part, mode).map(|_| None),
            2 => at(dir, part, libc::O_DIRECTORY, 0).map(Some),
            _ => unreachable!(),
        };
        let status = response.as_ref().err().map_or(0, |e| code(e).max(1));
        event = efs_directory_step(event, status, create).unwrap();
        match event {
            0 => return Ok(response?.unwrap()),
            3 => return Err(response.unwrap_err()),
            _ => {}
        }
    }
}
pub(crate) fn walk(dir: File, path: &str, cursor: u32, create: bool) -> io::Result<Parent> {
    walk_mode(dir, path, cursor, create, 0o700)
}
pub(crate) fn walk_mode(
    mut dir: File,
    path: &str,
    mut cursor: u32,
    create: bool,
    mode: u32,
) -> io::Result<Parent> {
    loop {
        let span = efs_walk(path.as_bytes(), cursor).unwrap();
        if span == u64::MAX {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let (a, b) = (span as u32 as usize, (span >> 32) as usize);
        if a >= b {
            return Ok(Parent(dir, path[b..a].into(), 9));
        }
        let end = b as u32;
        let part = &path[a..b];
        dir = directory(&dir, part, create, mode)?;
        cursor = end;
    }
}
pub(crate) fn parent(ctx: &FsContext, p: &str, create: bool, family: u32) -> Answer<Parent> {
    let ns = efs_namespace(p.as_bytes()).unwrap();
    let mut parent = namespace_parent(ctx, p, create, family, ns)?;
    parent.2 = efs_below_reason(ns).unwrap();
    Ok(parent)
}
fn namespace_parent(
    ctx: &FsContext,
    p: &str,
    create: bool,
    family: u32,
    ns: u32,
) -> Answer<Parent> {
    let root = match ns {
        1 => ctx.directories.ok_or_else(|| error(7, p))?.root(p)?,
        3 | 4 => {
            let r = ctx.roots.ok_or_else(|| error(7, p))?;
            let path = if ns == 3 {
                &r.home
            } else {
                &r.bundle
            };
            OpenOptions::new()
                .read(true)
                .custom_flags(libc::O_DIRECTORY)
                .open(path.as_ref().ok_or_else(|| error(7, p))?)?
        }
        0 => return native::native_parent(ctx, p, family, create),
        _ => return Err(error(7, "unsupported namespace")),
    };
    Ok(walk(root, p, efs_offset(p.as_bytes()).unwrap(), create)?)
}
pub(crate) fn kind(m: &Metadata) -> u32 {
    if m.is_file() {
        1
    } else if m.is_dir() {
        2
    } else if m.is_symlink() {
        3
    } else {
        4
    }
}
impl Parent {
    pub(crate) fn leaf(&self) -> Answer<&str> {
        if self.1.is_empty() {
            return Err(error(9, unix_detail(self.2)));
        }
        Ok(&self.1)
    }
    pub(crate) fn open(&self) -> io::Result<File> {
        if self.1.is_empty() {
            return self.0.try_clone();
        }
        at(&self.0, &self.1, libc::O_NONBLOCK, 0)
    }
    pub(crate) fn entry(&self) -> io::Result<PathBuf> {
        Ok(directory_path(&self.0)?.join(&self.1))
    }
}
pub fn read_bounded_file(
    mut file: File,
    cap: u64,
    cancel: &dyn Fn() -> bool,
) -> io::Result<Vec<u8>> {
    let mut state = [0; 4];
    let mut event = 0;
    let mut dst = Vec::new();
    let mut failure = None;
    loop {
        let reply: io::Result<(u32, u64)> = match event {
            0 => Ok((0, 0)),
            1 => file.metadata().map(|m| (kind(&m), m.len())),
            2 => Ok((0, cancel() as u64)),
            3 => {
                let pos = state[1] as usize;
                dst.resize(pos + state[2] as usize, 0);
                file.read(&mut dst[pos..]).map(|n| (0, n as u64))
            }
            4 => {
                dst.truncate(state[1] as usize);
                return Ok(dst);
            }
            5 => {
                return Err(failure.unwrap_or_else(|| match state[3] {
                    12 => io::Error::other(unix_detail(12)),
                    13 => io::Error::new(io::ErrorKind::Interrupted, unix_detail(22)),
                    _ => io::Error::other(unix_detail(23)),
                }))
            }
            _ => unreachable!(),
        };
        let (kind, n, err) = match reply {
            Ok((k, n)) => (k, n, 0),
            Err(e) => {
                let status = efs_io_error(code(&e)).unwrap();
                failure = Some(e);
                (0, 0, status)
            }
        };
        event = efs_read(&mut state, cap, event, err, kind, n).unwrap();
    }
}
pub fn digest(mut f: File, alg: &str) -> Result<String, String> {
    let size = efs_algorithm(&alg.as_bytes()[..alg.len().min(LOAN)]).unwrap();
    if size == 0 && alg.len() > LOAN {
        let mut buf = vec![0; 64];
        let n = efs_digest_error(b"", &mut buf).unwrap() as usize;
        buf.truncate(n);
        buf.extend_from_slice(alg.as_bytes());
        for chunk in buf[n..].chunks_mut(LOAN) {
            assert_eq!(efs_digest_part(chunk).unwrap() as usize, chunk.len());
        }
        return Err(String::from_utf8(buf).unwrap());
    }
    if size == 0 {
        let mut buf = vec![0; alg.len() + 64];
        let n = efs_digest_error(alg.as_bytes(), &mut buf).unwrap();
        buf.truncate(n as usize);
        return Err(String::from_utf8(buf).unwrap());
    }
    let mut state = [0, size, 0, 0];
    let (mut h, mut wide, mut text) = ([0; 26], [0; 25], [0; 128]);
    let mut event = efs_stream(&mut state, 0, 0, b"", &mut h, &mut wide, &mut text).unwrap();
    let mut block = vec![0; state[2] as usize];
    loop {
        let read = f.read(&mut block);
        let err = read.as_ref().err().map_or(0, |e| code(e).max(1));
        let n = read.as_ref().copied().unwrap_or_default();
        event = efs_stream(
            &mut state,
            event,
            err,
            &block[..n],
            &mut h,
            &mut wide,
            &mut text,
        )
        .unwrap();
        match event {
            1 => continue,
            2 => return Ok(String::from_utf8(text[..state[2] as usize].to_vec()).unwrap()),
            _ => {
                return Err(read
                    .err()
                    .map_or_else(|| "digest refused".into(), |e| e.to_string()))
            }
        }
    }
}
fn names(source: &Parent, limit: u64, doc: bool) -> io::Result<FsResult> {
    let dir = if doc && !source.1.is_empty() {
        directory(&source.0, &source.1, false, 0)?
    } else {
        source.open()?
    };
    collect_names(std::fs::read_dir(directory_path(&dir)?)?, limit)
}
fn collect_names(entries: std::fs::ReadDir, limit: u64) -> io::Result<FsResult> {
    let mut data = Vec::new();
    let mut starts = vec![0];
    let mut used = 0;
    for entry in entries {
        let name = decode(entry?.file_name().as_encoded_bytes(), false);
        let i = starts.len() - 1;
        starts.push(0);
        data.resize(data.len() + name.len(), 0);
        used = efs_append_name(
            &mut starts,
            &mut data,
            i as u32,
            used,
            limit,
            name.as_bytes(),
        )
        .unwrap();
        if used == u64::MAX {
            return Err(io::Error::other(unix_detail(12)));
        }
    }
    let mut order = vec![0; starts.len() - 1];
    if !efs_sort_names(&mut order, &starts, &data).unwrap() {
        return Err(io::Error::other(unix_detail(21)));
    }
    Ok(FsResult::Names(
        order
            .into_iter()
            .map(|i| {
                String::from_utf8(
                    data[starts[i as usize] as usize..starts[i as usize + 1] as usize].to_vec(),
                )
                .unwrap()
            })
            .collect(),
    ))
}
fn stat(m: &Metadata, doc: bool, lstat: bool) -> FsResult {
    let modified = m
        .modified()
        .ok()
        .and_then(|v| v.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_millis() as u64);
    FsResult::Stat(Stat {
        is_file: m.is_file(),
        is_directory: m.is_dir(),
        is_symlink: m.is_symlink(),
        mode: efs_mode_bits(m.mode()).unwrap(),
        size: efs_stat_bytes(m.len(), doc, m.is_dir()).unwrap(),
        modified_ms: efs_modified(modified, lstat).unwrap(),
    })
}
pub(crate) fn execute(
    ctx: &FsContext,
    op: u32,
    source: &Parent,
    dest: Option<&Parent>,
    data: &[u8],
    path: &str,
    doc: bool,
) -> Answer<FsResult> {
    let mut event = 0;
    let mut file = None;
    let mut meta = None;
    let mut target = None;
    let mut result = FsResult::Done;
    let limit = budget();
    let mode_input = numeric(if matches!(op, 13 | 14 | 17) {
        data
    } else {
        b""
    });
    match efs_leaf_check(
        op,
        doc,
        !source.1.is_empty(),
        ctx.locks.is_some(),
        &mode_input,
    )
    .unwrap()
    {
        0 => {}
        1 => {
            let m = std::fs::symlink_metadata(source.entry()?);
            let k = m.as_ref().map_or(0, kind);
            let e = m
                .as_ref()
                .err()
                .map_or(0, |e| if code(e) == 0 { 10 } else { code(e) });
            let check = efs_doc_atomic(k, e).unwrap();
            if check != 0 {
                return Err(guest(check - 100, path));
            }
        }
        7 => return Err(error(7, unix_detail(17))),
        8 => return Err(error(8, unix_detail(op))),
        _ => return Err(error(9, unix_detail(source.2))),
    }
    let arg = argument(if op == 15 || op == 16 { data } else { b"" });
    let failed = |e: io::Error| {
        if doc {
            guest(DocumentError::from(e).kind as u32, path)
        } else {
            e.into()
        }
    };
    loop {
        let k = meta.as_ref().map_or(0, kind);
        event = efs_step(op, event, 0, k).unwrap();
        match event {
            0 => return Ok(result),
            1 => file = Some(source.open().map_err(failed)?),
            2 | 3 => {
                let flags = libc::O_WRONLY
                    | libc::O_CREAT
                    | libc::O_NONBLOCK
                    | if event == 3 { libc::O_APPEND } else { 0 };
                file = Some(
                    at(
                        &source.0,
                        source.leaf()?,
                        flags,
                        efs_open_mode(op, doc).unwrap(),
                    )
                    .map_err(failed)?,
                );
            }
            4 | 14 => meta = Some(file.as_ref().unwrap().metadata().map_err(failed)?),
            5 => target.as_ref().or(file.as_ref()).unwrap().set_len(0)?,
            6 => file.as_mut().unwrap().write_all(data)?,
            7 => {
                result = FsResult::Bytes(
                    read_bounded_file(file.take().unwrap(), efs_limit(limit).unwrap(), &|| false)
                        .map_err(failed)?,
                )
            }
            8 => {
                result = FsResult::Text(
                    digest(file.take().unwrap(), &arg)
                        .map_err(|e| error(9, format!("filesystem: {e}")))?,
                )
            }
            9 => result = stat(meta.as_ref().unwrap(), doc, false),
            10 => AtomicTarget(Parent(source.0.try_clone()?, source.leaf()?.into(), source.2)).write(data)?,
            11 => {
                let mode = efs_mode(&mode_input).unwrap();
                if mode == u32::MAX {
                    return Err(error(8, unix_detail(14)));
                }
                check(unsafe {
                    libc::fchmod(file.as_ref().unwrap().as_raw_fd(), mode as libc::mode_t)
                })?;
            }
            12 => {
                let f = at(
                    &source.0,
                    source.leaf()?,
                    libc::O_RDWR | libc::O_CREAT,
                    0o644,
                )?;
                let ms = efs_timeout(&mode_input).unwrap();
                let id = ctx
                    .locks
                    .ok_or_else(|| error(7, path))?
                    .lock(f, Duration::from_millis(ms))
                    .map_err(|e| {
                        error(
                            efs_lock_error(e.as_bytes()).unwrap(),
                            format!("filesystem: {e}"),
                        )
                    })?;
                result = handle(id);
            }
            15 => {
                let to = dest.ok_or_else(|| error(9, path))?;
                let f = at(
                    &to.0,
                    to.leaf()?,
                    libc::O_WRONLY | libc::O_CREAT | libc::O_NONBLOCK,
                    0o600,
                )?;
                let a = meta.as_ref().unwrap();
                let b = f.metadata()?;
                let err = efs_copy(kind(a), kind(&b), a.dev(), a.ino(), b.dev(), b.ino()).unwrap();
                if err != 0 {
                    let mut dst = [0; 64];
                    let n = efs_copy_detail(&mut dst).unwrap();
                    return Err(error(err, std::str::from_utf8(&dst[..n as usize]).unwrap()));
                }
                target = Some(f);
            }
            16 => {
                io::copy(file.as_mut().unwrap(), target.as_mut().unwrap())?;
            }
            17 => result = names(source, limit, doc).map_err(failed)?,
            18 => {
                if !source.1.is_empty() {
                    directory(&source.0, &source.1, true, efs_open_mode(5, doc).unwrap())
                        .map_err(failed)?;
                }
            }
            19 => {
                source.leaf()?;
                remove(source, doc)?;
            }
            20 => {
                let to = dest.ok_or_else(|| error(9, path))?;
                rename(&source.0, source.leaf()?, &to.0, to.leaf()?)?;
            }
            21 => {
                if matches!(efs_namespace(path.as_bytes()).unwrap(), 3 | 4) {
                    return Ok(FsResult::Text(
                        file_path(file.as_ref().unwrap())?
                            .to_string_lossy()
                            .into_owned(),
                    ));
                }
                let mut buf = vec![0; path.len()];
                let n = gr_path(path.as_bytes(), &mut buf).unwrap();
                if n == u32::MAX {
                    return Err(error(8, path));
                }
                buf.truncate(n as usize);
                result = FsResult::Text(String::from_utf8(buf).unwrap())
            }
            22 => {
                source.leaf()?;
                result = stat(&std::fs::symlink_metadata(source.entry()?)?, doc, true);
            }
            23 => {
                source.leaf()?;
                result = FsResult::Text(
                    std::fs::read_link(source.entry()?)?
                        .to_string_lossy()
                        .into_owned(),
                );
            }
            24 => {
                let name = c(source.leaf()?)?;
                let mode = efs_access_mode(&mode_input).unwrap();
                if mode > u32::MAX as u64 {
                    return Err(error(8, unix_detail(13)));
                }
                if std::fs::symlink_metadata(source.entry()?)?.is_symlink() {
                    return Err(io::Error::from_raw_os_error(libc::ELOOP).into());
                }
                check(unsafe {
                    libc::faccessat(
                        source.0.as_raw_fd(),
                        name.as_ptr(),
                        mode as i32,
                        libc::AT_EACCESS | libc::AT_SYMLINK_NOFOLLOW,
                    )
                })?;
            }
            25 => {
                let name = c(source.leaf()?)?;
                let link = c(&arg).map_err(|_| error(9, unix_detail(15)))?;
                check(unsafe {
                    libc::symlinkat(link.as_ptr(), source.0.as_raw_fd(), name.as_ptr())
                })?;
            }
            103 if doc => return Err(guest(4, path)),
            103 => {
                return Err(FsError::from_io(
                    unix_detail(if op == 9 { 24 } else { 19 }),
                    io::Error::from_raw_os_error(libc::EISDIR),
                ))
            }
            n if n >= 100 => return Err(error(n - 100, path)),
            _ => return Err(error(7, "unsupported host request")),
        }
    }
}
fn remove(source: &Parent, doc: bool) -> Answer<()> {
    if doc {
        let m = std::fs::symlink_metadata(source.entry()?)?;
        return match efs_remove(kind(&m), true).unwrap() {
            1 => Ok(std::fs::remove_file(source.entry()?)?),
            2 => Ok(std::fs::remove_dir(source.entry()?)?),
            _ => Err(error(9, "cannot remove document")),
        };
    }
    remove_entry(&source.0, &c(source.leaf()?)?).map(|_| ())
}
fn batch(dir: &File) -> io::Result<Vec<CString>> {
    use std::os::unix::ffi::OsStrExt;
    std::fs::read_dir(directory_path(&dir)?)?
        .take(256)
        .map(|entry| Ok(CString::new(entry?.file_name().as_bytes())?))
        .collect()
}
fn remove_entry(parent: &File, leaf: &CString) -> Answer<bool> {
    // K owns the stack pointer and batch cursor. Each frame borrows a
    // kernel descriptor and the current readdir batch from this table.
    type Handles = (Option<File>, Vec<CString>);
    let mut handles: Vec<Handles> = vec![(None, Vec::new())];
    let mut stack = vec![0u32; 7];
    let mut event = 0;
    loop {
        let d = stack[0] as usize;
        let mut count = 0;
        let mut same = false;
        let result: io::Result<()> = (|| {
            match event {
                0 => {}
                1 | 4 | 5 => {
                    let (p, name) = if d == 0 {
                        (parent, leaf)
                    } else {
                        let prev = &handles[d - 1];
                        (
                            prev.0.as_ref().unwrap(),
                            &prev.1[stack[3 + (d - 1) * 4 + 2] as usize],
                        )
                    };
                    if event == 1 {
                        // Both handles stay live through this no-follow call.
                        let fd = unsafe {
                            libc::openat(
                                p.as_raw_fd(),
                                name.as_ptr(),
                                libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC,
                            )
                        };
                        check(fd)?;
                        handles[d].0 = Some(unsafe { File::from_raw_fd(fd) });
                    } else {
                        let flags = if event == 4 { libc::AT_REMOVEDIR } else { 0 };
                        check(unsafe { libc::unlinkat(p.as_raw_fd(), name.as_ptr(), flags) })?;
                    }
                }
                2 | 6 => {
                    let entries = batch(handles[d].0.as_ref().unwrap())?;
                    count = entries.len() as u32;
                    if event == 6 {
                        same = entries == handles[d].1
                    } else {
                        handles[d].1 = entries
                    }
                }
                11 => {
                    stack.resize(3 + 4 * (d + 2), 0);
                    handles.push((None, Vec::new()));
                }
                12 => {
                    drop(handles.pop());
                }
                _ => unreachable!(),
            }
            Ok(())
        })();
        let err = result
            .as_ref()
            .err()
            .map_or(0, |e| efs_io_error(code(e)).unwrap());
        event = efs_remove_drive(&mut stack, event, err, count, same).unwrap();
        match event {
            7 => return Ok(true),
            8 => return Ok(false),
            9 => return Err(io::Error::from_raw_os_error(libc::ENOTEMPTY).into()),
            10 => return Err(error(9, "invalid removal request")),
            n if n >= 100 => return Err(result.unwrap_err().into()),
            _ => {}
        }
    }
}

pub fn perform(
    locks: Option<&LockTable>,
    op: FsOp,
    path: &Path,
    destination: Option<&Path>,
    data: Option<&[u8]>,
) -> Answer<FsResult> {
    use std::fs as disk;
    use std::os::unix::{ffi::OsStrExt, fs::PermissionsExt};
    let data = data.unwrap_or_default();
    let (parent, leaf, unicode) = parts(path);
    let failed = |e| FsError::from_io(path.display(), e);
    let invalid = |status| {
        let mut buf = [0; 80];
        let n = efs_perform_message(op as u32, parent.is_some(), &mut buf).unwrap();
        error(status, std::str::from_utf8(&buf[..n as usize]).unwrap())
    };
    let text = argument(if matches!(op, FsOp::Digest | FsOp::Symlink) {
        data
    } else {
        b""
    });
    let arg = text.as_str();
    let mode_input = numeric(if matches!(op, FsOp::Access | FsOp::Chmod | FsOp::Flock) {
        data
    } else {
        b""
    });
    let request = efs_perform(
        op as u32,
        destination.is_some(),
        locks.is_some(),
        leaf.is_some() && (op != FsOp::AtomicWriteFile || unicode),
        parent.is_some(),
    )
    .unwrap();
    match request {
        1 => {
            let f = OpenOptions::new()
                .read(true)
                .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW)
                .open(path)
                .map_err(failed)?;
            return read_bounded_file(f, efs_limit(budget()).unwrap(), &|| false)
                .map(FsResult::Bytes)
                .map_err(failed);
        }
        2 => disk::write(path, data).map_err(failed)?,
        3 => OpenOptions::new()
            .append(true)
            .create(true)
            .open(path)
            .and_then(|mut f| f.write_all(data))
            .map_err(failed)?,
        8 => {
            return digest(File::open(path).map_err(failed)?, arg)
                .map(FsResult::Text)
                .map_err(|e| FsError::failed(format!("{}: {e}", path.display())))
        }
        9 => return Ok(stat(&disk::metadata(path).map_err(failed)?, false, false)),
        10 => AtomicTarget(Parent(
            File::open(parent.unwrap())?,
            leaf.unwrap().to_str().unwrap().into(),
            9,
        ))
        .write(data)?,
        11 => {
            let mode = efs_mode(&mode_input).unwrap();
            if mode == u32::MAX {
                return Err(invalid(8));
            }
            disk::set_permissions(path, disk::Permissions::from_mode(mode)).map_err(failed)?;
        }
        12 => {
            let f = OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .truncate(false)
                .open(path)
                .map_err(failed)?;
            return locks
                .unwrap()
                .lock(f, Duration::from_millis(efs_timeout(&mode_input).unwrap()))
                .map(handle)
                .map_err(|e| {
                    error(
                        efs_lock_error(e.as_bytes()).unwrap(),
                        format!("{}: {e}", path.display()),
                    )
                });
        }
        13 => locks
            .unwrap()
            .unlock(&path.to_string_lossy())
            .map_err(FsError::failed)?,
        16 => {
            disk::copy(path, destination.unwrap()).map_err(failed)?;
        }
        17 => {
            return collect_names(disk::read_dir(path).map_err(failed)?, budget()).map_err(failed)
        }
        18 => disk::create_dir_all(path).map_err(failed)?,
        19 => {
            let dir = match File::open(parent.unwrap()) {
                Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(FsResult::Done),
                f => f?,
            };
            let name = CString::new(leaf.unwrap().as_bytes())
                .map_err(|e| FsError::failed(format!("filesystem: {e}")))?;
            remove_entry(&dir, &name)?;
        }
        20 => disk::rename(path, destination.unwrap()).map_err(failed)?,
        21 => {
            return Ok(FsResult::Text(
                path.canonicalize()
                    .map_err(failed)?
                    .to_string_lossy()
                    .into_owned(),
            ))
        }
        22 => {
            return Ok(stat(
                &disk::symlink_metadata(path).map_err(failed)?,
                false,
                false,
            ))
        }
        23 => {
            return Ok(FsResult::Text(
                disk::read_link(path)
                    .map_err(failed)?
                    .to_string_lossy()
                    .into_owned(),
            ))
        }
        24 => {
            let mode = efs_access_mode(&mode_input).unwrap();
            if mode > u32::MAX as u64 {
                return Err(invalid(8));
            }
            let name = CString::new(path.as_os_str().as_bytes())
                .map_err(|e| FsError::failed(format!("{}: {e}", path.display())))?;
            check(unsafe {
                libc::faccessat(libc::AT_FDCWD, name.as_ptr(), mode as i32, libc::AT_EACCESS)
            })
            .map_err(failed)?;
        }
        25 => std::os::unix::fs::symlink(arg, path).map_err(failed)?,
        status => return Err(invalid(status - 100)),
    }
    Ok(FsResult::Done)
}
