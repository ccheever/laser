pub mod callback;
pub mod ffi;
pub mod server;
#[doc(hidden)]
pub mod wake;

#[cfg(test)]
mod callback_tests;
#[cfg(test)]
mod ffi_tests;
#[cfg(test)]
mod host_tests;
#[cfg(test)]
mod tests;

use exact_module_doubles::{L1Reducer, ReducerEffect, ReducerInput, ReducerState, StepEnv};
use exact_module_schema::*;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value as Json};
use std::collections::BTreeMap;
use std::io::{ErrorKind, Read, Write};
use std::net::{IpAddr, SocketAddr, TcpListener};
#[cfg(unix)]
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub const PACKAGE_ID: &str = "@exact/local-server";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LocalServerError {
    NonLoopbackRefused(String),
    InvalidPipeName(String),
    InvalidSocketPath(String),
    Destroyed,
    InvalidArgument(String),
    Io(String),
}

/// The three loopback literals a listener binds to. A name is never resolved: `localhost`
/// binds `127.0.0.1` on every host, so no host consults a resolver.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum LoopbackHost {
    Ipv4 = 0,
    Ipv6 = 1,
    Localhost = 2,
}

/// Parsed incoming loopback HTTP/1.1 request line + headers (bounded size).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoopbackHttpRequest {
    pub method: String,
    pub target: String,
    pub headers: BTreeMap<String, String>,
}

#[allow(unsafe_code, unused_imports)]
mod k {
    include!(env!("K_BINDINGS"));
}
use k::*;
use std::net::TcpStream;
use std::sync::atomic::{AtomicBool, Ordering};

pub fn schema() -> ModuleSchema {
    let mut buf = vec![0; ls_schema_size().unwrap() as usize];
    let n = ls_schema(&mut buf).unwrap();
    serde_json::from_slice(&buf[..n as usize]).unwrap()
}

impl LoopbackHost {
    pub fn parse(host: &str) -> Result<Self, LocalServerError> {
        Self::from_code(ls_host(host.as_bytes()).unwrap() as u8)
            .ok_or_else(|| LocalServerError::NonLoopbackRefused(host.into()))
    }
    pub fn from_code(code: u8) -> Option<Self> {
        if ls_family(code.into()).unwrap() == 0 {
            return None;
        }
        Some([Self::Ipv4, Self::Ipv6, Self::Localhost][code as usize])
    }
    pub fn ip(self) -> IpAddr {
        ip(ls_family(self as u32).unwrap())
    }
}
fn ip(family: u32) -> IpAddr {
    match family {
        4 => std::net::Ipv4Addr::LOCALHOST.into(),
        6 => std::net::Ipv6Addr::LOCALHOST.into(),
        _ => unreachable!(),
    }
}
pub fn validate_loopback_ip(host: &str) -> Result<IpAddr, LocalServerError> {
    LoopbackHost::parse(host).map(LoopbackHost::ip)
}
pub fn loopback_origin(addr: SocketAddr) -> String {
    let mut dst = [0; 64];
    let n = match addr.ip() {
        IpAddr::V4(addr4) => ls_origin(&addr4.octets(), addr.port().into(), &mut dst),
        IpAddr::V6(addr6) => ls_origin(&addr6.octets(), addr.port().into(), &mut dst),
    }
    .unwrap();
    string(&dst[..n as usize])
}
pub fn validate_windows_pipe_name(pipe: &str) -> Result<(), LocalServerError> {
    let msg = match ls_pipe(pipe.as_bytes()).unwrap() {
        0 => return Ok(()),
        1 => r"Windows named pipes must start with \\.\pipe\exact-",
        _ => "pipe name contains invalid characters or traversal",
    };
    Err(LocalServerError::InvalidPipeName(msg.into()))
}
pub fn websocket_accept_key(client_key: &str) -> String {
    let mut dst = [0; 28];
    let n = ls_websocket(client_key.as_bytes(), &mut dst).unwrap();
    string(&dst[..n as usize])
}
// Only called after K reports an overflowing addition with no publication.
// Ask this exact Rust build to perform a checked-or-wrapping addition.
// With checks enabled this raises Rust's normal panic. Otherwise resume K
// in wrapping mode. No ID, address or state is computed by the probe.
#[cold]
fn resume_overflow() -> bool {
    let _ = std::hint::black_box(u64::MAX) + 1;
    true
}
fn issued(mut request: impl FnMut(bool) -> u64) -> u64 {
    match request(false) {
        0 => request(resume_overflow()),
        id => id,
    }
}
fn capacity(kind: u32, n: usize) -> usize {
    let size = ls_capacity(kind, n.try_into().unwrap()).unwrap();
    u32::try_from(size).expect("workspace exceeds K slice limit") as usize
}

