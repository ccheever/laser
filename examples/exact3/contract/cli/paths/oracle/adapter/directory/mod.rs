// Rust ABI and ownership conversions for the generated K entry points.
pub mod host;
use host::{Session, ffi::FsIo};
use std::fs::File;
use std::io;
use std::os::fd::{AsRawFd, FromRawFd};

pub struct Directory(pub File);
pub struct Kind {
    pub directory: bool,
    pub regular: bool,
    pub len: u64,
    pub identity: (u64, u64),
}

fn word(b: &[u8], p: usize) -> u32 {
    u32::from_le_bytes(b[p..p + 4].try_into().unwrap())
}
pub fn span(b: &[u8], p: u32) -> &[u8] {
    let n = word(b, p as usize) as usize;
    &b[p as usize + 4..][..n]
}
fn text(b: &[u8], p: u32) -> &str {
    std::str::from_utf8(span(b, p)).unwrap()
}

#[derive(Default)]
pub struct Call<'a> {
    pub op: u32,
    pub fd: i32,
    pub arg: u32,
    pub limit: u64,
    pub name: &'a str,
    pub aux: &'a str,
    pub data: &'a [u8],
    pub token: &'a str,
}
impl Call<'_> {
    pub fn dispatch(&self, session: &mut Session, cb: &mut host::Callback<'_>) -> io::Result<FsIo> {
        let mut failure = None;
        let q = host::run(
            &mut session.buf,
            |log, b| {
                host::ffi::fs_api(
                    &mut session.state,
                    self.op,
                    self.fd as u32,
                    self.arg,
                    self.limit,
                    self.name.as_bytes(),
                    self.aux.as_bytes(),
                    self.data,
                    self.token.as_bytes(),
                    log,
                    b,
                    std::process::id(),
                    cfg!(target_os = "macos"),
                )
            },
            &mut |q, b| {
                cb(q, b).map_err(|e| {
                    failure = Some(e);
                    io::Error::other("callback")
                })
            },
        );
        match q.err {
            0 => Ok(q),
            9000 => Err(failure.unwrap()),
            n if n > 10000 => Err(io::Error::other(text(&session.buf, q.detail).to_owned())),
            n => Err(io::Error::from_raw_os_error(n as i32)),
        }
    }
    pub fn run(&self, session: &mut Session) -> io::Result<FsIo> {
        self.dispatch(session, &mut |_, _| unreachable!())
    }
    fn scalar(&self) -> io::Result<FsIo> {
        self.run(&mut Session::default())
    }
    fn file(&self) -> io::Result<File> {
        let fd = self.scalar()?.fd;
        // SAFETY: successful file operations transfer a new descriptor.
        Ok(unsafe { File::from_raw_fd(fd as i32) })
    }
}
fn pair(q: FsIo) -> (u64, u64) {
    (
        u64::from(q.a) | (u64::from(q.b) << 32),
        u64::from(q.c) | (u64::from(q.d) << 32),
    )
}

pub fn refuse(message: impl Into<String>) -> io::Error {
    let message = message.into();
    let mut s = Session::default();
    let q = Call {
        op: 20,
        name: &message,
        ..Call::default()
    }
    .run(&mut s)
    .unwrap();
    io::Error::other(text(&s.buf, q.a).to_owned())
}
pub fn identity(file: &File) -> io::Result<(u64, u64)> {
    Call {
        op: 8,
        fd: file.as_raw_fd(),
        ..Call::default()
    }
    .scalar()
    .map(pair)
}
pub fn lock_exclusive(file: &File) -> io::Result<()> {
    Call {
        op: 12,
        fd: file.as_raw_fd(),
        ..Call::default()
    }
    .scalar()
    .map(drop)
}

