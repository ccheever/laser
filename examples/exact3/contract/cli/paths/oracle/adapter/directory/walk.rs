// The filesystem K owner chooses slots, descriptor transfers, name
// offsets and release order. The driver owns only resizable backing.
use super::{Directory, host, text};
use host::ffi;
use std::io;
use std::os::fd::IntoRawFd;

pub struct DirectoryWalk {
    state: ffi::FsDirectoryWalk,
    frames: Vec<ffi::Directory>,
    bytes: Vec<u8>,
}

impl DirectoryWalk {
    pub fn from_open(root: Directory) -> Self {
        let mut walk = Self {
            state: ffi::fs_directory_walk().expect("K directory walk"),
            frames: vec![ffi::Directory::default()],
            bytes: Vec::new(),
        };
        // Mode 8 has already opened the directory. Transfer its single
        // live descriptor as the completion of the root request.
        let ticket = walk.begin(1, 0);
        let fd = root.0.into_raw_fd() as u32;
        walk.complete(
            ticket,
            ffi::FsIo {
                fd,
                ..Default::default()
            },
        );
        walk
    }

    fn begin(&mut self, op: u32, limit: u64) -> u64 {
        if op == 2 && self.state.depth as usize == self.frames.len() {
            self.frames
                .resize(self.frames.len() * 2, ffi::Directory::default());
        }
        assert!(ffi::fs_directory_begin(&mut self.state, &mut self.frames, op, limit).unwrap());
        self.state.ticket
    }

    fn complete(&mut self, ticket: u64, q: ffi::FsIo) {
        assert!(
            ffi::fs_directory_complete(
                &mut self.state,
                &mut self.frames,
                &self.bytes,
                ticket,
                q.err,
                q.fd,
                q.a,
                q.b,
                q.c,
                q.detail
            )
            .unwrap()
        );
    }

    fn close(&mut self) {
        let ticket = self.begin(3, 0);
        // SAFETY: the pending close owns this descriptor until completion.
        // A failed close also consumes the row and must never be retried.
        let mut result = ffi::FsIo::default();
        if unsafe { libc::close(self.state.fd as i32) } != 0 {
            result.err = io::Error::last_os_error().raw_os_error().unwrap() as u32;
        }
        self.complete(ticket, result);
    }

    pub fn step(
        &mut self,
        code: i32,
        limit: u64,
        index: u64,
        name: &mut String,
    ) -> io::Result<u32> {
        let (op, bound, leaf) = match code {
            1 => (6, limit, ""),
            2 => {
                let w = &mut self.state;
                assert!(ffi::fs_directory_name(w, &mut self.frames, &self.bytes, index).unwrap());
                if w.status == 0 {
                    let start = w.at as usize;
                    let data = &self.bytes[start..start + w.size as usize];
                    name.clear();
                    name.push_str(std::str::from_utf8(data).unwrap());
                }
                return Ok(w.status);
            }
            3 => (7, 0, name.as_str()),
            4 => (2, 0, name.as_str()),
            5 => {
                self.close();
                return Ok(0);
            }
            _ => unreachable!(),
        };
        let ticket = self.begin(op, bound);
        let w = &self.state;
        let mut suffix = self.bytes.split_off(w.base as usize);
        let mut session = ffi::FsSession::default();
        let q = host::run(
            &mut suffix,
            |log, b| {
                ffi::fs_api(
                    &mut session,
                    w.pending,
                    w.fd,
                    w.arg,
                    w.limit,
                    leaf.as_bytes(),
                    &[],
                    &[],
                    &[],
                    log,
                    b,
                    std::process::id(),
                    cfg!(target_os = "macos"),
                )
            },
            &mut |_, _| unreachable!(),
        );
        let error = match q.err {
            0 => None,
            n if n > 10000 => Some(io::Error::other(text(&suffix, q.detail).to_owned())),
            n => Some(io::Error::from_raw_os_error(n as i32)),
        };
        self.bytes.append(&mut suffix);
        self.complete(ticket, q);
        match error {
            Some(e) => Err(e),
            None => Ok(self.state.status),
        }
    }
}

impl Drop for DirectoryWalk {
    fn drop(&mut self) {
        while self.state.depth != 0 && self.state.pending == 0 {
            self.close();
        }
    }
}
