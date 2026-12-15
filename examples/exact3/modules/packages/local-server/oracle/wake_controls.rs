// Compiled only in the disposable control binary. The private rendezvous
// has one client. A mistaken retry must return WouldBlock instead of
// hanging the test process waiting for an impossible second connection.
trait AuditAccept {
    fn audit_accept(&self) -> io::Result<(TcpStream, std::net::SocketAddr)>;
}
impl AuditAccept for TcpListener {
    fn audit_accept(&self) -> io::Result<(TcpStream, std::net::SocketAddr)> {
        let pair = self.accept()?;
        self.set_nonblocking(true)?;
        Ok(pair)
    }
}

fn audit_bind(addr: (std::net::Ipv4Addr, u16)) -> io::Result<TcpListener> {
    assert_eq!(addr.1, 0, "rendezvous must request an ephemeral port");
    TcpListener::bind(addr)
}

unsafe fn audit_poll(fds: *mut libc::pollfd, n: libc::nfds_t, timeout: i32) -> i32 {
    assert_eq!(timeout, -1, "poll should wait indefinitely");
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