impl Directory {
    fn call<'a>(&self, op: u32, name: &'a str, arg: u32) -> Call<'a> {
        Call {
            op,
            fd: self.0.as_raw_fd(),
            name,
            arg,
            ..Call::default()
        }
    }
    pub fn root(path: &str, create: bool) -> io::Result<Self> {
        Call {
            op: 1,
            name: path,
            arg: create as u32,
            ..Call::default()
        }
        .file()
        .map(Self)
    }
    pub fn child(&self, leaf: &str, create: bool) -> io::Result<Self> {
        self.call(2, leaf, create as u32).file().map(Self)
    }
    pub fn parent(&self, relative: &str, create: bool) -> io::Result<(Self, String)> {
        let mut s = Session::default();
        let q = self.call(3, relative, create as u32).run(&mut s)?;
        // SAFETY: parent returns a fresh descriptor on success.
        Ok((
            Self(unsafe { File::from_raw_fd(q.fd as i32) }),
            text(&s.buf, q.a).to_owned(),
        ))
    }
    pub fn file(&self, leaf: &str, flags: i32) -> io::Result<File> {
        self.call(4, leaf, flags as u32).file()
    }
    pub fn read(&self, leaf: &str) -> io::Result<Vec<u8>> {
        self.read_bounded(leaf, usize::MAX)
    }
    pub fn read_bounded(&self, leaf: &str, max_bytes: usize) -> io::Result<Vec<u8>> {
        let mut s = Session::default();
        let q = Call {
            limit: max_bytes as u64,
            ..self.call(5, leaf, 0)
        }
        .run(&mut s)?;
        Ok(span(&s.buf, q.a).to_vec())
    }
    pub fn names(&self) -> io::Result<Vec<String>> {
        self.names_bounded(usize::MAX).map(|p| p.0)
    }
    pub fn names_bounded(&self, limit: usize) -> io::Result<(Vec<String>, bool)> {
        let mut s = Session::default();
        let q = self
            .call(
                6,
                "",
                host::ffi::fs_directory_bound(limit as u64).expect("K name limit"),
            )
            .run(&mut s)?;
        Ok((
            (0..q.b)
                .map(|i| text(&s.buf, word(&s.buf, (q.a + 4 * i) as usize)).to_owned())
                .collect(),
            q.c != 0,
        ))
    }
    pub fn kind(&self, leaf: &str) -> io::Result<Kind> {
        let q = self.call(7, leaf, 0).scalar()?;
        Ok(Kind {
            directory: q.detail == 1,
            regular: q.detail == 2,
            len: q.limit,
            identity: pair(q),
        })
    }
    pub fn unlink(&self, leaf: &str) -> io::Result<()> {
        self.call(9, leaf, 0).scalar().map(drop)
    }
    pub fn remove_dir(&self, leaf: &str) -> io::Result<()> {
        self.call(9, leaf, 1).scalar().map(drop)
    }
    pub fn link(&self, from: &str, to: &str) -> io::Result<()> {
        Call {
            aux: to,
            ..self.call(10, from, self.0.as_raw_fd() as u32)
        }
        .scalar()
        .map(drop)
    }
    pub fn rename(&self, from: &str, target: &Self, to: &str) -> io::Result<()> {
        Call {
            aux: to,
            ..self.call(11, from, target.0.as_raw_fd() as u32)
        }
        .scalar()
        .map(drop)
    }
    pub fn write(
        &self,
        leaf: &str,
        bytes: &[u8],
        immutable: bool,
        token: &str,
    ) -> io::Result<&'static str> {
        self.write_checked(leaf, bytes, immutable, token, || Ok(()))
    }
    pub fn write_checked(
        &self,
        leaf: &str,
        bytes: &[u8],
        immutable: bool,
        token: &str,
        before: impl FnOnce() -> io::Result<()>,
    ) -> io::Result<&'static str> {
        self.publish(leaf, bytes, immutable as u32, token, before)
    }
    pub fn write_cached(
        &self,
        leaf: &str,
        bytes: &[u8],
        token: &str,
        before: impl FnOnce() -> io::Result<()>,
    ) -> io::Result<&'static str> {
        self.publish(leaf, bytes, 3, token, before)
    }
    fn publish(
        &self,
        leaf: &str,
        data: &[u8],
        flags: u32,
        token: &str,
        before: impl FnOnce() -> io::Result<()>,
    ) -> io::Result<&'static str> {
        let mut s = Session::default();
        let mut once = Some(before);
        let q = Call {
            data,
            token,
            ..self.call(13, leaf, flags)
        }
        .dispatch(&mut s, &mut |_, _| once.take().unwrap()())?;
        match text(&s.buf, q.a) {
            "written" => Ok("written"),
            "present" => Ok("present"),
            _ => unreachable!(),
        }
    }
    pub fn visit_files(
        &self,
        prefix: &str,
        visit: &mut impl FnMut(&str, &Directory, &str) -> io::Result<()>,
    ) -> io::Result<()> {
        self.call(14, prefix, 0)
            .dispatch(&mut Session::default(), &mut |q, b| {
                // SAFETY: K retains the open directory for the callback. Suppress
                // Rust drop here because the borrow never transfers ownership.
                let dir =
                    std::mem::ManuallyDrop::new(Self(unsafe { File::from_raw_fd(q.fd as i32) }));
                visit(text(b, q.a), &dir, text(b, q.b))
            })
            .map(drop)
    }
}

mod walk;
pub use walk::DirectoryWalk;