fn bind_socket(
    ip: IpAddr,
    port: u16,
    oauth: bool,
) -> Result<(TcpListener, SocketAddr), LocalServerError> {
    let mut phase = 0;
    let (mut socket, mut address, mut err) = (None, None, None);
    loop {
        phase = ls_bind(phase, oauth, err.is_some()).unwrap();
        err = match phase {
            1 => TcpListener::bind((ip, port)).map(|s| socket = Some(s)),
            2 => socket
                .as_ref()
                .unwrap()
                .local_addr()
                .map(|a| address = Some(a)),
            3 | 6 => return Ok((socket.unwrap(), address.unwrap())),
            7 => return Err(io(err.unwrap())),
            _ => unreachable!(),
        }
        .err();
    }
}

fn string(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}
// Keep the lent workspace bounded even for a large diagnostic.
fn debug_text(tag: u32, mut text: &str) -> String {
    let mut result = Vec::new();
    let mut first = true;
    loop {
        let end = text.floor_char_boundary(16 * 1024);
        let (chunk, rest) = text.split_at(end);
        let mut out = vec![0; 32 + 6 * chunk.len()];
        let n = ls_debug(tag, chunk.as_bytes(), first, rest.is_empty(), &mut out).unwrap();
        result.extend_from_slice(&out[..n as usize]);
        if rest.is_empty() { return String::from_utf8(result).unwrap(); }
        text = rest;
        first = false;
    }
}
fn io(err: impl ToString) -> LocalServerError {
    LocalServerError::Io(err.to_string())
}
fn class(e: &std::io::Error) -> u32 {
    match e.kind() {
        ErrorKind::Interrupted => 1,
        ErrorKind::WouldBlock => 2,
        ErrorKind::TimedOut => 3,
        _ => 4,
    }
}

