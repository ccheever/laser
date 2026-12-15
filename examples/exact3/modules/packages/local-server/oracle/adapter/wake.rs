use std::io::{self, Write};
use std::net::{TcpListener, TcpStream};

/// What ended a wait.
#[derive(Debug, PartialEq, Eq)]
pub enum Ready {
    /// The listener has a connection (or an error) for `accept`.
    Listener,
    /// The server is shutting down.
    Woken,
}

/// The connected end the server's wake pair uses on this target.
#[cfg(unix)]
pub type Endpoint = std::os::unix::net::UnixStream;
/// The connected end the server's wake pair uses on this target.
#[cfg(not(unix))]
pub type Endpoint = TcpStream;

/// The end `shutdown()` writes to, then closes.
pub struct WakeSender<S = Endpoint>(S);

/// The end the worker waits on beside the listener.
pub struct WakeReceiver<S = Endpoint>(S);

/// A connected end whose writing half can be shut.
pub trait HalfClose {
    /// Sends the end of stream; the peer's end becomes readable.
    fn shutdown_write(&self) -> io::Result<()>;
}

impl HalfClose for TcpStream {
    fn shutdown_write(&self) -> io::Result<()> {
        self.shutdown(std::net::Shutdown::Write)
    }
}

#[cfg(unix)]
impl HalfClose for std::os::unix::net::UnixStream {
    fn shutdown_write(&self) -> io::Result<()> {
        self.shutdown(std::net::Shutdown::Write)
    }
}

