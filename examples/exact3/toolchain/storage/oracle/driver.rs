// The host lends descriptors and bytes. K chooses each operation, flags,
// offsets, retry, cleanup and the final refusal variant.
use crate::{xtc, Refusal, Result};
use rustix::{
    fd::AsFd,
    fs::{openat, statat, AtFlags, Mode, OFlags},
    io::Errno,
};
use std::{
    collections::BTreeMap,
    ffi::OsStr,
    fs::{File, Metadata},
    io::{self, Read},
    os::unix::{ffi::OsStrExt, fs::MetadataExt},
    path::Path,
};

pub(crate) struct Loan {
    pub file: Option<File>,
    pub metadata: Option<Metadata>,
    pub bytes: Vec<u8>,
}

pub(crate) fn reason(tag: u32, path: &Path, os: &str, limit: u64) -> String {
    let display = path.to_string_lossy();
    let render = |dst: &mut [u8]| {
        xtc::xtc_local_reason(tag, display.as_bytes(), os.as_bytes(), limit, dst).unwrap()
    };
    let mut dst = vec![0; render(&mut []) as usize];
    assert_eq!(render(&mut dst) as usize, dst.len());
    String::from_utf8(dst).unwrap()
}

pub(crate) fn observe() {
    if let Some(p) = std::env::var_os("XTC_STORAGE_CALLS") {
        use io::Write;
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(p)
            .unwrap();
        let line = format!("{}\n", std::thread::current().name().unwrap_or("unnamed"));
        f.write_all(line.as_bytes()).unwrap();
    }
}

pub(crate) fn drive(
    root: impl AsFd,
    path: &Path,
    kind: u8,
    limit: u64,
    unavailable: &'static str,
    invalid: &'static str,
    mut trace: impl FnMut(&[u64], &[u64; 8]),
) -> Result<Option<Loan>> {
    let mut input = vec![kind];
    input.extend_from_slice(&limit.to_le_bytes());
    let name = path.as_os_str().as_bytes();
    input.extend_from_slice(name);
    let mut slots = [None::<File>, None];
    let mut serial = 0;
    let mut job = [0u64; 32];
    use std::os::fd::AsRawFd;
    job[25] = u64::from(root.as_fd().as_raw_fd() != rustix::fs::CWD.as_raw_fd());
    let mut reply = [0; 8];
    let mut action = 0;
    let mut bytes = Vec::new();
    let mut metadata = None;
    let mut text = String::new();
    loop {
        let start = usize::try_from(job[7]).unwrap();
        let op = xtc::xtc_storage_step(action, &input, &mut job, &mut bytes[start..], &reply).unwrap();
        assert_eq!(job[0], op as u64);
        if op == 0 {
            break;
        }
        reply = [0; 8];
        reply[0] = job[1];
        let start = job[4] as usize;
        let part = OsStr::from_bytes(&name[start..start + job[5] as usize]);
        let status = (|| -> io::Result<()> {
            let id = job[17] as usize;
            match op {
                1 => bytes.resize(job[14] as usize, 0),
                2 | 5 => {
                    let mut flags = OFlags::RDONLY;
                    for (bit, flag) in [
                        (2, OFlags::DIRECTORY),
                        (4, OFlags::NOFOLLOW),
                        (8, OFlags::CLOEXEC),
                        (16, OFlags::NONBLOCK),
                    ] {
                        if job[6] & bit != 0 {
                            flags |= flag;
                        }
                    }
                    let fd = match id {
                        0 if job[25] == 0 => rustix::fs::CWD,
                        0 => root.as_fd(),
                        i => slots[i-1].as_ref().unwrap().as_fd(),
                    };
                    let file = openat(fd, part, flags, Mode::empty())?;
                    serial += 1;
                    assert!(slots[job[16] as usize - 1].replace(File::from(file)).is_none());
                    reply[1] = serial;
                }
                3 => drop(slots[id-1].take().expect("close of live descriptor")),
                4 => {
                    let fd = match id {
                        0 if job[25] == 0 => rustix::fs::CWD,
                        0 => root.as_fd(),
                        i => slots[i-1].as_ref().unwrap().as_fd(),
                    };
                    let flags = if job[6] & 4 != 0 {
                        AtFlags::SYMLINK_NOFOLLOW
                    } else {
                        AtFlags::empty()
                    };
                    reply[3] = statat(fd, part, flags)?.st_mode as u64;
                }
                6 => {
                    let m = slots[id-1].as_ref().unwrap().metadata()?;
                    reply[3] = m.mode() as u64;
                    reply[4] = m.len();
                    reply[5] = m.dev();
                    reply[6] = m.ino();
                    metadata = Some(m);
                }
                8 => {
                    let at = job[8] as usize;
                    reply[1] = slots[id-1]
                        .as_mut()
                        .unwrap()
                        .read(&mut bytes[at..at + job[9] as usize])?
                        as u64;
                }
                9 => slots[id-1].as_ref().unwrap().lock()?,
                _ => panic!("unknown storage operation {op}"),
            }
            Ok(())
        })();
        if let Err(error) = status {
            let code = error.raw_os_error().unwrap_or(-1);
            reply[2] = if code == Errno::LOOP.raw_os_error() {
                40
            } else {
                code as u64
            };
            text = error.to_string();
        }
        trace(&job, &reply);
        action = 1;
    }
    observe();
    trace(&job, &reply);
    let file = (job[17] != 0).then(|| slots[job[17] as usize - 1].take().unwrap());
    assert!(slots.iter().all(Option::is_none));
    if job[10] != 0 {
        let tag = job[15] as u32;
        let code = match tag {
            3 | 4 | 10 => unavailable,
            11 | 14 => "toolchain.io",
            12 => "toolchain.origin-invalid",
            _ => invalid,
        };
        let start = job[4] as usize;
        let displayed = if tag == 5 {
            Path::new(OsStr::from_bytes(&name[start..start + job[5] as usize]))
        } else {
            path
        };
        return Err(Refusal::new(code, reason(tag, displayed, &text, limit)));
    }
    if job[12] == 0 {
        return Ok(None);
    }
    bytes.truncate(job[11] as usize);
    Ok(Some(Loan {
        file,
        metadata,
        bytes,
    }))
}

