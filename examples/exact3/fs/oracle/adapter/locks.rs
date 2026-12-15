use super::*;
#[derive(Debug)]
pub struct LockTable(Mutex<(Vec<u64>, Vec<Option<File>>)>);
impl Default for LockTable {
    fn default() -> Self {
        Self::new()
    }
}
impl LockTable {
    pub fn new() -> Self {
        Self(Mutex::new((vec![0; 2], Vec::new())))
    }
    pub fn len(&self) -> usize {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).0[1] as usize
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub fn lock(&self, file: File, timeout: Duration) -> Result<u64, String> {
        let start = Instant::now();
        loop {
            // The open file is retained until K requests release.
            let r = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
            let e = io::Error::last_os_error();
            let completion = if r == 0 {
                0
            } else if matches!(
                e.kind(),
                io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
            ) {
                1
            } else {
                2
            };
            match efs_wait(
                completion,
                start.elapsed().as_nanos().min(u64::MAX as u128) as u64,
                timeout.as_nanos().min(u64::MAX as u128) as u64,
            )
            .unwrap()
            {
                0 => break,
                5 => {
                    let mut buf = [0; 64];
                    let n = efs_busy(&mut buf).unwrap();
                    return Err(String::from_utf8(buf[..n as usize].to_vec()).unwrap());
                }
                9 => return Err(e.to_string()),
                ms => std::thread::sleep(Duration::from_millis(ms as u64)),
            }
        }
        let mut table = self.0.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            let i = efs_locks(&mut table.0, 0, b"").unwrap() as usize;
            if i == 0 {
                table.0.push(0);
                table.1.push(None);
                continue;
            }
            if i == 1 {
                return Err("no lock ids".into());
            }
            table.1[i - 2] = Some(file);
            return Ok(table.0[i]);
        }
    }
    fn remove(&self, id: &str) -> Result<File, String> {
        let mut table = self.0.lock().unwrap_or_else(|e| e.into_inner());
        match efs_locks(&mut table.0, 1, id.as_bytes()).unwrap() {
            why @ 0..=1 => {
                let mut buf = vec![0; id.len() + 32];
                let n = efs_unlock_error(why, id.as_bytes(), &mut buf).unwrap();
                buf.truncate(n as usize);
                Err(String::from_utf8(buf).unwrap())
            }
            i => Ok(table.1[i as usize - 2].take().unwrap()),
        }
    }
    pub fn take(&self, id: &str) -> Option<File> {
        self.remove(id).ok()
    }
    pub fn unlock(&self, id: &str) -> Result<(), String> {
        self.remove(id).map(drop)
    }
}
impl Drop for LockTable {
    fn drop(&mut self) {
        let table = self.0.get_mut().unwrap_or_else(|e| e.into_inner());
        loop {
            let i = efs_locks(&mut table.0, 2, b"").unwrap();
            if i == 0 {
                break;
            }
            drop(table.1[i as usize - 2].take());
        }
    }
}

pub(crate) fn handle(id: u64) -> FsResult {
    let mut buf = [0; 20];
    let n = efs_handle(id, &mut buf).unwrap();
    FsResult::Text(String::from_utf8(buf[..n as usize].to_vec()).unwrap())
}
