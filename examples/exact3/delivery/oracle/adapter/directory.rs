use crate::{Error, Result};
use delivery_k::collection as k;
#[cfg(unix)]
use rustix::fs::{self as at, AtFlags, Dir, Mode, OFlags};
use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::io;
use std::path::Path;
#[cfg(not(unix))]
use std::{fs, path::PathBuf};

pub(crate) struct Directory {
    #[cfg(unix)]
    file: File,
    #[cfg(not(unix))]
    path: PathBuf,
}

#[cfg(unix)]
fn flags(kind: u32, write: bool) -> (OFlags, Mode) {
    let bits = k::del_dir_flags(kind, write).unwrap();
    let mut flags = OFlags::RDONLY;
    for (bit, flag) in [
        (1, OFlags::WRONLY),
        (2, OFlags::RDWR),
        (4, OFlags::DIRECTORY),
        (8, OFlags::NOFOLLOW),
        (16, OFlags::CLOEXEC),
        (32, OFlags::NONBLOCK),
        (64, OFlags::CREATE),
        (128, OFlags::EXCL),
    ] {
        if bits & bit != 0 {
            flags |= flag;
        }
    }
    (flags, Mode::from_raw_mode((bits >> 8).try_into().expect("K returned an invalid file mode")))
}

fn io_only(e: Error) -> io::Error {
    match e {
        Error::Io(e) => e,
        _ => unreachable!(),
    }
}

impl Directory {
    #[cfg(not(unix))]
    fn checked_path(&self) -> io::Result<&Path> {
        checked_ancestors(&self.path)
    }

    fn perform(
        kind: u32,
        parent: Option<&Self>,
        name: &OsStr,
        to: Option<&Self>,
        dest: &OsStr,
        write: bool,
    ) -> Result<(Option<Self>, Option<File>)> {
        let (mut op, mut status) = (0, 0);
        let mut error = None;
        let (mut directory, mut file) = (None, None);
        #[cfg(not(unix))]
        let (mut path, mut target) = (PathBuf::from(name), PathBuf::new());
        loop {
            op = k::del_dir_request(kind, op, status, cfg!(unix)).unwrap();
            match op {
                10 => return Ok((directory, file)),
                11 => return Ok((None, None)),
                12 => return Err(error.unwrap()),
                13 => return Err(Error::SyncDirectory(io_only(error.unwrap()))),
                14 => return Err(invalid("delivery directory must not be a symlink")),
                _ => {}
            }
            let answer = (|| -> Result<u32> {
                #[cfg(unix)]
                {
                    let (flags, mode) = flags(op, write);
                    let fd = || &parent.unwrap().file;
                    match op {
                        1 => {
                            directory = Some(Self {
                                file: at::open(name, flags, mode).map_err(io::Error::from)?.into(),
                            })
                        }
                        2 => {
                            directory = Some(Self {
                                file: at::openat(fd(), name, flags, mode)
                                    .map_err(io::Error::from)?
                                    .into(),
                            })
                        }
                        3 => at::mkdirat(fd(), name, mode).map_err(io::Error::from)?,
                        5 => {
                            file = Some(
                                at::openat(fd(), name, flags, mode)
                                    .map_err(io::Error::from)?
                                    .into(),
                            )
                        }
                        6 => at::renameat(fd(), name, &to.unwrap().file, dest)
                            .map_err(io::Error::from)?,
                        7 => at::unlinkat(fd(), name, AtFlags::empty()).map_err(io::Error::from)?,
                        8 => fd().sync_all()?,
                        9 => {
                            at::unlinkat(fd(), name, AtFlags::REMOVEDIR).map_err(io::Error::from)?
                        }
                        _ => unreachable!(),
                    }
                }
                #[cfg(not(unix))]
                match op {
                    16 => path = parent.unwrap().checked_path()?.to_path_buf(),
                    17 => target = to.unwrap().checked_path()?.to_path_buf(),
                    1 | 2 => {
                        if op == 2 {
                            path.push(name);
                        }
                        if !path.symlink_metadata()?.is_dir() {
                            return Ok(2);
                        }
                        directory = Some(Self { path: path.clone() });
                    }
                    3 => fs::create_dir(path.join(name))?,
                    4 => file = crate::record::open_existing(&path.join(name), write)?,
                    5 => file=Some(create_leaf(&path.join(name),op,write)?),
                    6 => fs::rename(path.join(name), target.join(dest))?,
                    7 => fs::remove_file(path.join(name))?,
                    8 => crate::record::sync_dir(&path)?,
                    9 => fs::remove_dir(path.join(name))?,
                    _ => unreachable!(),
                }
                Ok(0)
            })();
            status = answer.unwrap_or_else(|e| {
                let missing = matches!(&e,Error::Io(err) if err.kind()==io::ErrorKind::NotFound);
                error = Some(e);
                if missing {
                    1
                } else {
                    3
                }
            });
        }
    }

