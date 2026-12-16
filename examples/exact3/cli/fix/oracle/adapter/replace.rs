use std::fs::{self, File, Metadata, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub enum Failure {
    Stale(String),
    Io(io::Error),
}

pub fn rename(from: &Path, to: &Path) -> io::Result<()> {
    fs::rename(from, to)
}
pub fn rehearse(copy: &Path, _: &Path) -> io::Result<()> {
    fs::remove_file(copy)
}

pub fn replace(
    path: &Path,
    meta: &Metadata,
    before: &str,
    bytes: &[u8],
    finish: impl FnOnce(&Path, &Path) -> io::Result<()>,
) -> Result<(), Failure> {
    #[cfg(unix)]
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    #[cfg(unix)]
    let mode = meta.mode();
    #[cfg(not(unix))]
    let mode = u32::from(meta.permissions().readonly());
    let name = path.file_name().unwrap_or_default().as_encoded_bytes();
    let mut state = [0; 6];
    let mut buf = vec![0; name.len() * 3 + 128];
    let mut errors: [Option<io::Error>; 13] = std::array::from_fn(|_| None);
    let mut copy = PathBuf::new();
    let mut writer: Option<File> = None;
    let mut finish = Some(finish);
    let mut now = Vec::new();
    let (mut reply, mut count) = (0, 0);
    loop {
        let op = crate::bridge::library::xcli_fix_replace(
            name,
            before.as_bytes(),
            &now,
            std::process::id(),
            mode,
            cfg!(unix),
            bytes.len() as u64,
            reply,
            count,
            &mut state,
            &mut buf,
        )
        .unwrap();
        count = 0;
        let operand = state[4] as usize;
        let result = match op {
            0 => {
                return match state[3] {
                    0 => Ok(()),
                    1 => Err(Failure::Io(errors[state[5] as usize].take().unwrap())),
                    2 => Err(Failure::Stale(
                        String::from_utf8(buf[..71].to_vec()).unwrap(),
                    )),
                    3 => Err(Failure::Io(io::Error::new(
                        io::ErrorKind::AlreadyExists,
                        String::from_utf8(buf[..operand].to_vec()).unwrap(),
                    ))),
                    4 => Err(Failure::Io(io::Error::new(
                        io::ErrorKind::WriteZero,
                        "failed to write whole buffer",
                    ))),
                    _ => unreachable!(),
                }
            }
            1 => {
                copy = path.with_file_name(std::str::from_utf8(&buf[..operand]).unwrap());
                OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&copy)
                    .map(drop)
            }
            2 => fs::copy(path, &copy).map(drop),
            #[cfg(unix)]
            3 => std::os::unix::fs::lchown(&copy, Some(meta.uid()), Some(meta.gid())),
            4 => {
                let mut permissions = meta.permissions();
                #[cfg(unix)]
                permissions.set_mode(operand as u32);
                #[cfg(not(unix))]
                permissions.set_readonly(operand != 0);
                fs::set_permissions(&copy, permissions)
            }
            5 => OpenOptions::new()
                .write(true)
                .truncate(true)
                .open(&copy)
                .map(|file| writer = Some(file)),
            6 => {
                let start = state[2] as usize;
                writer
                    .as_mut()
                    .unwrap()
                    .write(&bytes[start..start + operand])
                    .map(|n| count = n as u64)
            }
            7 => {
                let mut permissions = meta.permissions();
                #[cfg(unix)]
                permissions.set_mode(operand as u32);
                #[cfg(not(unix))]
                permissions.set_readonly(operand != 0);
                writer.as_ref().unwrap().set_permissions(permissions)
            }
            8 => writer.as_ref().unwrap().sync_all(),
            9 => {
                drop(writer.take());
                Ok(())
            }
            10 => fs::read(path).map(|bytes| now = bytes),
            11 => finish.take().unwrap()(&copy, path),
            12 => fs::remove_file(&copy),
            _ => unreachable!("invalid replacement request {op}"),
        };
        reply = match result {
            Ok(()) => 0,
            Err(e) => {
                let kind = e.kind();
                errors[op as usize] = Some(e);
                match kind {
                    io::ErrorKind::AlreadyExists => 1,
                    io::ErrorKind::Interrupted => 2,
                    _ => 3,
                }
            }
        };
    }
}
