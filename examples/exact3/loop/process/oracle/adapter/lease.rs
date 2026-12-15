use crate::process::k::ffi::lo_process_step;
use std::{
    cell::RefCell, ffi::OsStr, fs::{self, File, OpenOptions}, io::{self, Write},
    os::{fd::AsRawFd, unix::ffi::OsStrExt}, path::Path, time::{Duration, SystemTime, UNIX_EPOCH},
};

pub(crate) struct Lease(RefCell<Driver>);

struct Driver {
    input: Vec<u8>,
    state: [u64; 48],
    bytes: Vec<u8>,
    file: Option<File>,
    temp: Option<tempfile::NamedTempFile>,
}

impl Driver {
    fn perform(&mut self, r: &mut [u64; 6]) -> io::Result<()> {
        let s = &self.state;
        let arg = || &self.input[s[7] as usize..][..s[8] as usize];
        let holder = Path::new(OsStr::from_bytes(&self.bytes[192..][..s[27] as usize]));
        match s[4] {
            40 => fs::create_dir_all(OsStr::from_bytes(arg()))?,
            41 => self.file = Some(OpenOptions::new().create(true).truncate(false).read(true)
                .write(true).open(OsStr::from_bytes(arg()))?),
            42 | 51 => {
                let flags = if s[4] == 42 { libc::LOCK_EX | libc::LOCK_NB } else { libc::LOCK_UN };
                if unsafe { libc::flock(self.file.as_ref().unwrap().as_raw_fd(), flags) } != 0 {
                    return Err(io::Error::last_os_error());
                }
            }
            43 | 48 => r[1] = SystemTime::now().duration_since(UNIX_EPOCH)
                .map_err(io::Error::other)?.as_secs(),
            44 => self.temp = Some(tempfile::NamedTempFile::new_in(holder.parent().unwrap())?),
            45 => self.temp.as_mut().unwrap().write_all(&self.bytes[..s[8] as usize])?,
            46 => self.temp.as_mut().unwrap().flush()?,
            47 => { self.temp.take().unwrap().persist(holder).map_err(io::Error::other)?; }
            50 => fs::remove_file(holder)?,
            52 => drop(self.file.take()),
            53 => drop(self.temp.take()),
            54 => {
                let data = fs::read(holder)?;
                r[5] = data.len() as u64;
                if r[5] <= s[10] {
                    self.bytes[s[9] as usize..][..data.len()].copy_from_slice(&data);
                }
            }
            _ => unreachable!(),
        }
        Ok(())
    }

    fn drive(&mut self, action: u32) -> Result<(), String> {
        let mut op = lo_process_step(action, 4, &self.input, &mut self.state, &mut self.bytes, &[]).unwrap();
        let mut errors = Vec::new();
        while op != 0 {
            let s = &self.state;
            let mut reply = [s[1], 0, 0, s[2], s[3], 0];
            if let Err(e) = self.perform(&mut reply) {
                reply[2] = if e.kind() == io::ErrorKind::NotFound { 2 } else { 100 + errors.len() as u64 };
                errors.push(e.to_string());
            }
            op = lo_process_step(1, 4, &self.input, &mut self.state, &mut self.bytes, &reply).unwrap();
        }
        match self.state[15] {
            0 if self.state[11] != 3 => Ok(()),
            40 => Err("lock needs a parent directory".into()),
            42 => Err(String::from_utf8(self.bytes[..self.state[12] as usize].to_vec()).unwrap()),
            48 => Err("lease expired; retry the operation with a fresh lease".into()),
            54 => Err("remove the corrupt cache entry and retry".into()),
            n if n>=100 => Err(errors[(n-100) as usize].clone()),
            _ => Err(errors.pop().unwrap_or_else(|| "holder storage exhausted".into())),
        }
    }
}
impl Lease {
    pub(crate) fn acquire(path: &Path, lifetime: Duration) -> Result<Self, String> {
        let mut input = lifetime.as_secs().to_le_bytes().to_vec();
        input.extend((lifetime.subsec_nanos() as u64).to_le_bytes());
        input.extend((std::process::id() as u64).to_le_bytes());
        input.extend(path.as_os_str().as_bytes());
        let bytes = vec![0; input.len()+4096];
        let mut driver = Driver {input, bytes, state: [0;48], file: None, temp: None};
        driver.drive(0)?;
        Ok(Self(RefCell::new(driver)))
    }
    pub(crate) fn check(&self) -> Result<(), String> { self.0.borrow_mut().drive(1) }
}
impl Drop for Lease {
    fn drop(&mut self) { let _ = self.0.get_mut().drive(2); }
}
