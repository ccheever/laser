use crate::wake::{self, Ready, WakeReceiver, WakeSender};
use crate::{validate_loopback_ip, LocalServerError};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use std::net::{IpAddr, Shutdown, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

/// Largest request head the callback server reads (16 KiB); a larger one is answered 413.
pub const MAX_HTTP_REQUEST_BYTES: usize = 16 * 1024;
/// One absolute deadline per connection, from accept until the response is written.
pub const CONNECTION_DEADLINE: Duration = Duration::from_millis(2_000);
/// Longest redirect URI a callback server is bound for (the `address` field's bound).
pub const MAX_REDIRECT_URI_BYTES: usize = 512;

/// Validated single-use OAuth callback payload captured on a loopback HTTP listener.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OAuthCallbackHit {
    pub path: String,
    pub code: Option<String>,
    pub state: String,
    pub error: Option<String>,
    pub params: BTreeMap<String, String>,
}

/// What the worker shares with the server that owns it (no process-wide state, P12).
#[derive(Default)]
struct Shared {
    shutdown: AtomicBool,
    /// A handle on the connection being served, so `shutdown()` can interrupt its read.
    serving: Mutex<Option<TcpStream>>,
    #[cfg(any(test, debug_assertions))]
    wakeups: std::sync::atomic::AtomicU64,
}

/// The request the server answers 200: its path, the expected `state`, and its own port.
struct CallbackRule {
    words: [u32; 2],
    data: Vec<u8>,
}

/// Real threaded loopback-only HTTP server capturing a single nonce-validated OAuth return.
pub struct LoopbackOAuthServer {
    addr: SocketAddr,
    callback_path: String,
    shared: Arc<Shared>,
    /// Taken and closed by `shutdown()`.
    wake: Option<WakeSender>,
    rx: mpsc::Receiver<OAuthCallbackHit>,
    worker: Option<JoinHandle<()>>,
}

/// Why a request head was not read.
#[derive(Debug, PartialEq, Eq)]
pub enum ReadHeadError {
    TooLarge,
    Malformed,
    TimedOut,
    Shutdown,
}

/// A query key that appeared twice.
#[derive(Debug, PartialEq, Eq)]
pub struct DuplicateQueryKey(pub String);

use crate::{io, k::*};
pub fn host_is_loopback(value: &str, port: u16) -> bool {
    ls_authority(value.as_bytes(), port.into()).unwrap()
}
fn text(tag: u32, quoted: &str, value: u64) -> String {
    let mut dst = vec![0; crate::capacity(5, quoted.len())];
    let n = ls_callback_text(tag, quoted.as_bytes(), value, &mut dst).unwrap();
    crate::string(&dst[..n as usize])
}
fn path_issue(status: u32, path: &str, len: usize) -> LocalServerError {
    let quoted = if matches!(status, 1..=3) {
        crate::debug_text(0, path)
    } else {
        String::new()
    };
    LocalServerError::InvalidArgument(text(status, &quoted, path.len() as u64 + len as u64))
}
fn checked(path: &str, len: usize) -> Result<String, LocalServerError> {
    match ls_path(path.as_bytes(), len.try_into().unwrap()).unwrap() {
        0 => Ok(path.into()),
        s => Err(path_issue(s, path, len)),
    }
}
pub fn validate_callback_path(path: &str) -> Result<String, LocalServerError> {
    checked(path, 0)
}
pub fn validate_redirect(ip: IpAddr, path: &str) -> Result<String, LocalServerError> {
    checked(
        path,
        crate::loopback_origin(SocketAddr::new(ip, u16::MAX)).len(),
    )
}
struct Params {
    bytes: Vec<u8>,
    rows: Vec<u32>,
    count: i64,
}
impl Params {
    fn new(s: &[u8]) -> Self {
        let mut bytes = vec![0; crate::capacity(0, s.len())];
        let mut rows = vec![0; crate::capacity(1, s.len())];
        let count = ls_query(s, &mut vec![0; s.len()], &mut bytes, &mut rows).unwrap();
        Self { bytes, rows, count }
    }
    fn item(&self, i: usize) -> (String, String) {
        crate::pair(&self.bytes, &self.rows[i * 3..])
    }
    fn map(&self) -> Result<BTreeMap<String, String>, DuplicateQueryKey> {
        if self.count < 0 {
            return Err(DuplicateQueryKey(self.item((-self.count - 1) as usize).0));
        }
        Ok((0..self.count as usize).map(|i| self.item(i)).collect())
    }
}
include!("stream.inc");

