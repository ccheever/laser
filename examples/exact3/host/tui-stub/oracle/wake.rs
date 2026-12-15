// Compile the original private module with a scripted syscall boundary.
// Use live owned descriptors so all early returns exercise Rust drop.
#![no_std]
extern crate self as rustix;
extern crate self as std;
extern crate std as runtime;
use runtime::cell;
use runtime::{prelude::rust_2024::*, println, thread_local};
mod os {
    pub use runtime::os::unix;
    pub mod fd {
        pub use runtime::os::fd::{AsRawFd, RawFd};

        // An observable handle at the std boundary of the unchanged module.
        // The inner live descriptor drops immediately after this notification.
        pub struct OwnedFd(pub runtime::os::fd::OwnedFd);
        impl AsRawFd for OwnedFd {
            fn as_raw_fd(&self) -> RawFd {
                self.0.as_raw_fd()
            }
        }
        impl Drop for OwnedFd {
            fn drop(&mut self) {
                let side = super::super::side(self);
                super::super::TRACE.with(|t| t.borrow_mut().closed.push(side));
            }
        }
    }
}
mod wake;
use runtime::io::{Error, ErrorKind, Result};
use std::cell::RefCell;
use std::os::fd::{AsRawFd, OwnedFd};
use std::os::unix::net::UnixStream;

#[derive(Default)]
struct Trace {
    replies: Vec<i32>,
    calls: Vec<(u32, u32, i32)>,
    fds: [i32; 2],
    closed: Vec<u32>,
}
thread_local! { static TRACE: RefCell<Trace> = RefCell::default(); }

fn step(op: u32, arg: u32) -> Result<i32> {
    TRACE.with(|t| {
        let mut t = t.borrow_mut();
        let reply = t.replies[t.calls.len()];
        t.calls.push((op, arg, reply));
        match reply {
            -1 => Err(Error::from(ErrorKind::WouldBlock)),
            -2 => Err(Error::from(ErrorKind::Interrupted)),
            -3 => Err(Error::from(ErrorKind::BrokenPipe)),
            n => Ok(n),
        }
    })
}
fn side(fd: &OwnedFd) -> u32 {
    TRACE.with(|t| {
        t.borrow()
            .fds
            .iter()
            .position(|v| *v == fd.as_raw_fd())
            .unwrap() as u32
    })
}
mod pipe {
    use super::*;
    pub fn pipe() -> Result<(OwnedFd, OwnedFd)> {
        step(1, 0)?;
        let (r, w) = UnixStream::pair()?;
        TRACE.with(|t| t.borrow_mut().fds = [r.as_raw_fd(), w.as_raw_fd()]);
        Ok((OwnedFd(r.into()), OwnedFd(w.into())))
    }
}
mod fs {
    use super::*;
    pub struct OFlags(pub u32);
    impl OFlags {
        pub const NONBLOCK: Self = Self(0x800);
    }
    impl core::ops::BitOr for OFlags {
        type Output = Self;
        fn bitor(self, r: Self) -> Self {
            Self(self.0 | r.0)
        }
    }
    pub fn fcntl_getfl(fd: &OwnedFd) -> Result<OFlags> {
        step(2 + side(fd) * 2, 0).map(|v| OFlags(v as u32))
    }
    pub fn fcntl_setfl(fd: &OwnedFd, flags: OFlags) -> Result<()> {
        step(3 + side(fd) * 2, flags.0).map(|_| ())
    }
}
mod io {
    use super::*;
    pub use runtime::io::{Error, Result};
    pub fn write(fd: &OwnedFd, b: &[u8]) -> Result<usize> {
        assert_eq!(side(fd), 1);
        assert_eq!(b.len(), 1);
        step(6, b[0] as u32).map(|n| n as usize)
    }
    pub fn read(fd: &OwnedFd, b: &mut [u8]) -> Result<usize> {
        assert_eq!(side(fd), 0);
        step(7, b.len() as u32).map(|n| n as usize)
    }
}

fn main() {
    let setup = [0, 0x40, 0, 0x80, 0];
    let mut cases = Vec::new();
    for at in 0..setup.len() {
        let mut replies = setup.to_vec();
        replies[at] = -3;
        cases.push(replies);
    }
    for write in [1, 0, -1, -2, -3] {
        for end in [0, -1, -2, -3] {
            cases.push([&setup[..], &[write, 256, 1, end]].concat());
        }
    }
    cases.push([&setup[..], &[1, -1]].concat());
    for (i, replies) in cases.into_iter().enumerate() {
        TRACE.with(|t| {
            *t.borrow_mut() = Trace {
                replies,
                ..Default::default()
            }
        });
        let p = wake::WakePipe::new();
        let ok = p.is_ok();
        if let Ok(p) = p {
            TRACE.with(|t| assert_eq!(p.read_raw_fd(), t.borrow().fds[0]));
            p.signal();
            p.drain();
        }
        println!("pub fn test_tui_wake_{i}() -> bool:");
        println!("\tvar op=tui_wake(op: 0, reply: 0, mask: 2048)");
        TRACE.with(|t| {
            let t = t.borrow();
            let mut previous = 0;
            for &(call,arg,reply) in &t.calls {
                if call==6 || (call==7 && previous==6) {
                    println!("\tif op!=0: return false");
                    println!("\top=tui_wake(op: {}, reply: 0, mask: 2048)", if call==6 {11} else {12});
                }
                previous=call;
                println!("\tif not tui_wake_case(edit op:, expected: {call}, arg: {arg}, reply: {reply}): return false");
            }
        });
        let closed = TRACE.with(|t| t.borrow().closed.clone());
        if ok {
            println!("\tif op!=0: return false");
            println!("\top=tui_wake(op: 13, reply: 1, mask: 2048)");
        }
        for side in closed {
            let close = if ok { 14 + side } else { 9 - side };
            println!(
                "\tif not tui_wake_case(edit op:, expected: {close}, arg: 0, reply: 0): return false"
            );
        }
        println!("\treturn op=={}", if ok { 0 } else { 10 });
    }
}