    pub fn open(path: &Path) -> Result<Self> {
        Ok(
            Self::perform(1, None, path.as_os_str(), None, OsStr::new(""), false)?
                .0
                .unwrap(),
        )
    }
    pub fn child(&self, name: impl AsRef<OsStr>) -> Result<Option<Self>> {
        Ok(Self::perform(2, Some(self), name.as_ref(), None, OsStr::new(""), false)?.0)
    }
    pub fn create(&self, name: impl AsRef<OsStr>) -> io::Result<()> {
        Self::perform(3, Some(self), name.as_ref(), None, OsStr::new(""), false)
            .map(drop)
            .map_err(io_only)
    }
    pub fn create_file(&self, name: impl AsRef<OsStr>) -> Result<File> {
        Ok(
            Self::perform(5, Some(self), name.as_ref(), None, OsStr::new(""), true)?
                .1
                .unwrap(),
        )
    }
    pub fn rename(
        &self,
        from: impl AsRef<OsStr>,
        to: &Self,
        name: impl AsRef<OsStr>,
    ) -> io::Result<()> {
        Self::perform(6, Some(self), from.as_ref(), Some(to), name.as_ref(), false)
            .map(drop)
            .map_err(io_only)
    }
    pub fn unlink_file(&self, name: &OsStr) -> io::Result<()> {
        Self::perform(7, Some(self), name, None, OsStr::new(""), false)
            .map(drop)
            .map_err(io_only)
    }
    pub fn sync(&self) -> Result<()> {
        Self::perform(8, Some(self), OsStr::new(""), None, OsStr::new(""), false).map(drop)
    }
    pub fn remove_empty(&self, name: &OsStr) -> io::Result<()> {
        Self::perform(9, Some(self), name, None, OsStr::new(""), false)
            .map(drop)
            .map_err(io_only)
    }
    pub fn names(&self) -> Result<Vec<OsString>> {
        let mut job = [0; 2];
        let mut status = 0;
        let mut error = None;
        let mut slots = Vec::new();
        let mut name = OsString::new();
        let mut stream = None;
        loop {
            let op = k::del_names(&mut job, status, name.as_encoded_bytes()).unwrap();
            if op == 4 {
                return Ok(slots);
            }
            if op == 5 {
                return Err(error.unwrap());
            }
            let answer = (|| -> Result<u32> {
                match op {
                    1 => {
                        #[cfg(unix)]
                        {
                            stream = Some(Dir::read_from(&self.file).map_err(io::Error::from)?);
                        }
                        #[cfg(not(unix))]
                        {
                            stream = Some(fs::read_dir(self.checked_path()?)?);
                        }
                    }
                    2 => {
                        let Some(item) = stream.as_mut().unwrap().next() else {
                            return Ok(1);
                        };
                        #[cfg(unix)]
                        {
                            use std::os::unix::ffi::OsStrExt;
                            name = OsStr::from_bytes(
                                item.map_err(io::Error::from)?.file_name().to_bytes(),
                            )
                            .into();
                        }
                        #[cfg(not(unix))]
                        {
                            name = item?.file_name();
                        }
                    }
                    3 => slots.insert(job[1] as usize, std::mem::take(&mut name)),
                    _ => unreachable!(),
                }
                Ok(0)
            })();
            status = answer.unwrap_or_else(|e| {
                error = Some(e);
                2
            });
        }
    }
    pub fn open_file(&self, name: impl AsRef<OsStr>, write: bool) -> Result<Option<File>> {
        #[cfg(not(unix))]
        return Ok(Self::perform(4, Some(self), name.as_ref(), None, OsStr::new(""), write)?.1);
        #[cfg(unix)]
        {
            let (flags, _) = flags(4, write);
            let mut op = 0;
            let mut status = 0;
            let mut error = None;
            let mut file = None;
            loop {
                op = delivery_k::collection::del_regular(op, status).unwrap();
                match op {
                    1 => match at::openat(&self.file, name.as_ref(), flags, Mode::empty()) {
                        Ok(fd) => file = Some(File::from(fd)),
                        Err(rustix::io::Errno::NOENT) => status = 1,
                        Err(e) => {
                            error = Some(io::Error::from(e));
                            status = 2;
                        }
                    },
                    2 => match file.as_ref().unwrap().metadata() {
                        Ok(meta) => status = u32::from(!meta.is_file()),
                        Err(e) => {
                            error = Some(e);
                            status = 2;
                        }
                    },
                    3 => return Ok(file),
                    4 => return Ok(None),
                    5 => return Err(invalid("delivery file must be regular")),
                    6 => return Err(error.unwrap().into()),
                    _ => unreachable!(),
                }
            }
        }
    }
    pub fn ensure(&self, name: &str) -> Result<Self> {
        let mut op = 0;
        let mut status = 0;
        let mut child = None;
        let mut error = None;
        loop {
            op = delivery_k::collection::del_ensure(op, status).unwrap();
            status = match op {
                1 => match self.create(name) {
                    Ok(()) => 0,
                    Err(e) if e.kind() == io::ErrorKind::AlreadyExists => 1,
                    Err(e) => {
                        error = Some(Error::Io(e));
                        3
                    }
                },
                2 => match self.child(name) {
                    Ok(Some(entry)) => {
                        child = Some(entry);
                        0
                    }
                    Ok(None) => 2,
                    Err(e) => {
                        error = Some(e);
                        3
                    }
                },
                3 => return Ok(child.unwrap()),
                4 => return Err(Error::StaleRelease),
                _ => return Err(error.unwrap()),
            };
        }
    }
    pub fn clear(&self) -> Result<()> {
        let mut frame = [0; 3];
        let (mut op, mut status) = (0, 0);
        let mut names = Vec::new();
        let mut child = None;
        let mut error = None;
        loop {
            op = delivery_k::collection::del_clear(
                &mut frame,
                op,
                status,
                crate::packet::count32(names.len())?,
            )
            .unwrap();
            let index = frame[1] as usize;
            if op == 10 {
                return Ok(());
            }
            if op == 11 {
                return Err(error.unwrap());
            }
            let result = (|| -> Result<u32> {
                match op {
                    1 => names = self.names()?,
                    2 => match self.child(&names[index]) {
                        Ok(None) => return Ok(1),
                        Ok(entry) => child = entry,
                        Err(Error::Io(e)) if is_leaf(&e) => return Ok(2),
                        Err(e) => return Err(e),
                    },
                    3 => child.as_ref().unwrap().clear()?,
                    4 => self.remove_empty(&names[index])?,
                    5 => self.unlink_file(&names[index])?,
                    6 => drop(child.take()),
                    _ => unreachable!(),
                }
                Ok(0)
            })();
            status = result.unwrap_or_else(|e| {
                error = Some(e);
                3
            });
        }
    }
}