struct Slots<T> {
    ids: Vec<u64>,
    values: Vec<T>,
}
impl<T> Default for Slots<T> {
    fn default() -> Self {
        Self {
            ids: vec![0],
            values: Vec::new(),
        }
    }
}
impl<T> Slots<T> {
    fn count(&self) -> u64 {
        self.ids[0]
    }
    fn get(&self, id: u64) -> Option<&T> {
        ls_lookup(&self.ids[..=self.count() as usize], id)
            .unwrap()
            .checked_sub(1)
            .map(|p| &self.values[p as usize])
    }
    fn put(&mut self, id: u64, value: T) {
        self.ids.resize(self.count() as usize + 2, 0);
        let at = ls_table(&mut self.ids, 1, id).unwrap() as usize - 1;
        if at == self.values.len() {
            self.values.push(value)
        } else {
            self.values[at] = value
        }
    }
    fn take(&mut self, id: u64) -> Option<T> {
        ls_table(&mut self.ids, 2, id)
            .unwrap()
            .checked_sub(1)
            .map(|i| self.values.remove(i as usize))
    }
}
#[derive(Default)]
pub struct LocalServerSession {
    state: [u64; 2],
    tcp: Slots<(TcpListener, SocketAddr)>,
    #[cfg(unix)]
    unix: Slots<(std::os::unix::net::UnixListener, PathBuf)>,
}
impl LocalServerSession {
    fn live(&self) -> Result<(), LocalServerError> {
        if ls_session(&mut self.state.clone(), 0, 0, 0, false).unwrap() != 0 {
            Err(LocalServerError::Destroyed)
        } else {
            Ok(())
        }
    }
    pub fn bind_loopback(
        &mut self,
        host: &str,
        port: u16,
    ) -> Result<(u64, SocketAddr), LocalServerError> {
        self.bind_loopback_at(LoopbackHost::parse(host)?, port)
    }
    pub fn bind_loopback_at(
        &mut self,
        host: LoopbackHost,
        port: u16,
    ) -> Result<(u64, SocketAddr), LocalServerError> {
        self.live()?;
        let (listener, addr) = bind_socket(host.ip(), port, false)?;
        let id = issued(|wrap| ls_session(&mut self.state, 1, 0, 0, wrap).unwrap());
        self.tcp.put(id, (listener, addr));
        Ok((id, addr))
    }
    pub fn listener_addr(&self, id: u64) -> Option<SocketAddr> {
        self.tcp.get(id).map(|r| r.1)
    }
    pub fn close_listener(&mut self, id: u64) -> bool {
        let mut phase = 0;
        let mut tcp = false;
        #[cfg(unix)]
        let mut path = None;
        #[cfg(not(unix))]
        let path: Option<()> = None;
        loop {
            phase = ls_close(phase, cfg!(unix), tcp, path.is_some()).unwrap();
            match phase {
                1 => tcp = self.tcp.take(id).is_some(),
                #[cfg(unix)]
                2 => path = self.unix.take(id).map(|(_, p)| p),
                #[cfg(unix)]
                3 => {
                    let _ = std::fs::remove_file(path.as_ref().unwrap());
                }
                4 => return true,
                5 => return false,
                _ => unreachable!(),
            }
        }
    }
    fn counts(&self, op: u32) -> u64 {
        #[cfg(unix)]
        let u = self.unix.count();
        #[cfg(not(unix))]
        let u = 0;
        ls_session(&mut self.state.clone(), op, self.tcp.count(), u, false).unwrap()
    }
    pub fn active_listener_count(&self) -> usize {
        self.counts(3) as usize
    }
    pub fn destroy(&mut self) {
        ls_session(&mut self.state, 2, 0, 0, false).unwrap();
        loop {
            match self.counts(5) {
                1 => {
                    self.close_listener(self.tcp.ids[1]);
                }
                #[cfg(unix)]
                2 => {
                    self.close_listener(self.unix.ids[1]);
                }
                _ => break,
            }
        }
    }

