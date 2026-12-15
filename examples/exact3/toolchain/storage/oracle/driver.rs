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
    let mut slots = BTreeMap::<u64, File>::new();
    let mut serial = 0;
    let mut job = [0; 32];
    let mut reply = [0; 8];
    let mut action = 0;
    let mut bytes = Vec::new();
    let mut metadata = None;
    let mut text = String::new();
    loop {
        let op = xtc::xtc_storage_step(action, &input, &mut job, &mut bytes, &reply).unwrap();
        assert_eq!(job[0], op as u64);
        if op == 0 {
            break;
        }
        reply = [0; 8];
        reply[0] = job[1];
        let start = job[4] as usize;
        let part = OsStr::from_bytes(&name[start..start + job[5] as usize]);
        let status = (|| -> io::Result<()> {
            let id = job[2];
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
                    let fd = if id == 0 {
                        root.as_fd()
                    } else {
                        slots[&id].as_fd()
                    };
                    let file = openat(fd, part, flags, Mode::empty())?;
                    serial += 1;
                    slots.insert(serial, File::from(file));
                    reply[1] = serial;
                }
                3 => drop(slots.remove(&id).expect("close of live descriptor")),
                4 => {
                    let fd = if id == 0 {
                        root.as_fd()
                    } else {
                        slots[&id].as_fd()
                    };
                    let flags = if job[6] & 4 != 0 {
                        AtFlags::SYMLINK_NOFOLLOW
                    } else {
                        AtFlags::empty()
                    };
                    reply[3] = statat(fd, part, flags)?.st_mode as u64;
                }
                6 => {
                    let m = slots[&id].metadata()?;
                    reply[3] = m.mode() as u64;
                    reply[4] = m.len();
                    reply[5] = m.dev();
                    reply[6] = m.ino();
                    metadata = Some(m);
                }
                8 => {
                    let at = job[8] as usize;
                    reply[1] = slots
                        .get_mut(&id)
                        .unwrap()
                        .read(&mut bytes[at..at + job[9] as usize])?
                        as u64;
                }
                9 => slots[&id].lock()?,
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
    let file = slots.remove(&job[27]);
    assert!(slots.is_empty());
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
