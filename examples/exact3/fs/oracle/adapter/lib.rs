//! Test bridge for Linux and macOS. Only the pinned public value layouts are shared.
//! The executable links no exact-fs rlib from Cargo.
#![allow(dead_code)]
use exact_grants::{Grant, GrantSet};
use std::ffi::CString;
use std::fs::{File, Metadata, OpenOptions};
use std::io::{self, Read, Write};
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

include!(env!("K_BINDINGS"));
include!("types.rs");
mod grants;
mod host;
mod native;
mod roots;
pub use native::open_read;
pub use roots::*;
mod locks;
pub use grants::admit;
mod publish;
use host::*;
pub use locks::*;
pub use publish::*;

pub const RESULT_LIMIT: &str = "storage result exceeds its byte limit";
pub const RESULT_BYTES: usize = 16 << 20;
pub const READ_BYTES: usize = ((RESULT_BYTES - 13) / 4) * 3;
pub const DOCUMENT_PREFIX: &str = "doc:/";
type Answer<T> = Result<T, FsError>;

fn code(e: &io::Error) -> u32 {
    use io::ErrorKind::*;
    match e.kind() {
        NotFound => 1,
        IsADirectory => 2,
        PermissionDenied => 3,
        WouldBlock => 4,
        Unsupported => 5,
        InvalidInput => 6,
        NotADirectory => 7,
        DirectoryNotEmpty => 8,
        AlreadyExists => 9,
        Other => 10,
        Interrupted => 13,
        _ => 0,
    }
}
fn error(n: u32, msg: impl Into<String>) -> FsError {
    let m = msg.into();
    let view = efs_failure_view(n, 0, m.len() as u32).unwrap();
    let payload = view as u32;
    match view >> 32 {
        1 => FsError::Denied {
            capability: grants::CAPABILITIES[payload as usize],
        },
        2 => FsError::NotFound(m),
        3 => FsError::IsDirectory(m),
        4 => FsError::PermissionDenied(m),
        5 => FsError::Locked(m),
        6 => FsError::OutsideRoot(m),
        7 => FsError::Unavailable(m),
        8 => FsError::InvalidArgument(m),
        9 if payload == u32::MAX => FsError::Io(unix_detail(12)),
        _ => FsError::Io(m),
    }
}
impl FsError {
    pub fn failed(s: impl Into<String>) -> Self {
        error(9, s)
    }
    pub fn from_io(ctx: impl std::fmt::Display, e: io::Error) -> Self {
        let (context, detail) = (ctx.to_string(), e.to_string());
        let mut buf = vec![0; context.len() + 2 + detail.len()];
        let n = efs_from_io(context.as_bytes(), detail.as_bytes(), &mut buf).unwrap();
        buf.truncate(n as usize);
        error(
            efs_io_error(code(&e)).unwrap(),
            String::from_utf8(buf).unwrap(),
        )
    }
    pub fn message(&self) -> Option<&str> {
        use FsError::*;
        let msg = match self {
            Denied { .. } => "",
            NotFound(m) | IsDirectory(m) | PermissionDenied(m) | Locked(m) | OutsideRoot(m)
            | Unavailable(m) | InvalidArgument(m) | Io(m) => m.as_str(),
        };
        let n = efs_detail(matches!(self, Denied { .. }), msg.len() as u64).unwrap();
        msg.get(..n as usize)
    }
}
impl std::fmt::Display for FsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Denied { capability } => {
                let family = grants::CAPABILITIES
                    .iter()
                    .position(|v| v == capability)
                    .unwrap_or(0);
                let mut buf = vec![0; capability.len() + 8];
                let n = efs_message(true, true, family as u32, capability.as_bytes(), &mut buf)
                    .unwrap();
                f.write_str(std::str::from_utf8(&buf[..n as usize]).unwrap())
            }
            _ => f.write_str(self.message().unwrap()),
        }
    }
}
impl std::error::Error for FsError {}
impl From<io::Error> for FsError {
    fn from(e: io::Error) -> Self {
        Self::from_io("filesystem", e)
    }
}
impl FsOp {
    pub fn required(self) -> (bool, bool) {
        let mask = efs_required(self as u32).unwrap();
        (mask & 1 != 0, mask & 2 != 0)
    }
    pub fn takes_second_path(self) -> bool {
        efs_second(self as u32).unwrap()
    }
}
impl Default for ResultLimits {
    fn default() -> Self {
        Self {
            bytes: RESULT_BYTES,
        }
    }
}
pub type KnownFolderResolver = Arc<dyn Fn(&str) -> io::Result<KnownFolder> + Send + Sync>;
impl<'a> FsContext<'a> {
    pub fn new(grants: &'a GrantSet) -> Self {
        Self {
            grants,
            directories: None,
            roots: None,
            documents: None,
            locks: None,
            limits: ResultLimits::default(),
        }
    }
    fn flags(&self) -> u32 {
        self.directories.is_some() as u32
            | ((self.roots.is_some_and(|r| r.home.is_some()) as u32) << 1)
            | ((self.roots.is_some_and(|r| r.bundle.is_some()) as u32) << 2)
            | ((self.documents.is_some() as u32) << 3)
            | ((!cfg!(any(target_os = "linux", target_os = "macos", windows)) as u32) << 6)
            | ((self.locks.is_some() as u32) << 4)
            | ((self.roots.is_some_and(|r| r.known_folder.is_some()) as u32) << 5)
    }
}
fn rows(g: &GrantSet, real: bool) -> Vec<u8> {
    let mut rows = Vec::new();
    for grant in g.iter() {
        let (family, p) = match grant {
            Grant::FsRead(p) => (1, p),
            Grant::FsWrite(p) => (2, p),
            Grant::SqliteOpen(p) => (4, p),
            _ => continue,
        };
        let mut prefix = grants::spelling(p);
        if real && efs_root_target(prefix.as_bytes(), false).unwrap() == 1 {
            prefix = realize(Path::new(&prefix)).to_string_lossy().into_owned();
        }
        rows.push(family);
        rows.extend(u32::try_from(prefix.len()).unwrap().to_le_bytes());
        rows.extend(prefix.as_bytes());
    }
    rows
}
fn permissions(g: &GrantSet, path: &str) -> u32 {
    mapped(g, path, false)
}
fn mapped(g: &GrantSet, path: &str, real: bool) -> u32 {
    efs_permit(&rows(g, real), path.as_bytes(), &mut vec![0; path.len()]).unwrap()
}
// K issues all range and publication requests. The adapter only lends
// contiguous windows and moves the requested bytes into the result.
pub fn normalize_windows(s: &str, window: usize) -> Answer<PathBuf> {
    let len = s.len() as u64;
    let mut state = [len, len, 0, len, 0, 0];
    let mut dst = vec![0; s.len()];
    let bytes = s.as_bytes();
    loop {
        let end = state[0] as usize;
        let base = end.saturating_sub(window);
        match efs_normalize_window(
            &mut state,
            base as u64,
            &bytes[base..end],
            bytes.first().copied().unwrap_or(0) as u32,
            len,
        )
        .unwrap()
        {
            1 => {}
            2 => {
                let src = &bytes[state[0] as usize..state[4] as usize];
                let begin = state[3] as usize;
                dst[begin..begin + src.len()].copy_from_slice(src);
            }
            3 => {
                dst.drain(..state[3] as usize);
                return Ok(String::from_utf8(dst).unwrap().into());
            }
            4 => return Ok(s[..1].into()),
            status @ (6 | 8) => {
                // Both diagnostics consist of a K prefix and the verbatim input.
                dst.clear();
                dst.resize(96, 0);
                let n = efs_path_error(status, b"", &mut dst).unwrap();
                dst.truncate(n as usize);
                dst.extend_from_slice(bytes);
                return Err(error(status, String::from_utf8(dst).unwrap()));
            }
            _ => unreachable!("invalid normalization window"),
        }
    }
}