pub(crate) fn record(origin: &Path, cache: &Path) -> Option<String> {
    let a = origin.as_os_str().as_bytes();
    let b = cache.as_os_str().as_bytes();
    let mut dst = vec![0; xtc::xtc_local_record_bound(a, b).unwrap() as usize];
    let n = xtc::xtc_local_record(a, b, &mut dst).unwrap();
    observe();
    if n == -2 {
        return None;
    }
    assert!(n >= 0);
    dst.truncate(n as usize);
    Some(String::from_utf8(dst).unwrap())
}

pub(crate) fn keep_name(app: &Path, which: u32, now: std::time::Duration) -> std::path::PathBuf {
    let mut buf = [0u8; 96];
    let size = xtc::xtc_keep_name(
        which,
        std::process::id() as u64,
        now.as_secs(),
        now.subsec_nanos() as u64,
        &mut buf,
    )
    .unwrap();
    app.join(OsStr::from_bytes(&buf[..size as usize]))
}
pub(crate) fn keep(origin: &Path, cache: &Path, app: &Path) {
    use std::{fs, io::Write};
    let now = std::time::UNIX_EPOCH.elapsed().unwrap_or_default();
    let name = |i| keep_name(app, i, now);
    let record = record(origin, cache).unwrap_or_default();
    let links = !cfg!(debug_assertions) || std::env::var_os("EXACT_TOOLCHAIN_NO_LINKS").is_none();
    let mut file = None;
    let mut j = [0; 16];
    let mut r = [0; 5];
    let mut action = 0;
    loop {
        let op = xtc::xtc_keep_step(action, record.len() as u64, links, &mut j, &r).unwrap();
        if op == 0 {
            break;
        }
        let which = j[2] as u32;
        r = [0; 5];
        r[0] = j[1];
        let status = (|| -> io::Result<()> {
            match op {
                1 => fs::create_dir_all(name(which))?,
                2 => {
                    let m = fs::symlink_metadata(name(which))?;
                    r[2] = m.mode() as u64;
                    r[3] = m.len();
                }
                3 => file = Some(File::create_new(name(which))?),
                4 => file = Some(File::options().append(true).open(name(which))?),
                5 => {
                    let bytes = if which == 3 {
                        record.as_bytes()
                    } else {
                        b"*\n"
                    };
                    r[4] = file
                        .as_mut()
                        .unwrap()
                        .write(&bytes[j[3] as usize..(j[3] + j[4]) as usize])?
                        as u64;
                }
                6 => drop(file.take().unwrap()),
                7 => fs::hard_link(name(which), name(2))?,
                8 => fs::remove_file(name(which))?,
                9 => fs::rename(name(which), name(4))?,
                _ => panic!("bad keep request {op}"),
            }
            Ok(())
        })();
        if let Err(e) = status {
            r[1] = e.raw_os_error().unwrap_or(-1) as u64
        }
        action = 1;
    }
    assert!(file.is_none());
    assert_eq!(&j[8..12], &[0; 4]);
    observe();
}

include!("installer.rs");