pub(crate) fn invalid(message: &'static str) -> Error {
    match k::del_invalid().unwrap() {
        2 => io::Error::new(io::ErrorKind::InvalidData, message).into(),
        _ => unreachable!(),
    }
}
pub(crate) fn is_leaf(error: &io::Error) -> bool {
    #[cfg(unix)]
    let looped = error.raw_os_error() == Some(rustix::io::Errno::LOOP.raw_os_error());
    #[cfg(not(unix))]
    let looped = false;
    delivery_k::collection::del_leaf(
        error.kind() == io::ErrorKind::NotADirectory,
        error.kind() == io::ErrorKind::InvalidData,
        looped,
    )
    .unwrap()
}


#[cfg(any(test,not(unix)))]
fn checked_ancestors(path:&Path)->io::Result<&Path> {
        let mut ancestors = path.ancestors();
        loop {
            let item = ancestors.next().map(|p| p.symlink_metadata());
            let status = match &item {
                None => 1,
                Some(Ok(m)) if m.is_dir() => 0,
                Some(Ok(_)) => 2,
                Some(Err(_)) => 3,
            };
            match k::del_ancestor(status).unwrap() {
                1 => continue,
                2 => return Ok(path),
                3 => return Err(io_only(invalid("delivery directory must not be a symlink"))),
                4 => return Err(item.unwrap().unwrap_err()),
                _ => unreachable!(),
            }
        }
}

#[cfg(any(test,not(unix)))]
fn create_leaf(path:&Path, op:u32, write:bool)->io::Result<File> {
    let bits=k::del_dir_flags(op,write).unwrap();
    std::fs::OpenOptions::new()
        .write(bits & 1 != 0)
        .create_new(bits & 128 != 0)
        .open(path)
}