pub fn parse_query_params(query: &str) -> Result<BTreeMap<String, String>, DuplicateQueryKey> {
    match stream_query(query, 64*1024, false) {
        Some(map) => map.map_err(DuplicateQueryKey),
        None => Params::new(query.as_bytes()).map(),
    }
}
fn evaluate(head: &[u8], rule: &CallbackRule, captured: bool) -> Result<OAuthCallbackHit, u32> {
    let mut meta = [0; 2];
    let mut bytes = vec![0; crate::capacity(0, head.len())];
    let mut rows = vec![0; crate::capacity(1, head.len())];
    let count = ls_callback_params(
        head, &rule.words, &rule.data, captured, &mut meta,
        &mut vec![0; head.len()], &mut bytes, &mut rows,
    ).unwrap();
    if meta[0] != 0 {
        return Err(meta[0]);
    }
    let (path, nonce) = rule.data.split_at(meta[1] as usize);
    let q = Params { bytes, rows, count };
    let mut fields = [0; 3];
    let status = ls_evaluate(
        &q.bytes,
        &q.rows,
        q.count,
        nonce,
        &mut fields,
    )
    .unwrap();
    if status != 0 {
        return Err(status);
    }
    let field = |i: u32| i.checked_sub(1).map(|n| q.item(n as usize).1);
    Ok(OAuthCallbackHit {
        path: crate::string(path),
        state: field(fields[0]).unwrap(),
        code: field(fields[1]),
        error: field(fields[2]),
        params: q.map().unwrap(),
    })
}
pub fn read_request_head(
    stream: &mut TcpStream,
    deadline: Instant,
    shutdown: &AtomicBool,
) -> Result<Vec<u8>, ReadHeadError> {
    let (status, head, _) = crate::read(stream, deadline, shutdown, true);
    match status {
        3 => Ok(head),
        5 => Err(ReadHeadError::Shutdown),
        6 => Err(ReadHeadError::TimedOut),
        9 => Err(ReadHeadError::TooLarge),
        _ => Err(ReadHeadError::Malformed),
    }
}
fn serve(
    mut stream: TcpStream,
    rule: &CallbackRule,
    captured: bool,
    tx: &mpsc::Sender<OAuthCallbackHit>,
    shared: &Shared,
) -> u32 {
    let deadline = Instant::now() + Duration::from_millis(ls_limits(1).unwrap().into());
    let _ = stream.set_nonblocking(false);
    let (read, head, _) = crate::read(
        &mut stream,
        deadline - Duration::from_millis(ls_limits(3).unwrap().into()),
        &shared.shutdown,
        true,
    );
    let mut phase = 0;
    let mut code = 0;
    let mut hit = None;
    let mut sent = false;
    let mut result = ls_outcome(read, 0, false).unwrap();
    loop {
        phase = ls_capture(phase, read, code).unwrap();
        match phase {
            0 => return result,
            1 => match evaluate(&head, rule, captured) {
                Ok(v) => hit = Some(v),
                Err(e) => code = e,
            },
            2 => sent = tx.send(hit.take().unwrap()).is_ok(),
            3 => {
                result = ls_outcome(read, code, sent).unwrap();
                let mut buf = [0; 512];
                let n = ls_reply(result, &mut buf).unwrap();
                let _ = crate::send(&mut stream, deadline, true, &buf[..n as usize], &[]);
            }
            _ => unreachable!(),
        }
    }
}
fn worker(
    listener: TcpListener,
    waiter: WakeReceiver,
    shared: Arc<Shared>,
    rule: CallbackRule,
    tx: mpsc::Sender<OAuthCallbackHit>,
) {
    let mut state = [0; 2];
    let mut result = 0;
    let mut socket = None;
    let stopping = || shared.shutdown.load(Ordering::SeqCst);
    loop {
        let step = if state[0] == 4 {
            let mut slot = shared
                .serving
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            let op = ls_worker(&mut state, result, stopping()).unwrap();
            if op == 5 {
                *slot = socket.as_ref().and_then(|s: &TcpStream| s.try_clone().ok())
            }
            op
        } else {
            ls_worker(&mut state, result, stopping()).unwrap()
        };
        result = match step {
            0 => break,
            1 => match waiter.wait(&listener) {
                Ok(Ready::Listener) => 0,
                Ok(Ready::Woken) => 1,
                Err(_) => 2,
            },
            2 => {
                let r = listener.accept();
                #[cfg(any(test, debug_assertions))]
                shared.wakeups.fetch_add(1, Ordering::Relaxed);
                match r {
                    Ok((s, _)) => {
                        socket = Some(s);
                        0
                    }
                    Err(e) => crate::class(&e),
                }
            }
            3 => {
                thread::sleep(Duration::from_millis(ls_limits(4).unwrap().into()));
                0
            }
            4 => 0,
            5 => serve(socket.take().unwrap(), &rule, state[1] != 0, &tx, &shared),
            6 => {
                shared
                    .serving
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .take();
                0
            }
            _ => unreachable!(),
        };
    }
}
impl LoopbackOAuthServer {
    pub fn bind(
        host: &str,
        port: u16,
        callback_path: impl AsRef<str>,
        expected_state: impl AsRef<str>,
    ) -> Result<Self, LocalServerError> {
        let path = callback_path.as_ref();
        let nonce = expected_state.as_ref();
        let ip = validate_loopback_ip(host)?;
        let issue =
            ls_preflight(host.as_bytes(), path.as_bytes(), nonce.is_empty(), false).unwrap();
        if issue != 0 {
            return Err(path_issue(
                issue,
                path,
                crate::loopback_origin(SocketAddr::new(ip, u16::MAX)).len(),
            ));
        }
        let (l, addr) = crate::bind_socket(ip, port, true)?;
        let pair = wake::pair(&l);
        let step = ls_bind(3, true, pair.is_err()).unwrap();
        let (wake, wait) = match step {
            4 => pair.unwrap(),
            7 => return Err(io(pair.err().unwrap())),
            _ => unreachable!(),
        };
        let shared = Arc::new(Shared::default());
        let s = shared.clone();
        let mut words = [0; 2];
        let mut data = vec![0; path.len().checked_add(nonce.len()).unwrap()];
        assert!(ls_rule(addr.port().into(), path.as_bytes(), nonce.as_bytes(),
                        &mut words, &mut data).unwrap());
        let rule = CallbackRule { words, data };
        let (tx, rx) = mpsc::channel();
        let spawn = ls_bind(step, true, false).unwrap();
        let worker_result = match spawn {
            5 => thread::Builder::new()
                .name(text(8, "", addr.port().into()))
                .spawn(move || worker(l, wait, s, rule, tx)),
            _ => unreachable!(),
        };
        let thread = match ls_bind(spawn, true, worker_result.is_err()).unwrap() {
            6 => worker_result.unwrap(),
            7 => return Err(io(worker_result.unwrap_err())),
            _ => unreachable!(),
        };
        Ok(Self {
            addr,
            callback_path: path.into(),
            shared,
            wake: Some(wake),
            rx,
            worker: Some(thread),
        })
    }
    pub fn local_addr(&self) -> SocketAddr {
        self.addr
    }
    pub fn redirect_uri(&self) -> String {
        let origin = crate::loopback_origin(self.addr);
        let mut dst = [0; MAX_REDIRECT_URI_BYTES];
        let n = ls_redirect(origin.as_bytes(), self.callback_path.as_bytes(), &mut dst).unwrap();
        crate::string(&dst[..n as usize])
    }
    pub fn await_callback(&self, timeout: Duration) -> Result<OAuthCallbackHit, LocalServerError> {
        self.rx
            .recv_timeout(timeout)
            .map_err(|_| io(text(7, "", 0)))
    }
    #[cfg(any(test, debug_assertions))]
    pub fn accept_wakeups(&self) -> u64 {
        self.shared.wakeups.load(Ordering::Relaxed)
    }
    pub fn shutdown(&mut self) {
        let mut phase = 0;
        loop {
            phase = ls_stop(phase, self.worker.is_some()).unwrap();
            match phase {
                1 => self.shared.shutdown.store(true, Ordering::SeqCst),
                2 => {
                    let serving = self
                        .shared
                        .serving
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .take();
                    if let Some(s) = serving {
                        let _ = s.shutdown(Shutdown::Both);
                    }
                }
                3 => self.wake.take().unwrap().wake(),
                4 => {
                    let _ = self.worker.take().unwrap().join();
                }
                _ => break,
            }
        }
    }
}
impl Drop for LoopbackOAuthServer {
    fn drop(&mut self) {
        self.shutdown()
    }
}