pub fn normalize(s: &str) -> Answer<PathBuf> {
    const WINDOW: usize = 1 << 20;
    if s.len() >= WINDOW {
        return normalize_windows(s, WINDOW);
    }
    let mut dst = vec![0; s.len()];
    let r = efs_normalize(s.as_bytes(), &mut dst).unwrap();
    if r >> 32 != 0 {
        return Err(path_error((r >> 32) as u32, s));
    }
    dst.truncate(r as usize);
    Ok(String::from_utf8(dst).unwrap().into())
}
pub fn is_known_folder(s: &str) -> bool {
    efs_known(s.as_bytes()).unwrap() != 0
}

impl DocumentError {
    pub fn new(kind: DocumentErrorKind) -> Self {
        Self::at(efs_doc_kind(kind as u32).unwrap())
    }
    fn at(n: u32) -> Self {
        use DocumentErrorKind::*;
        Self {
            kind: [
                NotFound,
                PermissionDenied,
                InvalidPath,
                Unsupported,
                IsDirectory,
                NotDirectory,
                DirectoryNotEmpty,
                AlreadyExists,
                ResultLimit,
                Io,
            ][n as usize],
        }
    }
}
impl From<io::Error> for DocumentError {
    fn from(e: io::Error) -> Self {
        Self::at(efs_document_error(code(&e), e.to_string().as_bytes()).unwrap())
    }
}
fn guest(n: u32, path: &str) -> FsError {
    let mut buf = vec![0; path.len() + 64];
    let len = efs_guest(n, path.as_bytes(), &mut buf).unwrap();
    buf.truncate(len as usize);
    error(
        efs_guest_status(n).unwrap(),
        String::from_utf8(buf).unwrap(),
    )
}
pub type DocumentGuard = Arc<dyn Send + Sync>;
pub type Documents =
    dyn Fn(&str, DocumentAccess) -> Result<DocumentLease, DocumentError> + Send + Sync;
