// The caller holds all supplied descriptors and loans for the entire
// synchronous call. Only K requests creation, transfer and release.
include!(concat!(env!("FS_BUILD_DIR"), "/build/fs.rs"));
#[link(name = "kfilesystem", kind = "static")]
unsafe extern "C" {}

use std::ffi::CStr;
use std::io::{self, Write};

pub type Callback<'a> = dyn FnMut(FsIo, &[u8]) -> io::Result<()> + 'a;

fn effect(
    stream: &mut *mut libc::DIR,
    q: FsIo,
    bytes: &mut [u8],
    callback: &mut Callback<'_>,
) -> [u64; 6] {
    let (fd, a, b, c) = (q.fd as i32, q.a as usize, q.b as usize, q.c as usize);
    let mut row = [0; 6];
    let path = |i| CStr::from_bytes_until_nul(&bytes[i..]).unwrap().as_ptr();
    // SAFETY: path validates a terminator. All I/O ranges are checked
    // by slicing and local stat storage lives through the call.
    let result: i64 = unsafe {
        match q.op {
            2 => libc::openat(fd, path(a), b as i32, q.c) as i64,
            3 => libc::close(fd) as i64,
            4 | 5 => {
                let mut s = std::mem::zeroed::<libc::stat>();
                let r = if q.op == 4 {
                    libc::fstatat(fd, path(a), &mut s, b as i32)
                } else {
                    libc::fstat(fd, &mut s)
                };
                if r == 0 {
                    row[2..].copy_from_slice(&[
                        s.st_mode as u64,
                        s.st_size as u64,
                        s.st_dev as u64,
                        s.st_ino,
                    ]);
                }
                r as i64
            }
            6 => libc::mkdirat(fd, path(a), q.b as libc::mode_t) as i64,
            7 => libc::fcntl(fd, libc::F_DUPFD_CLOEXEC, 0) as i64,
            8 => libc::read(fd, bytes[a..a + b].as_mut_ptr().cast(), b) as i64,
            9 => libc::unlinkat(fd, path(a), b as i32) as i64,
            10 => libc::renameat(fd, path(a), b as i32, path(c)) as i64,
            11 => libc::linkat(fd, path(a), b as i32, path(c), q.d as i32) as i64,
            21 => {
                assert!(stream.is_null());
                *stream = libc::fdopendir(fd);
                if stream.is_null() {
                    -1
                } else {
                    0
                }
            }
            12 => {
                assert!(!stream.is_null());
                #[cfg(target_os = "linux")]
                let errno = libc::__errno_location();
                #[cfg(target_os = "macos")]
                let errno = libc::__error();
                *errno = 0;
                let entry = libc::readdir(*stream);
                if entry.is_null() {
                    if *errno != 0 {
                        -1
                    } else {
                        0
                    }
                } else {
                    let name = CStr::from_ptr((*entry).d_name.as_ptr()).to_bytes();
                    bytes[a..a + b][..name.len()].copy_from_slice(name);
                    name.len() as i64
                }
            }
            22 => {
                assert!(!stream.is_null());
                libc::closedir(std::mem::replace(stream, std::ptr::null_mut())) as i64
            }
            13 => libc::write(fd, bytes[a..a + b].as_ptr().cast(), b) as i64,
            14 => libc::flock(fd, a as i32) as i64,
            15 => libc::lseek(fd, a as i64, libc::SEEK_SET),
            16 => libc::ftruncate(fd, a as i64) as i64,
            17 => libc::fsync(fd) as i64,
            18 => {
                let msg = CStr::from_ptr(libc::strerror(fd)).to_bytes();
                bytes[a..a + b][..msg.len()].copy_from_slice(msg);
                msg.len() as i64
            }
            19 | 20 => {
                if callback(q, bytes).is_err() {
                    row[1] = 9000;
                }
                0
            }
            _ => panic!("unknown effect {q:?}"),
        }
    };
    if result < 0 {
        row[1] = io::Error::last_os_error().raw_os_error().unwrap() as u64;
    } else {
        row[0] = result as u64;
    }
    row
}