    #[cfg(unix)]
    pub fn bind_unix_socket(&mut self, path: &Path) -> Result<u64, LocalServerError> {
        use std::fs;
        use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
        self.live()?;
        let raw = path.as_os_str().as_encoded_bytes();
        let mut job = [0; 2];
        let mut error = None;
        let mut bound = None;
        let mut stage = PathBuf::new();
        let mut staged = PathBuf::new();
        let mut meta = None;
        loop {
            let step = ls_unix(
                &mut job,
                raw,
                path.parent().is_some(),
                path.file_name().is_some(),
                meta.is_some(),
                meta.as_ref().is_some_and(|m: &fs::Metadata| m.is_symlink()),
                error.is_some(),
            )
            .unwrap();
            let issue = match step {
                1 | 7 => {
                    meta = fs::symlink_metadata(path).ok();
                    continue;
                }
                2 => {
                    let _ = fs::remove_file(path);
                    continue;
                }
                3 => {
                    let mut name = [0; 64];
                    let n = ls_stage(std::process::id().into(), issued(|wrap| ls_session(&mut self.state, 4, 0, 0, wrap).unwrap()), &mut name)
                        .unwrap();
                    stage = path.parent().unwrap().join(string(&name[..n as usize]));
                    staged = stage.join(path.file_name().unwrap());
                    let _ = fs::remove_dir_all(&stage);
                    continue;
                }
                4 => {
                    error = fs::DirBuilder::new()
                        .mode(ls_mode(true).unwrap())
                        .create(&stage)
                        .err();
                    continue;
                }
                5 => {
                    error = std::os::unix::net::UnixListener::bind(&staged)
                        .map(|l| bound = Some(l))
                        .err();
                    continue;
                }
                6 => {
                    error = fs::set_permissions(
                        &staged,
                        fs::Permissions::from_mode(ls_mode(false).unwrap()),
                    )
                    .err();
                    continue;
                }
                8 => {
                    error = fs::rename(&staged, path).err();
                    continue;
                }
                9 => {
                    if job[1] != 0 {
                        drop(bound.take())
                    }
                    let _ = fs::remove_dir_all(&stage);
                    continue;
                }
                10 => {
                    let id = issued(|wrap| ls_session(&mut self.state, 1, 0, 0, wrap).unwrap());
                    self.unix.put(id, (bound.unwrap(), path.to_owned()));
                    return Ok(id);
                }
                11 => "Unix socket path must be absolute without '..'",
                12 => "Unix socket path must have a parent directory",
                13 => "Unix socket path must name a file",
                14 => "refusing symlinked Unix socket path",
                _ => return Err(io(error.unwrap())),
            };
            return Err(LocalServerError::InvalidSocketPath(issue.into()));
        }
    }
    #[cfg(unix)]
    pub fn accept_one_unix_line(&self, id: u64, reply: &[u8]) -> Result<String, LocalServerError> {
        let l = &self
            .unix
            .get(id)
            .ok_or_else(|| io("unknown unix listener"))?
            .0;
        let mut stream = None;
        let mut bytes = vec![0; capacity(4, 0)];
        let mut n = 0;
        let mut step = 0;
        loop {
            step = ls_line(step, false).unwrap();
            match step {
                1 => stream = Some(l.accept().map_err(io)?.0),
                2 => n = stream.as_mut().unwrap().read(&mut bytes).map_err(io)?,
                3 => stream.as_mut().unwrap().write_all(reply).map_err(io)?,
                _ => {
                    let mut dst = vec![0; n * 3];
                    let end = ls_lossy(&bytes[..n], &mut dst).unwrap();
                    return Ok(string(&dst[..end as usize]));
                }
            }
        }
    }
    pub fn serve_one_http<F>(
        &self,
        id: u64,
        responder: F,
    ) -> Result<LoopbackHttpRequest, LocalServerError>
    where
        F: FnOnce(&LoopbackHttpRequest) -> (u16, Vec<(String, String)>, Vec<u8>),
    {
        self.serve_one_http_with_timeout(id, callback::CONNECTION_DEADLINE, responder)
    }
    pub fn serve_one_http_with_timeout<F>(
        &self,
        id: u64,
        timeout: Duration,
        responder: F,
    ) -> Result<LoopbackHttpRequest, LocalServerError>
    where
        F: FnOnce(&LoopbackHttpRequest) -> (u16, Vec<(String, String)>, Vec<u8>),
    {
        self.live()?;
        let (l, addr) = self.tcp.get(id).ok_or_else(|| io("unknown listener id"))?;
        let mut stream = accept(l, Instant::now() + timeout)?;
        let deadline = Instant::now() + timeout;
        let _ = stream.set_nonblocking(false);
        let (status, head, e) = read(&mut stream, deadline, &AtomicBool::new(false), false);
        match status {
            3 => (),
            6 => return Err(io("HTTP request read timed out")),
            7 => return Err(io("empty HTTP request")),
            8 => return Err(io("truncated HTTP request head")),
            9 => return Err(io("HTTP request head too large")),
            _ => return Err(io(e.unwrap())),
        }
        let request = parse(&head, addr.port());
        let mut callback = Some(responder);
        let mut job = [0; 2];
        let mut failure = request.as_ref().err().cloned();
        let mut response = Vec::new();
        let (mut status, mut headers, mut body) = (0u16, Vec::new(), Vec::new());
        loop {
            let phase = ls_serve(&mut job, headers.len() as u64, failure.is_some()).unwrap();
            match phase {
                1 => (status, headers, body) = callback.take().unwrap()(request.as_ref().unwrap()),
                2..=4 => {
                    let (k, v) = match phase {
                        3 => {
                            let (key, value) = &headers[job[1] as usize - 1];
                            (key.as_str(), value.as_str())
                        }
                        _ => ("", ""),
                    };
                    let mut dst = vec![0; capacity(5, k.len() + v.len())];
                    let n = ls_response(
                        phase - 2,
                        status.into(),
                        k.as_bytes(),
                        v.as_bytes(),
                        body.len() as u64,
                        &mut dst,
                    )
                    .unwrap();
                    if n == 0 {
                        failure = Some(LocalServerError::InvalidArgument(
                            "HTTP response header contains forbidden CR/LF or control characters"
                                .into(),
                        ));
                    } else {
                        response.extend_from_slice(&dst[..n as usize]);
                    }
                }
                5 => failure = send(&mut stream, deadline, false, &response, &body).err(),
                6 => return request,
                7 => return Err(failure.unwrap()),
                _ => unreachable!(),
            }
        }
    }
}

