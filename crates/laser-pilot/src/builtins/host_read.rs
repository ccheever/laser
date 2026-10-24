//! @ref LLP 0007#build-8-streaming-input--2026-10-24 — pinned Pilot reads follow P45, including symlink expansion
use super::filesystem::{error, io_error as io};
use crate::value::Value as Error;
use std::os::{
    raw::{c_char, c_int},
    unix::{
        ffi::OsStrExt,
        io::{AsRawFd, FromRawFd},
    },
};
use std::{collections::VecDeque, ffi::CString, fs::File, io::Read, path::Path, sync::Arc};

// These are libc ABI constants, not Rust ErrorKind discriminants.
#[cfg(any(target_os = "macos", target_os = "ios"))]
const FLAGS: (c_int, c_int, c_int, c_int) = (0x100, 0x100000, 0x1000000, 62);
#[cfg(any(
    all(
        any(target_os = "linux", target_os = "android"),
        any(target_arch = "x86", target_arch = "x86_64")
    ),
    all(target_os = "linux", target_arch = "riscv64")
))]
const FLAGS: (c_int, c_int, c_int, c_int) = (0x20000, 0x10000, 0x80000, 40);
#[cfg(all(
    any(target_os = "linux", target_os = "android"),
    any(target_arch = "arm", target_arch = "aarch64")
))]
const FLAGS: (c_int, c_int, c_int, c_int) = (0x8000, 0x4000, 0x80000, 40);
#[cfg(not(any(
    target_os = "macos",
    target_os = "ios",
    all(
        any(target_os = "linux", target_os = "android"),
        any(
            target_arch = "x86",
            target_arch = "x86_64",
            target_arch = "arm",
            target_arch = "aarch64"
        )
    ),
    all(target_os = "linux", target_arch = "riscv64")
)))]
compile_error!("native host directory resolution requires a supported Unix openat ABI");
// Darwin O_SEARCH and Linux O_PATH require search permission, not directory
// read permission. O_DIRECTORY still prevents O_PATH from pinning a symlink.
#[cfg(any(target_os = "macos", target_os = "ios"))]
const SEARCH: c_int = 0x40000000;
#[cfg(any(target_os = "linux", target_os = "android"))]
const SEARCH: c_int = 0x200000;
#[cfg(any(target_os = "macos", target_os = "ios"))]
const AT_FDCWD: c_int = -2;
#[cfg(any(target_os = "linux", target_os = "android"))]
const AT_FDCWD: c_int = -100;
#[cfg(any(target_os = "macos", target_os = "ios"))]
const NONBLOCK: c_int = 4;
#[cfg(any(target_os = "linux", target_os = "android"))]
const NONBLOCK: c_int = 0x800;
unsafe extern "C" {
    fn openat(fd: c_int, name: *const c_char, flags: c_int, ...) -> c_int;
    fn faccessat(fd: c_int, name: *const c_char, mode: c_int, flags: c_int) -> c_int;
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    fn sysconf(name: c_int) -> std::os::raw::c_long;
    fn readlinkat(fd: c_int, name: *const c_char, buf: *mut c_char, size: usize) -> isize;
}
#[derive(Clone, Debug)]
pub struct Dir {
    pub root: Arc<File>,
    pub path: std::path::PathBuf,
}
impl PartialEq for Dir {
    fn eq(&self, other: &Self) -> bool {
        self.path == other.path
    }
}
impl PartialOrd for Dir {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.path
            .as_os_str()
            .as_bytes()
            .partial_cmp(other.path.as_os_str().as_bytes())
    }
}
fn open(parent: &File, name: &[u8], directory: bool) -> std::io::Result<File> {
    let name = CString::new(name)?;
    // Each syscall sees exactly one component. Never reopen a checked path by name.
    let fd = unsafe {
        openat(
            parent.as_raw_fd(),
            name.as_ptr(),
            FLAGS.0
                | FLAGS.2
                | if directory {
                    FLAGS.1 | SEARCH
                } else {
                    NONBLOCK
                },
        )
    };
    if fd < 0 {
        Err(std::io::Error::last_os_error())
    } else {
        Ok(unsafe { File::from_raw_fd(fd) })
    }
}
pub fn read_dir(path: &str) -> Result<Dir, Error> {
    if !Path::new(path).is_absolute() {
        return Err(error(3));
    }
    let path = std::fs::canonicalize(path).map_err(io)?;
    // The canonical spelling is used only at acquisition and to interpret absolute
    // symlinks. Pin it with a no-follow walk so acquisition cannot reopen a swapped link.
    let fd = unsafe { openat(AT_FDCWD, b"/\0".as_ptr().cast(), FLAGS.1 | FLAGS.2 | SEARCH) };
    if fd < 0 {
        return Err(io(std::io::Error::last_os_error()));
    }
    let mut root = unsafe { File::from_raw_fd(fd) };
    for part in path
        .as_os_str()
        .as_bytes()
        .split(|b| *b == b'/')
        .filter(|p| !p.is_empty())
    {
        root = open(&root, part, true).map_err(io)?;
    }
    Ok(Dir {
        root: Arc::new(root),
        path,
    })
}
fn relative(name: &str) -> Result<String, Error> {
    if name.starts_with('/') || name.contains('\0') || name.contains('\\') {
        return Err(error(3));
    }
    let mut parts = vec![];
    for part in name.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if parts.pop().is_none() {
                    return Err(error(3));
                }
            }
            _ => parts.push(part),
        }
    }
    Ok(parts.join("/"))
}
fn link(parent: &File, name: &[u8]) -> std::io::Result<Vec<u8>> {
    let name = CString::new(name)?;
    let mut text = vec![0u8; 256];
    loop {
        let n = unsafe {
            readlinkat(
                parent.as_raw_fd(),
                name.as_ptr(),
                text.as_mut_ptr().cast(),
                text.len(),
            )
        };
        if n < 0 {
            return Err(std::io::Error::last_os_error());
        }
        if (n as usize) < text.len() {
            text.truncate(n as usize);
            return Ok(text);
        }
        text.resize(text.len() * 2, 0);
    }
}
fn symlink_limit() -> usize {
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    {
        // Darwin's _SC_SYMLOOP_MAX; -1 means indeterminate.
        let limit = unsafe { sysconf(120) };
        if limit > 0 { limit as usize } else { 32 }
    }
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        40
    }
}
pub fn read(base: &Dir, name: &str) -> Result<Vec<u8>, Error> {
    let mut bytes = vec![];
    regular(resolve(base, name)?)?
        .read_to_end(&mut bytes)
        .map_err(io)?;
    Ok(bytes)
}
pub fn resolve(base: &Dir, name: &str) -> Result<File, Error> {
    resolve_at(base, name).map(|(file, _)| file)
}
pub fn resolve_at(base: &Dir, name: &str) -> Result<(File, std::path::PathBuf), Error> {
    let relative = relative(name)?;
    let mut todo: VecDeque<Vec<u8>> = relative
        .as_bytes()
        .split(|b| *b == b'/')
        .map(<[u8]>::to_vec)
        .collect();
    let mut dirs = vec![base.root.clone()];
    let mut resolved = base.path.clone();
    let mut links = 0;
    let limit = symlink_limit();
    while let Some(part) = todo.pop_front() {
        if part.is_empty() || part == b"." {
            continue;
        }
        if part == b".." {
            if dirs.len() == 1 {
                return Err(error(3));
            }
            dirs.pop();
            resolved.pop();
            continue;
        }
        let parent = dirs.last().unwrap();
        match open(parent, &part, !todo.is_empty()) {
            Ok(file) => {
                if !todo.is_empty() {
                    dirs.push(Arc::new(file));
                    resolved.push(std::ffi::OsStr::from_bytes(&part));
                    continue;
                }
                resolved.push(std::ffi::OsStr::from_bytes(&part));
                return Ok((file, resolved));
            }
            Err(e) => {
                // A symlink is inspected, never followed by openat. Replacing it
                // between these calls can change the text, but cannot grant authority.
                let mut target = match link(parent, &part) {
                    Ok(t) => t,
                    Err(_) => return Err(io(e)),
                };
                links += 1;
                if links > limit {
                    return Err(io(std::io::Error::from_raw_os_error(FLAGS.3)));
                }
                // Pilot falls back to reading a dangling leaf rather than
                // classifying its unresolvable target as an escape. F_OK only
                // probes existence; successful reads still use our no-follow walk.
                let name = CString::new(part).map_err(|e| io(e.into()))?;
                if unsafe { faccessat(parent.as_raw_fd(), name.as_ptr(), 0, 0) } < 0 {
                    return Err(io(std::io::Error::last_os_error()));
                }
                if target.starts_with(b"/") {
                    let root = base.path.as_os_str().as_bytes();
                    if root == b"/" {
                        target.remove(0);
                    } else if target == root {
                        target.clear();
                    } else if target.starts_with(root) && target.get(root.len()) == Some(&b'/') {
                        target.drain(..root.len() + 1);
                    } else {
                        // An absolute link may spell a host alias (/var vs /private/var).
                        // Canonicalization only produces a relative name; that name is
                        // still walked from our descriptor, never opened absolutely.
                        let resolved = std::fs::canonicalize(std::ffi::OsStr::from_bytes(&target))
                            .map_err(io)?;
                        target = resolved
                            .strip_prefix(&base.path)
                            .map_err(|_| error(3))?
                            .as_os_str()
                            .as_bytes()
                            .to_vec();
                    }
                    dirs.truncate(1);
                    resolved = base.path.clone();
                }
                for component in target.split(|b| *b == b'/').rev() {
                    todo.push_front(component.to_vec());
                }
            }
        }
    }
    // Empty names and links to a directory retain the host's read-directory error.
    open(dirs.last().unwrap(), b".", false)
        .map(|file| (file, resolved))
        .map_err(io)
}
pub fn regular(file: File) -> Result<File, Error> {
    let meta = file.metadata().map_err(io)?;
    if meta.is_dir() {
        return Err(super::filesystem::directory_error());
    }
    if !meta.is_file() {
        return Err(super::filesystem::message_error("not a regular file"));
    }
    Ok(file)
}