use crate::k::*;
#[cfg(unix)]
pub fn pair(listener: &TcpListener) -> io::Result<(WakeSender, WakeReceiver)> {
    let mut ends = None;
    let mut err = None;
    let mut phase = ls_backend(true, false).unwrap();
    loop {
        match phase {
            1 => err = Endpoint::pair().map(|p| ends = Some(p)).err(),
            8 => err = listener.set_nonblocking(true).err(),
            9 => return Err(err.unwrap()),
            _ => {
                let (a, b) = ends.unwrap();
                return Ok((WakeSender(a), WakeReceiver(b)));
            }
        }
        phase = ls_pair(phase, false, err.is_some(), false).unwrap();
    }
}
#[cfg(windows)]
pub fn pair(listener: &TcpListener) -> io::Result<(WakeSender, WakeReceiver)> {
    match ls_backend(false, true).unwrap() {
        2 => tcp_pair(listener),
        _ => unreachable!(),
    }
}
#[cfg(not(any(unix, windows)))]
pub fn pair(_: &TcpListener) -> io::Result<(WakeSender, WakeReceiver)> {
    match ls_backend(false, false).unwrap() {
        3 => {
            let mut dst = [0; 64];
            let n = ls_unavailable(&mut dst).unwrap();
            Err(io::Error::new(
                io::ErrorKind::Unsupported,
                crate::string(&dst[..n as usize]),
            ))
        }
        _ => unreachable!(),
    }
}
#[cfg(any(unix, windows))]
pub fn tcp_pair(
    listener: &TcpListener,
) -> io::Result<(WakeSender<TcpStream>, WakeReceiver<TcpStream>)> {
    let (mut rendezvous, mut addr, mut tx, mut ours, mut rx) = (None, None, None, None, None);
    let mut phase = 0;
    let mut same = false;
    let v4 = |addr: std::net::SocketAddr| match addr {
        std::net::SocketAddr::V4(a) => (u32::from(*a.ip()), u32::from(a.port())),
        _ => unreachable!("IPv4 rendezvous"),
    };
    let mut err = None;
    loop {
        phase = ls_pair(phase, true, err.is_some(), same).unwrap();
        err = match phase {
            2 => TcpListener::bind((
                std::net::Ipv4Addr::LOCALHOST,
                ls_wake_arg(2).unwrap() as u16,
            ))
            .map(|l| rendezvous = Some(l)),
            3 => rendezvous
                .as_ref()
                .unwrap()
                .local_addr()
                .map(|a| addr = Some(a)),
            4 => TcpStream::connect(addr.unwrap()).map(|s| tx = Some(s)),
            5 => tx.as_ref().unwrap().local_addr().map(|a| ours = Some(a)),
            6 => rendezvous.as_ref().unwrap().accept().map(|(s, p)| {
                let (a, b) = v4(ours.unwrap());
                let (c, d) = v4(p);
                same = ls_peer(a, b, c, d).unwrap();
                rx = Some(s)
            }),
            10 => {
                drop(rx.take());
                Ok(())
            }
            7 => tx.as_ref().unwrap().set_nodelay(true),
            8 => listener.set_nonblocking(true),
            9 => return Err(err.unwrap()),
            _ => return Ok((WakeSender(tx.unwrap()), WakeReceiver(rx.unwrap()))),
        }
        .err();
    }
}
impl<S: HalfClose> WakeSender<S>
where
    for<'a> &'a S: Write,
{
    fn signal(&self, byte: bool) {
        let mut phase = 0;
        loop {
            phase = ls_signal(phase, byte).unwrap();
            match phase {
                1 => {
                    let _ = (&self.0).write(&[ls_wake_arg(1).unwrap() as u8]);
                }
                2 => {
                    let _ = self.0.shutdown_write();
                }
                _ => break,
            }
        }
    }
    pub fn wake(self) {
        self.signal(true)
    }
    pub fn half_close(&self) {
        self.signal(false)
    }
}
#[cfg(unix)]
impl<S: std::os::fd::AsRawFd> WakeReceiver<S> {
    /// Blocks until `listener` is readable or the server is woken; a wake wins a tie.
    pub fn wait(&self, listener: &TcpListener) -> io::Result<Ready> {
        use std::os::fd::AsRawFd;
        let pollfd = |fd| libc::pollfd {
            fd,
            events: libc::POLLIN,
            revents: 0,
        };
        let mut fds = [pollfd(listener.as_raw_fd()), pollfd(self.0.as_raw_fd())];
        loop {
            // SAFETY: `fds` is a live array of two initialized `pollfd`s whose length
            // is passed with it; both descriptors stay open for the call's duration.
            let n = unsafe {
                libc::poll(
                    fds.as_mut_ptr(),
                    fds.len().try_into().unwrap(),
                    ls_wake_arg(0).unwrap(),
                )
            };
            let e = if n < 0 {
                Some(io::Error::last_os_error())
            } else {
                None
            };
            match ls_poll(
                e.is_some(),
                e.as_ref()
                    .is_some_and(|e| e.kind() == io::ErrorKind::Interrupted),
                cfg!(windows),
                fds[0].revents != 0,
                fds[1].revents != 0,
            )
            .unwrap()
            {
                0 => continue,
                1 => return Ok(Ready::Listener),
                2 => return Ok(Ready::Woken),
                _ => return Err(e.unwrap()),
            }
        }
    }
}
#[cfg(windows)]
impl<S: std::os::windows::io::AsRawSocket> WakeReceiver<S> {
    /// Blocks until `listener` is readable or the server is woken; a wake wins a tie.
    pub fn wait(&self, listener: &TcpListener) -> io::Result<Ready> {
        use std::os::windows::io::{AsRawSocket, RawSocket};
        use windows_sys::Win32::Networking::WinSock::{
            WSAGetLastError, WSAPoll, POLLRDNORM, SOCKET, SOCKET_ERROR, WSAPOLLFD,
        };
        // `RawSocket` is 64 bits on every Windows target; WinSock's `SOCKET` is
        // pointer-sized, so the handle narrows on 32-bit targets, where it fits.
        let pollfd = |fd: RawSocket| WSAPOLLFD {
            fd: fd as SOCKET,
            events: POLLRDNORM,
            revents: 0,
        };
        let mut fds = [
            pollfd(listener.as_raw_socket()),
            pollfd(self.0.as_raw_socket()),
        ];
        loop {
            // SAFETY: `fds` is a live array of two initialized `WSAPOLLFD`s whose length
            // is passed with it; both sockets stay open for the call's duration.
            let n = unsafe {
                WSAPoll(
                    fds.as_mut_ptr(),
                    fds.len().try_into().unwrap(),
                    ls_wake_arg(0).unwrap(),
                )
            };
            let e = if n == SOCKET_ERROR {
                Some(io::Error::from_raw_os_error(unsafe { WSAGetLastError() }))
            } else {
                None
            };
            match ls_poll(
                e.is_some(),
                e.as_ref()
                    .is_some_and(|e| e.kind() == io::ErrorKind::Interrupted),
                cfg!(windows),
                fds[0].revents != 0,
                fds[1].revents != 0,
            )
            .unwrap()
            {
                0 => continue,
                1 => return Ok(Ready::Listener),
                2 => return Ok(Ready::Woken),
                _ => return Err(e.unwrap()),
            }
        }
    }
}
#[cfg(not(any(unix, windows)))]
impl<S> WakeReceiver<S> {
    /// No wait without `poll`; `pair` already refused, so no worker waits.
    pub fn wait(&self, _listener: &TcpListener) -> io::Result<Ready> {
        match ls_backend(false, false).unwrap() {
            3 => Err(io::ErrorKind::Unsupported.into()),
            _ => unreachable!(),
        }
    }
}
