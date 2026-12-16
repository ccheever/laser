use crate::resolve::{read_under, Resolved};
use cli_k::files::*;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub(crate) struct DeclarationFiles {
    rows: Vec<u32>,
    bytes: Vec<u8>,
    leases: Vec<Arc<str>>,
    pub(crate) boundary: Option<PathBuf>,
    #[cfg(test)]
    pub(crate) opens: usize,
}

impl Default for DeclarationFiles {
    fn default() -> Self {
        let mut rows = vec![0; 10];
        assert_eq!(cli_capture_begin(&mut rows).unwrap(), 0);
        Self {
            rows,
            bytes: vec![0; 256],
            leases: Vec::new(),
            boundary: None,
            #[cfg(test)]
            opens: 0,
        }
    }
}

impl DeclarationFiles {
    fn grow(&mut self) {
        let twice = |n: usize| n.saturating_mul(2).min(u32::MAX as usize);
        assert!(self.rows.len() < u32::MAX as usize || self.bytes.len() < u32::MAX as usize);
        self.rows.resize(twice(self.rows.len()), 0);
        self.bytes.resize(twice(self.bytes.len()), 0);
    }

    pub(crate) fn read(&mut self, resolved: &Resolved, app: &Path) -> io::Result<Arc<str>> {
        let key = resolved.key.as_os_str().as_encoded_bytes();
        loop {
            let code = cli_capture_read(key, &mut self.rows, &mut self.bytes).unwrap();
            if code != 2 {
                return self.finish(code, || resolved.read(app));
            }
            self.grow();
        }
    }

    pub(crate) fn read_at(&mut self, root: &Path, path: &Path) -> io::Result<Arc<str>> {
        assert_eq!(cli_capture_read_at(&mut self.rows).unwrap(), 4);
        let canonical = path.canonicalize();
        loop {
            let key = canonical.as_deref().unwrap_or(Path::new(""));
            let code = cli_capture_canonical(
                root.as_os_str().as_encoded_bytes(),
                key.as_os_str().as_encoded_bytes(),
                canonical.is_ok(),
                &mut self.rows,
                &mut self.bytes,
            )
            .unwrap();
            match code {
                1 => return Err(canonical.unwrap_err()),
                2 => self.grow(),
                8 => {
                    let mut msg = [0; 128];
                    let n = cli_capture_refusal(&mut msg).unwrap();
                    return Err(exact_filesystem::refuse(std::str::from_utf8(&msg[..n as usize]).unwrap()));
                }
                _ => return self.finish(code, || read_under(root, key)),
            }
        }
    }

    fn finish(&mut self, code: u32, read: impl FnOnce() -> io::Result<String>) -> io::Result<Arc<str>> {
        if code == 0 {
            return Ok(self.leases[self.rows[4] as usize].clone());
        }
        assert_eq!(code, 4);
        let attempt = u64::from(self.rows[2]) | (u64::from(self.rows[5]) << 32);
        #[cfg(test)]
        {
            self.opens = attempt.try_into().unwrap();
        }
        let result = read();
        loop {
            let code = cli_capture_complete(
                attempt,
                result.is_ok(),
                result.as_deref().unwrap_or_default().as_bytes(),
                &mut self.rows,
                &mut self.bytes,
            )
            .unwrap();
            match code {
                1 => return Err(result.unwrap_err()),
                2 => self.grow(),
                0 => {
                    let row = 6 + 4 * self.rows[4] as usize;
                    let at = self.rows[row + 2] as usize;
                    let len = self.rows[row + 3] as usize;
                    let text: Arc<str> = std::str::from_utf8(&self.bytes[at..at + len]).unwrap().into();
                    assert_eq!(self.leases.len(), self.rows[4] as usize);
                    self.leases.push(text.clone());
                    return Ok(text);
                }
                other => panic!("unexpected capture status {other}"),
            }
        }
    }
}
