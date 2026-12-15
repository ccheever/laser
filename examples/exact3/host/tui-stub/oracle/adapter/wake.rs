use crate::tui_abi::ffi;
use rustix::fs::{OFlags, fcntl_getfl, fcntl_setfl};
use std::os::fd::{AsRawFd, OwnedFd, RawFd};

pub(crate) struct WakePipe {
    read_fd: Option<OwnedFd>,
    write_fd: Option<OwnedFd>,
}

fn step(op: u32, result: i64) -> (u32, u32) {
    let v = ffi::tui_wake(op, result, OFlags::NONBLOCK.bits() as u32).unwrap();
    (v as u32, (v >> 32) as u32)
}

impl WakePipe {
    pub(crate) fn new() -> std::io::Result<Self> {
        let mut p = Self {
            read_fd: None,
            write_fd: None,
        };
        let mut failure = None;
        let (mut op, mut arg) = step(0, 0);
        loop {
            let result = match op {
                1 => rustix::pipe::pipe().map(|(r, w)| {
                    p.read_fd = Some(r);
                    p.write_fd = Some(w);
                    0
                }),
                2 => fcntl_getfl(p.read_fd.as_ref().unwrap()).map(|f| f.bits() as i64),
                4 => fcntl_getfl(p.write_fd.as_ref().unwrap()).map(|f| f.bits() as i64),
                3 => fcntl_setfl(
                    p.read_fd.as_ref().unwrap(),
                    OFlags::from_bits_retain(arg as _),
                )
                .map(|_| 0),
                5 => fcntl_setfl(
                    p.write_fd.as_ref().unwrap(),
                    OFlags::from_bits_retain(arg as _),
                )
                .map(|_| 0),
                8 => {
                    p.write_fd.take();
                    Ok(0)
                }
                9 => {
                    p.read_fd.take();
                    Ok(0)
                }
                10 => return Err(failure.unwrap()),
                0 => return Ok(p),
                _ => unreachable!(),
            };
            let code = result.unwrap_or_else(|e| {
                failure = Some(std::io::Error::from(e));
                -1
            });
            (op, arg) = step(op, code);
        }
    }

    pub(crate) fn signal(&self) {
        let (op, byte) = step(11, 0);
        assert_eq!(op, 6);
        let n = rustix::io::write(self.write_fd.as_ref().unwrap(), &[byte as u8]);
        assert_eq!(step(op, n.map_or(-1, |v| v as i64)).0, 0);
    }

    pub(crate) fn drain(&self) {
        let mut bytes = [0u8; 256];
        let (mut op, mut count) = step(12, 0);
        while op != 0 {
            assert_eq!(op, 7);
            let n = rustix::io::read(self.read_fd.as_ref().unwrap(), &mut bytes[..count as usize]);
            (op, count) = step(op, n.map_or(-1, |v| v as i64));
        }
    }

    pub(crate) fn read_raw_fd(&self) -> RawFd {
        ffi::tui_wake_fd(self.read_fd.as_ref().unwrap().as_raw_fd()).unwrap()
    }
}

impl Drop for WakePipe {
    fn drop(&mut self) {
        let mut op = step(13, i64::from(self.read_fd.is_some())).0;
        while op != 0 {
            match op {
                14 => {
                    self.read_fd.take();
                }
                15 => {
                    self.write_fd.take();
                }
                _ => unreachable!(),
            }
            op = step(op, 0).0;
        }
    }
}