#[derive(Clone)]
pub struct DocumentLease {
    layout: [u32; 4],
    dir: Option<Arc<File>>,
    storage: Arc<[u8]>,
    _guard: DocumentGuard,
}
impl DocumentLease {
    fn new(
        tag: u32,
        dir: Option<Arc<File>>,
        relative: String,
        name: String,
        guard: DocumentGuard,
    ) -> Result<Self, DocumentError> {
        let mut layout = [0; 4];
        let mut storage = vec![0; relative.len() + name.len()];
        if !efs_lease_store(
            tag,
            relative.as_bytes(),
            name.as_bytes(),
            &mut layout,
            &mut storage,
        )
        .unwrap()
        {
            return Err(DocumentError::new(DocumentErrorKind::InvalidPath));
        }
        Ok(Self {
            layout,
            dir,
            storage: storage.into(),
            _guard: guard,
        })
    }
    pub fn root(s: String, g: DocumentGuard) -> Result<Self, DocumentError> {
        Self::new(0, None, s, String::new(), g)
    }
    pub fn directory(d: Arc<File>, s: String, g: DocumentGuard) -> Result<Self, DocumentError> {
        Self::new(1, Some(d), s, String::new(), g)
    }
    pub fn selected_file_named(
        d: Arc<File>,
        s: String,
        name: String,
        g: DocumentGuard,
    ) -> Result<Self, DocumentError> {
        Self::new(2, Some(d), s, name, g)
    }
    pub fn selected_file(d: Arc<File>, s: String, g: DocumentGuard) -> Result<Self, DocumentError> {
        Self::selected_file_named(d, s.clone(), s, g)
    }
}
pub fn run(
    g: &GrantSet,
    d: Option<&AppDirectories>,
    op: FsOp,
    p: &str,
    to: Option<&str>,
    data: Option<&[u8]>,
) -> Answer<FsResult> {
    run_with_documents(g, d, None, op, p, to, data)
}
pub fn run_with_documents(
    g: &GrantSet,
    d: Option<&AppDirectories>,
    docs: Option<&Documents>,
    op: FsOp,
    p: &str,
    to: Option<&str>,
    data: Option<&[u8]>,
) -> Answer<FsResult> {
    dispatch(
        &FsContext {
            directories: d,
            documents: docs,
            ..FsContext::new(g)
        },
        op,
        p,
        to,
        data,
        false,
    )
}
pub fn run_with_limits(
    g: &GrantSet,
    d: Option<&AppDirectories>,
    docs: Option<&Documents>,
    limits: ResultLimits,
    op: FsOp,
    p: &str,
    to: Option<&str>,
    data: Option<&[u8]>,
) -> Answer<FsResult> {
    run_with_context(
        &FsContext {
            directories: d,
            documents: docs,
            limits,
            ..FsContext::new(g)
        },
        op,
        p,
        to,
        data,
    )
}
pub fn run_document(
    g: &GrantSet,
    docs: Option<&Documents>,
    op: FsOp,
    p: &str,
    data: Option<&[u8]>,
) -> Answer<FsResult> {
    dispatch(
        &FsContext {
            documents: docs,
            ..FsContext::new(g)
        },
        op,
        p,
        None,
        data,
        true,
    )
}
pub fn copy_document(
    g: &GrantSet,
    d: Option<&AppDirectories>,
    docs: Option<&Documents>,
    p: &str,
    to: &str,
) -> Answer<FsResult> {
    dispatch(
        &FsContext {
            directories: d,
            documents: docs,
            ..FsContext::new(g)
        },
        FsOp::CopyFile,
        p,
        Some(to),
        None,
        true,
    )
}
fn path_error(status: u32, s: &str) -> FsError {
    let mut dst = vec![0; s.len() + 96];
    let n = efs_path_error(status, s.as_bytes(), &mut dst).unwrap();
    dst.truncate(n as usize);
    error(
        if status == 12 { 8 } else { status },
        String::from_utf8(dst).unwrap(),
    )
}
thread_local! {
    static LOAN: std::cell::RefCell<Vec<u64>> = std::cell::RefCell::new(vec![0]);
}
struct Restore;
impl Drop for Restore {
    fn drop(&mut self) {
        LOAN.with(|loan| {
            let mut s = loan.borrow_mut();
            efs_budget(&mut s, 2, 0).unwrap();
            s.pop();
        })
    }
}
fn enter(limit: usize) -> Answer<Restore> {
    LOAN.with(|loan| {
        let mut s = loan.borrow_mut();
        s.push(0);
        if efs_budget(&mut s, 1, limit as u64).unwrap() == u64::MAX {
            s.pop();
            return Err(path_error(12, ""));
        }
        Ok(Restore)
    })
}
fn budget() -> u64 {
    LOAN.with(|loan| efs_budget(&mut loan.borrow_mut(), 0, 0).unwrap())
}
pub fn run_with_context(
    ctx: &FsContext,
    op: FsOp,
    p: &str,
    to: Option<&str>,
    data: Option<&[u8]>,
) -> Answer<FsResult> {
    let _restore = enter(ctx.limits.bytes)?;
    let r = dispatch(ctx, op, p, to, data, false)?;
    let (tag, size) = match &r {
        FsResult::Stat(st) => (
            4,
            efs_stat_size(
                st.size,
                st.modified_ms,
                st.mode,
                st.is_file,
                st.is_directory,
                st.is_symlink,
            )
            .unwrap(),
        ),
        FsResult::Text(s) => (2, efs_quote_size(s.as_bytes()).unwrap()),
        FsResult::Bytes(b) => (1, b.len() as u64),
        FsResult::Names(_) => (3, 0),
        FsResult::Done => (0, 0),
    };
    let status = efs_finish(tag, size, budget()).unwrap();
    if status != 0 {
        return Err(error(status, ""));
    }
    Ok(r)
}
fn dispatch(
    ctx: &FsContext,
    op: FsOp,
    p: &str,
    to: Option<&str>,
    data: Option<&[u8]>,
    direct: bool,
) -> Answer<FsResult> {
    let limit = budget();
    let route = efs_route(
        op as u32,
        efs_namespace(p.as_bytes()).unwrap(),
        to.map_or(0, |d| efs_namespace(d.as_bytes()).unwrap()),
        direct,
    )
    .unwrap();
    let normalized;
    let destination;
    let (p, to) = if route == 6 {
        normalized = normalize(p)?;
        destination = to.map(normalize).transpose()?;
        (
            normalized.to_str().unwrap(),
            destination.as_ref().map(|p| p.to_str().unwrap()),
        )
    } else {
        (p, to)
    };
    let status = efs_dispatch(
        op as u32,
        p.as_bytes(),
        to.unwrap_or("").as_bytes(),
        to.is_some(),
        ctx.flags(),
        permissions(ctx.grants, p),
        to.map_or(0, |t| permissions(ctx.grants, t)),
        limit,
        direct,
    )
    .unwrap();
    if status >= 100 {
        return Err(guest(status - 100, p));
    }
    if status != 0 {
        let target = to.unwrap_or("");
        let mut dst = vec![0; 128 + p.len() + target.len()];
        let n = efs_dispatch_error(
            route,
            status,
            op as u32,
            ctx.flags(),
            p.as_bytes(),
            target.as_bytes(),
            to.is_some(),
            direct,
            &mut dst,
        )
        .unwrap();
        dst.truncate(n as usize);
        return Err(error(status, String::from_utf8(dst).unwrap()));
    }
    let data = data.unwrap_or_default();
    if route == 1 {
        return ctx.roots.unwrap().create_known(ctx, op, p, to, data);
    }
    if route == 4 {
        return ctx
            .locks
            .ok_or_else(|| error(7, p))?
            .unlock(p)
            .map(|_| FsResult::Done)
            .map_err(FsError::failed);
    }
    let dest = to.map(|t| parent(ctx, t, false, 2)).transpose()?;
    if route == 2 {
        let mode = if efs_provider(op as u32, dest.is_some()).unwrap() == 2 {
            DocumentAccess::Write
        } else {
            DocumentAccess::Read
        };
        let lease = ctx.documents.unwrap()(p, mode).map_err(|e| guest(e.kind as u32, p))?;
        let action = efs_lease_request(
            op as u32,
            p.as_bytes(),
            &lease.layout,
            &lease.storage,
            limit,
        )
        .unwrap();
        let relative = std::str::from_utf8(&lease.storage[..lease.layout[1] as usize]).unwrap();
        match action {
            20 => return Ok(FsResult::Names(vec![relative.to_owned()])),
            21 => {
                return Ok(FsResult::Stat(Stat {
                    is_directory: true,
                    is_file: false,
                    size: 0,
                    modified_ms: 0,
                    mode: 0,
                    is_symlink: false,
                }))
            }
            0 | 22 => {}
            _ => return Err(guest(action - 100, p)),
        }
        let root = lease.dir.as_ref().unwrap();
        let source = walk_mode(root.try_clone()?, relative, 0, op == FsOp::Mkdir, 0o777)
            .map_err(|e| guest(DocumentError::from(e).kind as u32, p))?;
        if action == 22 {
            use std::os::unix::ffi::OsStrExt;
            let mut here = PathBuf::new();
            let mut held = None;
            let mut current = None;
            let mut event = 0;
            loop {
                let step: io::Result<u32> = (|| {
                    match event {
                        0 => {}
                        1 => {
                            return Ok(kind(&if source.1.is_empty() {
                                source.0.metadata()?
                            } else {
                                std::fs::symlink_metadata(source.entry()?)?
                            }))
                        }
                        2 => here = file_path(root)?,
                        3 => held = Some(root.metadata()?),
                        4 => current = Some(here.metadata()?),
                        _ => unreachable!(),
                    }
                    Ok(0)
                })();
                let k = step.map_err(|e| guest(DocumentError::from(e).kind as u32, p))?;
                event = efs_locate_next(event, k, 0).unwrap();
                if event >= 100 {
                    return Err(guest(event - 100, p));
                }
                if event == 5 {
                    break;
                }
            }
            let now = current.unwrap();
            let held = held.unwrap();
            let base = here.as_os_str().as_bytes();
            let mut out = vec![0; base.len() + 1 + relative.len()];
            let n = efs_located(
                now.dev(),
                now.ino(),
                held.dev(),
                held.ino(),
                base,
                relative.as_bytes(),
                &mut out,
            )
            .unwrap();
            if n == 0 {
                return Err(guest(0, p));
            }
            if n == u32::MAX {
                return Err(guest(2, p));
            }
            out.truncate(n as usize);
            return Ok(FsResult::Text(String::from_utf8(out).unwrap()));
        }
        let result = execute(ctx, op as u32, &source, dest.as_ref(), data, p, true);
        return result.map_err(|e| {
            let status = match e {
                FsError::NotFound(_) => 2,
                FsError::IsDirectory(_) => 3,
                FsError::PermissionDenied(_) => 4,
                _ => 9,
            };
            let n = efs_doc_failure(status, e.message().unwrap_or("").as_bytes(), dest.is_some())
                .unwrap();
            if n == u32::MAX {
                e
            } else {
                guest(n, p)
            }
        });
    }
    let source = parent(
        ctx,
        p,
        op == FsOp::Mkdir,
        efs_native_operand(op as u32, to.is_some(), false).unwrap(),
    )?;
    execute(ctx, op as u32, &source, dest.as_ref(), data, p, false)
}
pub use host::{digest, perform, read_bounded_file};
pub mod fs_more {
    pub use super::{digest, LockTable};
}
pub fn admit_fs(g: &GrantSet, op: FsOp, p: &Path, to: Option<&Path>) -> Answer<()> {
    for pass in 0..2 {
        let path = if pass == 0 { p.to_owned() } else { realize(p) };
        let dest = to.map(|d| if pass == 0 { d.to_owned() } else { realize(d) });
        let status = efs_admit(
            op as u32,
            mapped(g, &path.to_string_lossy(), pass == 1),
            dest.as_ref()
                .map_or(0, |t| mapped(g, &t.to_string_lossy(), pass == 1)),
            to.is_some(),
        )
        .unwrap();
        if status != 0 {
            return Err(error(status, path.display().to_string()));
        }
    }
    Ok(())
}
fn parts(path: &Path) -> (Option<&Path>, Option<&std::ffi::OsStr>, bool) {
    use std::os::unix::ffi::OsStrExt;
    let bytes = path.as_os_str().as_bytes();
    let mut span = [0; 3];
    let status = efs_host_parts(bytes, &mut span).unwrap();
    let parent =
        (status != 0).then(|| Path::new(std::ffi::OsStr::from_bytes(&bytes[..span[0] as usize])));
    let leaf = (status >= 2)
        .then(|| std::ffi::OsStr::from_bytes(&bytes[span[1] as usize..span[2] as usize]));
    (parent, leaf, status == 3)
}
pub fn realize(path: &Path) -> PathBuf {
    use std::os::unix::ffi::{OsStrExt, OsStringExt};
    let mut existing = path;
    loop {
        let at = existing.canonicalize();
        let (parent, leaf, _) = parts(existing);
        match efs_realize(at.is_ok(), leaf.is_some(), parent.is_some()).unwrap() {
            0 => return path.into(),
            1 => {
                let base = at.unwrap();
                let raw = base.as_os_str().as_bytes();
                let tail = &path.as_os_str().as_bytes()[existing.as_os_str().len()..];
                let mut dst = vec![0; raw.len() + 1 + tail.len()];
                let n = efs_realized(raw, tail, &mut dst).unwrap();
                dst.truncate(n as usize);
                return std::ffi::OsString::from_vec(dst).into();
            }
            _ => existing = parent.unwrap(),
        }
    }
}
pub mod fs {
    pub use super::{
        admit_fs as admit, normalize, open_read, perform, read_bounded_file, realize, run,
        run_with_context, run_with_documents, run_with_limits, FsContext, FsOp, FsResult,
        ResultLimits, Stat, READ_BYTES, RESULT_BYTES, RESULT_LIMIT,
    };
}
pub mod app_fs {
    pub use super::{resolve_sqlite, AppDirectories, AtomicTarget, Staged};
}
pub mod documents {
    pub use super::{
        copy_document, run_document, DocumentAccess, DocumentError, DocumentErrorKind,
        DocumentGuard, DocumentLease, Documents, DOCUMENT_PREFIX,
    };
}
pub mod fs_roots {
    pub use super::{
        copy_io_error, is_known_folder, FsRoots, KnownFolder, KnownFolderGuard, KnownFolderResolver,
    };
}

impl std::fmt::Display for DocumentError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut buf = [0; 48];
        let n = efs_document_display(self.kind as u32, &mut buf).unwrap();
        f.write_str(std::str::from_utf8(&buf[..n as usize]).unwrap())
    }
}
impl std::error::Error for DocumentError {}
