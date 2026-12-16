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

#[test]
fn wake_branches() {
    use crate::k::sweep;
    use std::os::fd::AsRawFd;
    sweep("unix", unix_pair_sets_nonblocking);
    sweep("tcp", tcp_retries_foreign_peer);
    sweep("tcp_error", tcp_propagates_bind_error);
    sweep("unsupported", unsupported_pair_reports_reason);
    sweep("unsupported_wait", || {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        assert_eq!(WakeReceiver(()).unsupported_wait(&l).unwrap_err().kind(), io::ErrorKind::Unsupported);
    });
    sweep("windows_pair", || {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let _pair = windows_pair(&l).unwrap();
        let flags = unsafe { libc::fcntl(l.as_raw_fd(), libc::F_GETFL) };
        assert!(flags >= 0 && flags & libc::O_NONBLOCK != 0);
    });
    for windows in [false, true] {
        for event in 0..6 {
            sweep(&format!("poll_{windows}_{event}"), || {
                let mut calls = 0;
                let result = wait_for(windows, |timeout| {
                    assert_eq!(timeout, -1);
                    calls += 1;
                    assert!(calls <= 2);
                    if calls == 2 { return Ok((false, true)); }
                    match event {
                        4 => Err(io::ErrorKind::Interrupted.into()),
                        5 => Err(io::ErrorKind::Other.into()),
                        _ => Ok((event & 1 != 0, event & 2 != 0)),
                    }
                });
                match event {
                    4 if windows => assert_eq!(result.unwrap_err().kind(), io::ErrorKind::Interrupted),
                    5 => assert_eq!(result.unwrap_err().kind(), io::ErrorKind::Other),
                    1 => assert_eq!(result.unwrap(), Ready::Listener),
                    _ => assert_eq!(result.unwrap(), Ready::Woken),
                }
                assert_eq!(calls, if event == 0 || (event == 4 && !windows) { 2 } else { 1 });
            });
        }
    }
    struct Output(Cell<u32>, bool);
    impl Write for &Output {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            assert_eq!(bytes, [1]);
            assert_eq!(self.0.replace(1), 0);
            if self.1 { Err(io::ErrorKind::BrokenPipe.into()) } else { Ok(1) }
        }
        fn flush(&mut self) -> io::Result<()> { Ok(()) }
    }
    impl HalfClose for Output {
        fn shutdown_write(&self) -> io::Result<()> {
            self.0.set(self.0.get()+2);
            Ok(())
        }
    }
    for (label, byte, fail) in [("write",true,false),("broken",true,true),("half",false,false)] {
        sweep(label, || {
            let s=WakeSender(Output(Cell::new(0),fail));
            s.signal(byte);
            assert_eq!(s.0.0.get(), if byte {3} else {2});
        });
    }
}

thread_local! { static FAIL_PHASE: Cell<u32> = const { Cell::new(0) }; }
fn fail_phase(phase: u32) -> bool {
    if FAIL_PHASE.get() != phase { return false; }
    FAIL_PHASE.set(0);
    true
}

#[test]
fn wake_failures() {
    for (tcp, phases) in [(false,&[1,8][..]),(true,&[2,3,4,5,6,7,8][..])] {
        for &phase in phases {
            crate::k::sweep(&format!("error_{tcp}_{phase}"), || {
                let l = TcpListener::bind("127.0.0.1:0").unwrap();
                FAIL_PHASE.set(phase);
                let err = if tcp { tcp_pair(&l).err() } else { pair(&l).err() };
                assert_eq!(err.unwrap().kind(), io::ErrorKind::PermissionDenied);
            });
        }
    }
}