pub fn run(
    bytes: &mut Vec<u8>,
    mut step: impl FnMut(&[u64], &mut [u8]) -> Result<FsIo, ffi::LaserError>,
    callback: &mut Callback<'_>,
) -> FsIo {
    let mut log = Vec::new();
    let mut trace = std::env::var_os("FS_TRACE").map(|name| {
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(name)
            .unwrap()
    });
    let mut stream: *mut libc::DIR = std::ptr::null_mut();
    let mut pending = None;
    loop {
        let q = pending
            .take()
            .unwrap_or_else(|| step(&log, bytes).expect("K trap, discard session"));
        assert_eq!(q.pos as usize, log.len(), "unconsumed effect");
        if q.op == 0 {
            assert!(stream.is_null());
            if let Some(t) = trace.as_mut() {
                t.write_all(&[0]).unwrap();
            }
            return q;
        }
        assert_eq!(q.err, 10000);
        if q.op == 1 {
            assert!(q.a as usize > bytes.len());
            let capacity = ffi::fs_capacity(bytes.len() as u32, q.a).expect("K capacity");
            bytes.resize(capacity as usize, 0);
            continue;
        }
        let row = effect(&mut stream, q, bytes, callback);
        if let Some(t) = trace.as_mut() {
            // Mark reads into the reusable inventory window for replay.
            let tag = if q.op == 8 && q.c == 1 { 24 } else { q.op as u8 };
            t.write_all(&[tag]).unwrap();
            for x in row {
                t.write_all(&x.to_le_bytes()).unwrap();
            }
            if matches!(q.op, 8 | 12 | 18) {
                t.write_all(&q.a.to_le_bytes()).unwrap();
                t.write_all(&bytes[q.a as usize..][..row[0] as usize])
                    .unwrap();
            }
        }
        log.extend_from_slice(&row);
        if matches!(q.op, 8 | 12) {
            let next = ffi::fs_pump(&q, row[0] as u32, row[1] as u32, bytes).expect("K pump");
            if next.op != 0 {
                pending = Some(next);
            }
        }
    }
}

// Forward the two K spellings through the std::error::Error interface.
struct JsonError(String, String);
impl std::fmt::Debug for JsonError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::fmt::Display for JsonError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.1)
    }
}
impl std::error::Error for JsonError {}

fn terminal(q: FsIo, message: &[u8]) -> io::Error {
    let mut buf = vec![0; 256];
    loop {
        let reply = ffi::fs_terminal(q.err, q.detail, q.c, q.d, message, &mut buf)
            .expect("K terminal diagnostic");
        if reply.op == 1 {
            buf.resize(reply.a as usize, 0);
            continue;
        }
        assert_eq!(reply.err, 0);
        let text = |p: u32, n: u32| {
            std::str::from_utf8(&buf[p as usize..][..n as usize])
                .unwrap()
                .to_owned()
        };
        let debug = text(reply.a, reply.b);
        let kind = match reply.detail {
            0 => return io::Error::other(debug),
            1 => io::ErrorKind::UnexpectedEof,
            2 => io::ErrorKind::InvalidData,
            _ => unreachable!(),
        };
        return io::Error::new(kind, JsonError(debug, text(reply.c, reply.d)));
    }
}

#[derive(Default)]
pub struct Session {
    pub state: ffi::FsSession,
    pub buf: Vec<u8>,
}
impl Session {
    pub fn step(&mut self, line: &[u8], reads: bool, eof: bool) -> io::Result<&[u8]> {
        let q = run(
            &mut self.buf,
            |log, b| {
                ffi::fs_step(
                    &mut self.state,
                    line,
                    log,
                    b,
                    std::process::id(),
                    reads,
                    eof,
                    cfg!(target_os = "macos"),
                )
            },
            &mut |_, _| unreachable!(),
        );
        if q.err != 0 {
            let message = if q.b == 0 {
                &[]
            } else {
                &self.buf[q.a as usize..][..q.b as usize]
            };
            return Err(terminal(q, message));
        }
        Ok(&self.buf[q.a as usize..][..q.b as usize])
    }
}