fn accept(l: &TcpListener, deadline: Instant) -> Result<TcpStream, LocalServerError> {
    let mut step = 0;
    let mut res = None;
    let mut err = 0;
    loop {
        step = ls_accept(step, err, Instant::now() >= deadline).unwrap();
        match step {
            1 => {
                let _ = l.set_nonblocking(true);
            }
            2 => {
                let r = l.accept();
                err = r.as_ref().err().map(class).unwrap_or(0);
                res = Some(r);
            }
            3 => std::thread::sleep(Duration::from_millis(ls_limits(6).unwrap().into())),
            _ => {
                let _ = l.set_nonblocking(false);
                if step == 5 {
                    return Err(io("HTTP accept timed out"));
                }
                return res.unwrap().map(|r| r.0).map_err(io);
            }
        }
    }
}
fn read(
    stream: &mut TcpStream,
    deadline: Instant,
    shutdown: &AtomicBool,
    oauth: bool,
) -> (u32, Vec<u8>, Option<std::io::Error>) {
    let chunk = ls_limits(5).unwrap() as usize;
    let mut buf = vec![0; capacity(3, 0)];
    let mut phase = 0;
    let mut e = None;
    let mut used = 0;
    let mut n = 0;
    loop {
        let time = deadline.saturating_duration_since(Instant::now());
        let step = ls_read(
            phase,
            e.as_ref().map(class).unwrap_or(0),
            oauth,
            shutdown.load(Ordering::SeqCst),
            time.is_zero(),
            used.try_into().unwrap(),
            n.try_into().unwrap(),
            &buf,
        )
        .unwrap();
        phase = step;
        match step {
            1 => e = stream.set_read_timeout(Some(time)).err(),
            2 => {
                n = 0;
                e = stream
                    .read(&mut buf[used..used + chunk])
                    .map(|v| n = v)
                    .err()
            }
            4 => {
                used += n;
                n = 0;
                phase = 0;
            }
            _ => {
                buf.truncate(used + n);
                return (step, buf, e);
            }
        }
    }
}
fn send(
    s: &mut TcpStream,
    deadline: Instant,
    oauth: bool,
    resp: &[u8],
    body: &[u8],
) -> Result<(), LocalServerError> {
    let mut phase = 0;
    let mut failed = false;
    let mut result = Ok(());
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        phase = ls_write(phase, oauth, left.is_zero(), failed).unwrap();
        match phase {
            1 => failed = s.set_write_timeout(Some(left)).is_err(),
            2 => {
                result = s
                    .write_all(resp)
                    .and_then(|_| s.write_all(body))
                    .map_err(io)
            }
            3 => {
                let _ = s.flush();
            }
            4 => return Err(io("HTTP response write timed out")),
            _ => return result,
        }
    }
}
fn pair(buf: &[u8], r: &[u32]) -> (String, String) {
    (
        string(&buf[r[0] as usize..r[1] as usize]),
        string(&buf[r[1] as usize..r[2] as usize]),
    )
}
fn parse(head: &[u8], port: u16) -> Result<LoopbackHttpRequest, LocalServerError> {
    let mut m = [0; 4];
    let mut buf = vec![0; head.len()];
    let mut rows = vec![0; capacity(2, head.len())];
    let issue = match ls_head(
        head,
        port.into(),
        false,
        false,
        &[],
        &mut m,
        &mut buf,
        &mut rows,
    )
    .unwrap()
    {
        0 => {
            return Ok(LoopbackHttpRequest {
                method: string(&head[..m[0] as usize]),
                target: string(&head[m[0] as usize + 1..m[1] as usize]),
                headers: rows
                    .chunks_exact(3)
                    .take(m[2] as usize)
                    .map(|r| pair(&buf, r))
                    .collect(),
            })
        }
        1 => "invalid UTF-8 HTTP request",
        2 => "invalid HTTP request line",
        3 => "malformed HTTP header line",
        4 => "missing Host header",
        5 => "Host header is not this loopback listener",
        6 => "duplicate Host header",
        13 => "missing HTTP method",
        14 => "missing HTTP target",
        _ => unreachable!(),
    };
    Err(io(issue))
}
pub struct LocalServerReducer;
impl L1Reducer for LocalServerReducer {
    fn initial_state(&self) -> ReducerState {
        let mut dst = [0; 64];
        let n = ls_initial(&mut dst).unwrap();
        ReducerState {
            session: serde_json::from_slice(&dst[..n as usize]).unwrap(),
            durable: json!({}),
        }
    }
    fn step(
        &self,
        state: &ReducerState,
        input: &ReducerInput,
        _: &StepEnv,
    ) -> (ReducerState, Vec<ReducerEffect>) {
        let mut next = state.clone();
        let mut effects = vec![];
        if let ReducerInput::Call {
            request_id,
            operation,
            args,
        } = input
        {
            let id = state.session["nextId"].as_u64().unwrap_or(1);
            let mut result = [0; 3];
            let mut reduce = |wrap| ls_reduce(
                operation.as_bytes(),
                args.get("host")
                    .and_then(Json::as_str)
                    .unwrap_or("")
                    .as_bytes(),
                id,
                args.get("port").and_then(Json::as_u64).unwrap_or(0),
                wrap,
                &mut result,
            )
            .unwrap();
            let tag = match reduce(false) {
                4 | 5 => reduce(resume_overflow()),
                tag => tag,
            };
            let closing = args.get("listenerId").and_then(Json::as_u64).unwrap_or(0);
            let mut key = [0; 20];
            let mut value = [0; 64];
            let sizes = ls_patch(tag, id, closing, &result, &mut key, &mut value).unwrap();
            let key = string(&key[..sizes as u32 as usize]);
            let value = string(&value[..(sizes >> 32) as usize]);
            let reply = match tag {
                1 => {
                    next.session["nextId"] = json!(result[2]);
                    next.session["listeners"][key] = json!(value);
                    Ok(json!({"listenerId":id,"address":value}))
                }
                2 => Ok(json!(next.session["listeners"]
                    .as_object_mut()
                    .and_then(|m| m.remove(&key))
                    .is_some())),
                3 => Err(value),
                _ => return (next, effects),
            };
            effects.push(ReducerEffect::Reply {
                request_id: *request_id,
                result: reply,
            });
        }
        (next, effects)
    }
}
