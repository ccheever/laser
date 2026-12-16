// Static-library boundary. The test module is appended verbatim in scratch.
use exact_studio::api::{Bounds, Op, Said, Scenario, Studio};
use exact_studio::{Board, Hosts};
use rustix::fs::{openat, statat, AtFlags, FileType, Mode, OFlags, CWD};
use std::fs::File;
use std::io::{ErrorKind, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

mod k {
    include!(concat!(env!("K_ABI"), "/server.rs"));
}
use k::*;
const IO_TIMEOUT: Duration = Duration::from_secs(5);
#[cfg(test)]
const MAX_CONNECTIONS: usize = 64;
#[cfg(test)]
const MAX_HEADERS: usize = 64;
#[cfg(test)]
const MAX_BODY_BYTES: usize = 4194304;
struct State {
    board: Board,
    busy: bool,
    ticks: usize,
}
struct Server {
    state: Mutex<State>,
    wake: Condvar,
    hosts: Arc<AtomicUsize>,
    connections: Arc<AtomicUsize>,
    site_dir: File,
    port: u16,
    token: String,
    io_timeout: Duration,
}
struct ConnectionGuard(Arc<AtomicUsize>);
type Answer = (u32, u32, Vec<u8>);
fn update(counter: &AtomicUsize, acquire: bool) -> bool {
    counter
        .try_update(Ordering::AcqRel, Ordering::Acquire, |old| {
            let next = ss_slot(old as u64, acquire).unwrap() as usize;
            (next != old).then_some(next)
        })
        .is_ok()
}
impl Drop for ConnectionGuard {
    fn drop(&mut self) {
        assert!(update(&self.0, false));
    }
}
fn generate_session_token() -> Result<String, String> {
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes).map_err(|e| format!("cannot generate session token: {e}"))?;
    let mut text = [0; 64];
    assert!(ss_hex(&bytes, &mut text).unwrap());
    Ok(String::from_utf8(text.to_vec()).unwrap())
}
fn main() {
    if let Err(e) = run(std::env::args().skip(1).collect()) {
        eprintln!("exact-studio-server: {e}\nusage: exact-studio-server --app DIR --scenarios FILE.json --site DIR --scratch DIR [--port 4740] [--live N] [--refreshes N]");
        std::process::exit(2);
    }
}
fn run(argv: Vec<String>) -> Result<(), String> {
    let mut args = Vec::new();
    for arg in argv {
        args.extend(arg.as_bytes());
        args.push(0);
    }
    let mut spans = [0; 8];
    let mut limits = [0; 3];
    let mut message = vec![0; args.len() + 64];
    let mut options = |phase, spans: &mut [u32], limits: &mut [u64]| {
        let len = ss_options(&args, phase, spans, limits, &mut message).unwrap();
        if len == 0 {
            Ok(())
        } else {
            Err(String::from_utf8(message[..len as usize].to_vec()).unwrap())
        }
    };
    options(0, &mut spans, &mut limits)?;
    let paths: Vec<_> = spans
        .chunks_exact(2)
        .map(|r| PathBuf::from(std::str::from_utf8(&args[r[0] as usize..r[1] as usize]).unwrap()))
        .collect();
    let bytes = std::fs::read(&paths[3]).map_err(|e| format!("--scenarios: {e}"))?;
    let mut doc = vec![0; bytes.len() + 128];
    let mut n = ss_scenarios(&bytes, &mut vec![0; bytes.len() + 16], &mut doc).unwrap();
    while n == -1 {
        doc.resize(doc.len() * 2, 0);
        n = ss_scenarios(&bytes, &mut vec![0; bytes.len() + 16], &mut doc).unwrap();
    }
    let scenarios: Vec<Scenario> = if n >= 0 {
        let Op::Declare(items) = serde_json::from_slice(&doc[..n as usize]).unwrap() else {
            unreachable!()
        };
        items
    } else {
        serde_json::from_slice(&bytes).map_err(|e| format!("--scenarios: {e}"))?
    };
    options(1, &mut spans, &mut limits)?;
    let bounds = limits.map(|x| x as usize);
    let site_dir = open_site_root(&paths[1])?;
    if leaf(&site_dir, "index.html").is_none() {
        return Err(format!(
            "--site {} holds no regular index.html: build apps/studio",
            paths[1].display()
        ));
    }
    let hosts = Arc::new(AtomicUsize::new(0));
    let mut carriers = Hosts::default();
    for host in ["engine", "web"] {
        let launches = hosts.clone();
        carriers = carriers.carrier(
            host,
            Arc::new(move |app, dir| {
                launches.fetch_add(1, Ordering::SeqCst);
                if host == "engine" {
                    return Ok(Box::new(exact_session_host_engine::Interim::launch(
                        app, dir,
                    )?));
                }
                Ok(Box::new(exact_session_web::Web::launch_at(app, dir)?))
            }),
        );
    }
    let mut board = Board::new(
        &paths[0],
        &paths[2],
        Arc::new(carriers),
        Bounds {
            live: bounds[0],
            refreshes: bounds[1],
        },
    )
    .map_err(|r| format!("{}: {}", r.message, r.fix))?;
    board
        .call(Op::Declare(scenarios))
        .map_err(|r| format!("{}: {}", r.message, r.fix))?;
    let port = bounds[2] as u16;
    let listener = TcpListener::bind(("127.0.0.1", port))
        .map_err(|e| format!("127.0.0.1:{port}: {e}; stop what holds it or pass --port"))?;
    let port = listener
        .local_addr()
        .map_err(|e| format!("local address: {e}"))?
        .port();
    let server = Arc::new(Server {
        state: Mutex::new(State {
            board,
            busy: true,
            ticks: 0,
        }),
        wake: Condvar::new(),
        hosts,
        connections: Arc::new(AtomicUsize::new(0)),
        site_dir,
        port,
        token: generate_session_token()?,
        io_timeout: IO_TIMEOUT,
    });
    let ticker = server.clone();
    std::thread::spawn(move || ticker.schedule());
    println!(
        "Exact Studio on http://127.0.0.1:{port}/ token={}",
        server.token
    );
    let _ = std::io::stdout().flush();
    for stream in listener.incoming().flatten() {
        server.dispatch(stream);
    }
    Ok(())
}
fn directory(parent: &File, name: &str) -> Option<File> {
    if !ss_segment(name.as_bytes()).unwrap() {
        return None;
    }
    openat(
        parent,
        name,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .ok()
    .map(File::from)
}
fn open_site_root(site: &Path) -> Result<File, String> {
    let path =
        std::fs::canonicalize(site).map_err(|e| format!("--site {}: {e}", site.display()))?;
    let mut dir = File::from(
        openat(
            CWD,
            "/",
            OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
            Mode::empty(),
        )
        .map_err(|e| format!("--site {}: {e}", site.display()))?,
    );
    for component in path.components() {
        match component {
            Component::RootDir => (),
            Component::Normal(part) => {
                let name = part.to_str().ok_or_else(|| {
                    format!("--site {}: non-UTF-8 path component", site.display())
                })?;
                dir = directory(&dir, name).ok_or_else(|| {
                    format!(
                        "--site {}: refusing non-directory or symlink segment \x60{name}\x60",
                        site.display()
                    )
                })?;
            }
            _ => {
                return Err(format!(
                    "--site {}: unexpected path component in canonical root",
                    site.display()
                ))
            }
        }
    }
    Ok(dir)
}
fn stat(parent: &File, name: &str) -> Option<u32> {
    let st = statat(parent, name, AtFlags::SYMLINK_NOFOLLOW).ok()?;
    Some(match FileType::from_raw_mode(st.st_mode) {
        FileType::Directory => 1,
        FileType::RegularFile => 2,
        _ => 0,
    })
}
fn leaf(parent: &File, name: &str) -> Option<Vec<u8>> {
    if !ss_segment(name.as_bytes()).unwrap() || ss_leaf(2, stat(parent, name)?, 0).unwrap() != 2 {
        return None;
    }
    let file = File::from(
        openat(
            parent,
            name,
            OFlags::RDONLY | OFlags::NONBLOCK | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            Mode::empty(),
        )
        .ok()?,
    );
    let meta = file.metadata().ok()?;
    if ss_leaf(2, if meta.is_file() { 2 } else { 0 }, meta.len()).unwrap() != 2 {
        return None;
    }
    let mut bytes = Vec::with_capacity(meta.len().min(65536) as usize);
    file.take(16777217).read_to_end(&mut bytes).ok()?;
    (ss_leaf(2, 2, bytes.len() as u64).unwrap() == 2).then_some(bytes)
}
impl Server {
    fn try_acquire_slot(&self) -> Option<ConnectionGuard> {
        update(&self.connections, true).then(|| ConnectionGuard(self.connections.clone()))
    }
    fn dispatch(self: &Arc<Self>, mut stream: TcpStream) {
        let Some(guard) = self.try_acquire_slot() else {
            let _ = stream.set_nonblocking(true);
            let mut buf = [0; 256];
            let n = ss_busy(&mut buf).unwrap();
            transmit(&mut stream, &buf[..n as usize], None);
            let _ = stream.shutdown(std::net::Shutdown::Write);
            let _ = receive(&mut stream, 3, 0, 65536, None, &mut vec![]);
            return;
        };
        let server = self.clone();
        if std::thread::Builder::new()
            .spawn(move || {
                let _guard = guard;
                server.answer(stream);
            })
            .is_err()
        {
            eprintln!("exact-studio-server: worker spawn failed");
        }
    }
    fn schedule(&self) {
        loop {
            let mut state = self.state.lock().unwrap();
            while ss_wake(state.busy, false).unwrap() == 0 {
                state = self.wake.wait(state).unwrap();
            }
            let wait_ms = ss_wake(state.busy, false).unwrap().into();
            let reply = state.board.call(Op::Tick { wait_ms });
            state.ticks += 1;
            state.busy = match reply {
                Ok(Said::Ticked {
                    running,
                    started,
                    finished,
                }) => ss_tick(
                    true,
                    running as u64,
                    started.len() as u64,
                    finished.len() as u64,
                ),
                _ => ss_tick(false, 0, 0, 0),
            }
            .unwrap();
            drop(state);
            std::thread::yield_now();
        }
    }
    fn file(&self, path: &str) -> Option<Answer> {
        let mut at = 1;
        let mut dir = None;
        let (bytes, kind) = loop {
            let parent = dir.as_ref().unwrap_or(&self.site_dir);
            let mut span = [0; 2];
            let action = ss_walk(path.as_bytes(), at, &mut span).unwrap();
            let name = &path[span[0] as usize..span[1] as usize];
            match action {
                1 => {
                    dir = Some(directory(parent, name)?);
                    at = span[1] + 1;
                }
                2 | 3 => match ss_leaf(action, stat(parent, name)?, 0).unwrap() {
                    1 => break (leaf(&directory(parent, name)?, "index.html")?, 1),
                    2 => break (leaf(parent, name)?, ss_mime(name.as_bytes()).unwrap()),
                    _ => return None,
                },
                4 => break (leaf(parent, "index.html")?, 1),
                _ => return None,
            }
        };
        if kind != 1 {
            return Some((200, kind, bytes));
        }
        let mut dst = vec![0; bytes.len() + self.token.len() + 512];
        let n = ss_html(&bytes, self.token.as_bytes(), &mut dst).unwrap();
        if n == u32::MAX {
            return None;
        }
        dst.truncate(n as usize);
        Some((200, kind, dst))
    }
    fn route(&self, method: &str, path: &str, body: &[u8]) -> Answer {
        match ss_route(method.as_bytes(), path.as_bytes()).unwrap() {
            1 => self
                .file(path)
                .unwrap_or_else(|| (404, 1, leaf(&self.site_dir, "404.html").unwrap_or_default())),
            2 => {
                let Ok(Said::Board(board)) = self.state.lock().unwrap().board.call(Op::Read) else {
                    unreachable!()
                };
                let doc = serde_json::to_vec(&serde_json::to_value(board).unwrap()).unwrap();
                let pointer = &path[6..];
                let mut span = [0; 2];
                if ss_pointer(
                    &doc,
                    pointer.as_bytes(),
                    &mut vec![0; pointer.len()],
                    &mut span,
                )
                .unwrap()
                {
                    (200, 2, doc[span[0] as usize..span[1] as usize].to_vec())
                } else {
                    (404, 0, format!("the board has no \x60{pointer}\x60").into())
                }
            }
            3 => self.operate(path, body),
            400 => (400, 0, b"path must start with /".to_vec()),
            405 => (
                405,
                0,
                b"GET a file or the board; POST an operation".to_vec(),
            ),
            _ => unreachable!(),
        }
    }
    fn operate(&self, path: &str, body: &[u8]) -> Answer {
        let mut doc = vec![0; path.len() * 18 + body.len() + 16];
        let n = ss_op(
            path.as_bytes(),
            body,
            &mut vec![0; path.len()],
            &mut vec![0; 3 * path.len()],
            &mut doc,
        )
        .unwrap();
        assert_ne!(n, u32::MAX);
        doc.truncate(n as usize);
        let mut typed = vec![0; doc.len() + 256];
        let count = ss_schema(&doc, &mut typed).unwrap();
        let op: Op = if count >= 0 {
            serde_json::from_slice(&typed[..count as usize]).unwrap()
        } else {
            // Preserve the precise Rust diagnostics if the API codec refuses.
            if !body.is_empty() {
                if let Err(e) = serde_json::from_slice::<serde_json::Value>(body) {
                    return (400, 0, format!("the body: {e}").into());
                }
            }
            let value = serde_json::from_slice(&doc).unwrap();
            match serde_json::from_value(value) {
                Ok(op) => op,
                Err(e) => {
                    let variant = path[1..].split('/').next().unwrap();
                    return (400, 0, format!("\x60{variant}\x60: {e}").into());
                }
            }
        };
        let mut state = self.state.lock().unwrap();
        let reply = state.board.call(op);
        state.busy = ss_wake(state.busy, true).unwrap() != 0;
        self.wake.notify_one();
        let ok = reply.is_ok();
        let payload = match reply {
            Ok(s) => serde_json::to_value(s),
            Err(r) => serde_json::to_value(r),
        }
        .unwrap();
        let bytes = serde_json::to_vec(&payload).unwrap();
        let mut dst = vec![0; bytes.len() + 64];
        let n = ss_outcome(ok, &bytes, &mut dst).unwrap();
        dst.truncate(n as usize);
        (200, 2, dst)
    }
    fn request(&self, stream: &mut TcpStream, deadline: Instant) -> Answer {
        let mut raw = Vec::with_capacity(8192);
        let mut meta = [0; 6];
        let mut msg = [0; 128];
        let mut eof = false;
        loop {
            let code = ss_request(
                &raw,
                self.token.as_bytes(),
                self.port.into(),
                eof,
                &mut meta,
                &mut msg,
            )
            .unwrap();
            match code {
                0 => break,
                // Match the original BufReader refill. A one-byte read past
                // the cap can leave the rest of the packet unread and reset
                // the socket before the client receives the rejection.
                1 => match receive(stream, 0, 0, 16384 + 8192, Some(deadline), &mut raw) {
                    Ok(closed) => eof = closed,
                    Err(answer) => return answer,
                },
                _ => return (code, 0, msg[..meta[5] as usize].to_vec()),
            }
        }
        let [m, p, n, start, len, _] = meta.map(|n| n as usize);
        if let Err(answer) = receive(
            stream,
            1,
            start as u32,
            (start + len) as u32,
            Some(deadline),
            &mut raw,
        ) {
            return answer;
        }
        let path = std::str::from_utf8(&raw[p..p + n]).unwrap();
        self.route(
            std::str::from_utf8(&raw[..m]).unwrap(),
            path,
            &raw[start..start + len],
        )
    }
    fn answer(&self, mut stream: TcpStream) {
        let deadline = Instant::now() + self.io_timeout;
        let (code, kind, body) = self.request(&mut stream, deadline);
        let mut head = [0; 512];
        let n = ss_head(
            code,
            kind,
            body.len() as u64,
            self.hosts.load(Ordering::SeqCst) as u64,
            self.state.lock().unwrap().ticks as u64,
            &mut head,
        )
        .unwrap();
        let now = Instant::now();
        let end = Some(
            now + Duration::from_nanos(
                ss_timeout(
                    deadline.saturating_duration_since(now).as_nanos() as u64,
                    true,
                )
                .unwrap(),
            ),
        );
        if transmit(&mut stream, &head[..n as usize], end) {
            transmit(&mut stream, &body, end);
        }
        let _ = stream.shutdown(std::net::Shutdown::Write);
    }
}
fn remaining(deadline: Option<Instant>) -> u64 {
    deadline
        .map(|d| d.saturating_duration_since(Instant::now()).as_nanos() as u64)
        .unwrap_or(1)
}
fn event(err: &std::io::Error) -> u32 {
    match err.kind() {
        ErrorKind::Interrupted => 2,
        ErrorKind::TimedOut | ErrorKind::WouldBlock => 3,
        _ => 4,
    }
}
fn receive(
    stream: &mut TcpStream,
    phase: u32,
    base: u32,
    total: u32,
    deadline: Option<Instant>,
    buf: &mut Vec<u8>,
) -> Result<bool, Answer> {
    let mut chunk = [0; 8192];
    let mut error = None;
    let mut ev = 0;
    let mut meta = [0; 6];
    let mut msg = [0; 128];
    loop {
        let time = remaining(deadline);
        match ss_io(
            phase,
            buf.len() as u32 - base,
            total - base,
            ev,
            time,
            &mut meta,
            &mut msg,
        )
        .unwrap()
        {
            0 => return Ok(false),
            1 => (),
            2 => {
                ev = 0;
                continue;
            }
            3 => {
                return match error {
                    Some(e) => Err((400, 0, e)),
                    None => Ok(true),
                }
            }
            status => return Err((status, 0, msg[..meta[5] as usize].to_vec())),
        }
        if deadline.is_some() {
            stream
                .set_read_timeout(Some(Duration::from_nanos(time)))
                .map_err(|e| (400, 0, e.to_string().into_bytes()))?;
        }
        match stream.read(&mut chunk[..meta[5] as usize]) {
            Ok(0) => ev = 1,
            Ok(n) => {
                buf.extend_from_slice(&chunk[..n]);
                if phase == 0 {
                    if remaining(deadline) > 0 {
                        return Ok(false);
                    }
                }
            }
            Err(e) => {
                ev = event(&e);
                error = Some(e.to_string().into_bytes());
            }
        }
    }
}
fn transmit(stream: &mut TcpStream, data: &[u8], deadline: Option<Instant>) -> bool {
    let mut ev = 0;
    let mut done = 0;
    let mut meta = [0; 6];
    let mut msg = [0; 128];
    loop {
        let time = remaining(deadline);
        match ss_io(
            if deadline.is_some() { 2 } else { 4 },
            done,
            data.len() as u32,
            ev,
            time,
            &mut meta,
            &mut msg,
        )
        .unwrap()
        {
            0 => return true,
            1 => (),
            2 => {
                ev = 0;
                continue;
            }
            _ => return false,
        }
        if deadline.is_some()
            && stream
                .set_write_timeout(Some(Duration::from_nanos(time)))
                .is_err()
        {
            return false;
        }
        match stream.write(&data[done as usize..]) {
            Ok(0) => ev = 1,
            Ok(n) => done += n as u32,
            Err(e) => ev = event(&e),
        }
    }
}
