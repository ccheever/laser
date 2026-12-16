// Compiled only in the disposable control binary. The private rendezvous
// has one client. A mistaken retry must return WouldBlock instead of
// hanging the test process waiting for an impossible second connection.
trait AuditAccept {
    fn audit_accept(&self) -> io::Result<(TcpStream, std::net::SocketAddr)>;
}
impl AuditAccept for TcpListener {
    fn audit_accept(&self) -> io::Result<(TcpStream, std::net::SocketAddr)> {
        if FOREIGN_FIRST.replace(false) {
            // This stream belongs to a separate rendezvous. The actual
            // matching connection is waiting in the original backlog.
            let other = TcpListener::bind("127.0.0.1:0")?;
            let foreign = TcpStream::connect(other.local_addr()?)?;
            return Ok((foreign, other.local_addr()?));
        }
        let pair = self.accept()?;
        self.set_nonblocking(true)?;
        Ok(pair)
    }
}

fn audit_bind(addr: (std::net::Ipv4Addr, u16)) -> io::Result<TcpListener> {
    assert_eq!(addr.1, 0, "rendezvous must request an ephemeral port");
    if REJECT_BIND.replace(false) {
        return Err(io::ErrorKind::AddrInUse.into());
    }
    TcpListener::bind(addr)
}

unsafe fn audit_poll(fds: *mut libc::pollfd, n: libc::nfds_t, timeout: i32) -> i32 {
    assert_eq!(timeout, -1, "poll should wait indefinitely");
    if let Some(code) = POLL_FAILURE.take() {
        POLL_ERRNO.set(Some(code));
        return -1;
    }
    unsafe { libc::poll(fds, n, timeout) }
}

#[test]
fn unix_pair_sets_nonblocking() {
    use std::os::fd::AsRawFd;
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let _pair = pair(&listener).unwrap();
    let flags = unsafe { libc::fcntl(listener.as_raw_fd(), libc::F_GETFL) };
    assert!(flags >= 0);
    assert_ne!(flags & libc::O_NONBLOCK, 0);
}

#[test]
fn tcp_pair_delivers_wake_byte() {
    use std::io::Read;
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let (sender, mut receiver) = tcp_pair(&listener).unwrap();
    sender.wake();
    let mut byte = [0];
    receiver.0.read_exact(&mut byte).unwrap();
    assert_eq!(byte, [1]);
}

#[test]
fn unsupported_pair_reports_reason() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let error = unsupported_pair(&listener).err().unwrap();
    assert_eq!(error.kind(), io::ErrorKind::Unsupported);
    assert_eq!(
        error.to_string(),
        "no readiness wait (poll or WSAPoll) on this target"
    );
}

// Disposable OS completions, independent of the selected K result fault.
// Each is consumed once so an incorrect retry cannot repeat it forever.
use std::cell::Cell;
thread_local! {
    static FOREIGN_FIRST: Cell<bool> = const { Cell::new(false) };
    static REJECT_BIND: Cell<bool> = const { Cell::new(false) };
    static POLL_FAILURE: Cell<Option<i32>> = const { Cell::new(None) };
    static POLL_ERRNO: Cell<Option<i32>> = const { Cell::new(None) };
}

fn audit_last_error() -> io::Error {
    match POLL_ERRNO.take() {
        Some(code) => io::Error::from_raw_os_error(code),
        None => io::Error::last_os_error(),
    }
}

#[test]
fn tcp_retries_foreign_peer() {
    use std::os::fd::AsRawFd;
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    FOREIGN_FIRST.set(true);
    let (sender, receiver) = tcp_pair(&listener).unwrap();
    assert_eq!(sender.0.local_addr().unwrap(), receiver.0.peer_addr().unwrap());
    assert!(sender.0.nodelay().unwrap());
    let flags = unsafe { libc::fcntl(listener.as_raw_fd(), libc::F_GETFL) };
    assert!(flags >= 0);
    assert_ne!(flags & libc::O_NONBLOCK, 0);
}

#[test]
fn tcp_propagates_bind_error() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    REJECT_BIND.set(true);
    let error = tcp_pair(&listener).err().unwrap();
    assert_eq!(error.kind(), io::ErrorKind::AddrInUse);
}

#[test]
fn poll_retries_only_interruption() {
    for code in [libc::EINTR, libc::EBADF] {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let (sender, receiver) = pair(&listener).unwrap();
        sender.wake();
        POLL_FAILURE.set(Some(code));
        let result = receiver.wait(&listener);
        if code == libc::EINTR {
            assert_eq!(result.unwrap(), Ready::Woken);
        } else {
            assert_eq!(result.unwrap_err().raw_os_error(), Some(code));
        }
    }
}
