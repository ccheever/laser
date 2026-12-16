// Each call is synchronous. Descriptor tokens are local to this invocation.
use rustix::fs::{Mode, OFlags};
use std::{
    fs::File,
    os::fd::{AsRawFd, OwnedFd},
    path::Path,
};

fn message(reason: u32, name: &str, error: &str) -> String {
    // K lays out the complete diagnostic. Lend references to the two
    // host strings so even a path larger than a K slice stays representable.
    // Only the template is scanned. Inserted bytes are never interpreted.
    let mut plan = [0; 160];
    let n = crate::k::gv_readings_message(reason, &[0], &[1], &mut plan).unwrap();
    let mut bytes = Vec::new();
    for &part in &plan[..usize::try_from(n).unwrap()] {
        match part {
            0 => bytes.extend_from_slice(name.as_bytes()),
            1 => bytes.extend_from_slice(error.as_bytes()),
            byte => bytes.push(byte),
        }
    }
    String::from_utf8(bytes).unwrap()
}

pub fn directory(within: &Path, create: bool) -> Result<OwnedFd, String> {
    let path = within.join(message(0, "", ""));
    open(&path, None, if create { 0 } else { 1 })
}
pub fn saved(directory: &OwnedFd, name: &str, write: bool) -> Result<File, String> {
    open(Path::new(name), Some(directory), if write { 3 } else { 2 }).map(File::from)
}

fn open(path: &Path, parent: Option<&OwnedFd>, kind: u64) -> Result<OwnedFd, String> {
    let mut q = [0u64; 18];
    q[0] = 1;
    q[3] = parent.map_or(0, |p| p.as_raw_fd() as u64);
    q[7] = kind;
    // The request borrows all path pages. Only the syscall needs their bytes.
    let pages = path
        .as_os_str()
        .as_encoded_bytes()
        .chunks(u32::MAX as usize);
    q[15] = u64::try_from(pages.len()).unwrap();
    // rustix needs an owning Rust object while a syscall is outstanding.
    // K supplies the token for every use, transfer and close.
    let mut slot: Option<OwnedFd> = None;
    let mut error = String::new();
    loop {
        match crate::k::gv_readings_cache(&mut q).unwrap() {
            0 => {
                let fd = slot.take().unwrap();
                assert_eq!(q[3], fd.as_raw_fd() as u64);
                return Ok(fd);
            }
            1 => (),
            2 => {
                assert!(slot.is_none());
                return Err(message(
                    u32::try_from(q[6]).unwrap(),
                    &path.display().to_string(),
                    &error,
                ));
            }
            _ => panic!("invalid call"),
        }
        q[8] = q[0];
        q[9] = q[1];
        q[10] = 0;
        let mut flags = OFlags::RDONLY;
        for (bit, flag) in [
            (1, OFlags::CREATE),
            (2, OFlags::DIRECTORY),
            (4, OFlags::NOFOLLOW),
            (8, OFlags::CLOEXEC),
            (16, OFlags::WRONLY),
            (32, OFlags::TRUNC),
        ] {
            if q[4] & bit != 0 {
                flags |= flag;
            }
        }
        let mode = Mode::from_raw_mode(q[5].try_into().unwrap());
        let effect = match q[2] {
            3584 => rustix::fs::mkdir(path, mode),
            3585 => rustix::fs::open(path, flags, mode).map(|fd| {
                q[11] = fd.as_raw_fd() as u64;
                assert!(slot.replace(fd).is_none());
            }),
            3586 => {
                let fd = slot.as_ref().unwrap();
                assert_eq!(q[3], fd.as_raw_fd() as u64);
                rustix::fs::fstat(fd).map(|st| {
                    q[11] = st.st_uid as u64;
                    q[12] = st.st_mode as u64;
                    q[13] = rustix::process::geteuid().as_raw() as u64;
                })
            }
            3587 | 3588 => {
                let dir = parent.unwrap();
                assert_eq!(q[3], dir.as_raw_fd() as u64);
                rustix::fs::openat(dir, path, flags, mode).map(|fd| {
                    q[11] = fd.as_raw_fd() as u64;
                    assert!(slot.replace(fd).is_none());
                })
            }
            3589 => {
                let fd = slot.take().unwrap();
                assert_eq!(q[3], fd.as_raw_fd() as u64);
                drop(fd);
                Ok(())
            }
            _ => panic!("unknown request"),
        };
        if let Err(e) = effect {
            error = e.to_string();
            q[10] = if e == rustix::io::Errno::EXIST { 2 } else { 1 };
        }
    }
}
