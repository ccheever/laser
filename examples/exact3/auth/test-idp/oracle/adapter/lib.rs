include!(concat!(env!("K_ABI"), "/auth.rs"));
use std::io::{Read, Write};
use std::time::Instant;
struct State {
    epoch: Instant,
    cfg: Vec<u8>,
    m: [u64; 20],
    db: Vec<u8>,
}

struct Answer {
    code: u32,
    kind: u32,
    data: Vec<u8>,
    refresh: bool,
}

impl FaultConfig {
    fn bits(&self) -> u32 {
        [
            self.wrong_state,
            self.wrong_iss,
            self.access_denied,
            self.http_500_token,
            self.malformed_token_json,
            self.expired_token,
            self.token_in_subject,
            self.reject_bearer,
        ]
        .into_iter()
        .enumerate()
        .fold(0, |bits, (i, b)| bits | ((b as u32) << i))
    }
}
impl State {
    fn new(config: IdpConfig, issuer: &str) -> io::Result<Self> {
        let mut cfg = vec![];
        let mut add = |tag, s: &str| -> io::Result<()> {
            let p = cfg.len();
            let end = u32::try_from(p + s.len() + 5)
                .map_err(|_| io::Error::other("configuration exceeds K slice limit"))?;
            cfg.resize(end as usize, 0);
            if ffi::id_register(&mut cfg, u32::try_from(p).unwrap(), tag, s.as_bytes()).unwrap()
                == 0
            {
                return Err(io::Error::other("configure a known fixture account"));
            }
            Ok(())
        };
        add(1, issuer)?;
        if let Some(ref s) = config.default_account {
            add(2, s)?;
        }
        for s in &config.accounts {
            add(3, s)?;
        }
        for s in &config.allowed_callback_schemes {
            add(4, s)?;
        }
        let mut m = [0; 20];
        let ttl = config
            .code_ttl
            .unwrap_or_default()
            .as_nanos()
            .try_into()
            .map_err(|_| io::Error::other("code lifetime exceeds K clock range"))?;
        let access = config.access_ttl.unwrap_or_default().as_secs();
        let defaults =
            (config.code_ttl.is_none() as u32) | ((config.access_ttl.is_none() as u32) << 1);
        if !ffi::id_config(&mut m, &cfg, ttl, access, defaults).unwrap() {
            return Err(io::Error::other("configure a known fixture account"));
        }
        Ok(Self {
            epoch: Instant::now() - Duration::from_secs(120),
            cfg,
            m,
            db: vec![],
        })
    }
    fn process(
        &mut self,
        method: &[u8],
        target: &[u8],
        bearer: &[u8],
        form: Option<&[u8]>,
        f: FaultConfig,
        mode: u32,
    ) -> Answer {
        let mut flags = ffi::id_faults(
            f.bits(),
            form.is_some(),
            f.token_status.is_some(),
            f.token_body.is_some(),
        )
        .unwrap()
            | mode;
        if Instant::now()
            .checked_add(Duration::from_secs(self.m[7]))
            .is_none()
        {
            flags |= 1 << 13;
        }
        let body = f.token_body.unwrap_or_default().as_bytes();
        let form = form.unwrap_or_default();
        let space = |which| {
            u32::try_from(
                ffi::id_space(&self.m, &self.cfg, method, target, form, body, which).unwrap(),
            )
            .expect("storage exceeds K slice limit") as usize
        };
        self.db.resize(space(0), 0);
        let mut data = vec![0; space(1)];
        let mut saved = vec![0; space(2)];
        let mut entropy = [0; 64];
        let random = if getrandom::fill(&mut entropy).is_ok() {
            entropy.as_slice()
        } else {
            &[]
        };
        let n = ffi::id_respond(
            &mut self.m,
            &mut self.db,
            &mut data,
            &mut saved,
            &self.cfg,
            method,
            target,
            bearer,
            form,
            random,
            f.token_status.unwrap_or_default().as_bytes(),
            body,
            flags,
            self.epoch.elapsed().as_nanos().try_into().unwrap(),
        )
        .unwrap();
        if n == -4 {
            panic!("overflow when adding duration to instant");
        }
        if n == -3 {
            panic!("invalid status code slice");
        }
        if n == -5 {
            // Rust aborts when a workspace allocation fails.
            std::alloc::handle_alloc_error(std::alloc::Layout::new::<u8>());
        }
        data.truncate(usize::try_from(n).unwrap());
        Answer {
            data,
            code: self.m[15].try_into().unwrap(),
            kind: self.m[16].try_into().unwrap(),
            refresh: self.m[14] != 0,
        }
    }
    fn rows(&self, kind: u32) -> Vec<Served> {
        let mut buf = vec![0; self.db.len()];
        let n = ffi::id_snapshot(&self.m, &self.db, kind, &mut buf).unwrap();
        let mut bytes = &buf[..usize::try_from(n).unwrap()];
        fn string(bytes: &mut &[u8]) -> String {
            let n = u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
            let (s, rest) = bytes[4..].split_at(n);
            *bytes = rest;
            String::from_utf8(s.to_vec()).unwrap()
        }
        let mut rows = vec![];
        while !bytes.is_empty() {
            let meta = u64::from_le_bytes(bytes[..8].try_into().unwrap());
            let status = if kind == 4 {
                u16::try_from(meta).unwrap()
            } else {
                0
            };
            bytes = &bytes[8..];
            rows.push(Served {
                status,
                method: string(&mut bytes),
                path: string(&mut bytes),
            });
        }
        rows
    }
}

fn phase(current: u32, result: u32) -> u32 {
    ffi::id_service(current, result).unwrap()
}
#[derive(Default)]
struct Hold {
    state: Mutex<[u64; 3]>,
    moved: Condvar,
}
impl Hold {
    fn event(&self, event: u32) -> u64 {
        let mut s = lock(&self.state);
        let result = ffi::id_hold(&mut *s, event, 0).unwrap();
        self.moved.notify_all();
        result
    }
    fn wait(&self, epoch: u64) {
        let mut s = lock(&self.state);
        while ffi::id_hold(&mut *s, 2, epoch).unwrap() == 0 {
            s = self.moved.wait(s).unwrap();
        }
    }
}
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

pub struct TestIdp {
    addr: SocketAddr,
    issuer: String,
    faults: Arc<Mutex<Option<FaultConfig>>>,
    state: Arc<Mutex<State>>,
    hold: Arc<Hold>,
    holders: Arc<Mutex<Vec<JoinHandle<()>>>>,
    worker: Option<JoinHandle<()>>,
}
impl TestIdp {
    pub fn spawn(config: IdpConfig) -> io::Result<Self> {
        Self::listen(0, config)
    }
    pub fn listen(port: u16, config: IdpConfig) -> io::Result<Self> {
        assert_eq!(phase(0, 0), 1);
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port));
        if phase(1, listener.is_err() as u32) == 0 {
            return Err(listener.unwrap_err());
        }
        let listener = listener?;
        let addr = listener.local_addr()?;
        let mut issuer = vec![0; 32];
        let n = ffi::id_issuer(addr.port().into(), &mut issuer).unwrap();
        issuer.truncate(n as usize);
        let issuer = String::from_utf8(issuer).unwrap();
        let faults = Arc::new(Mutex::new(Some(config.faults)));
        let state = Arc::new(Mutex::new(State::new(config, &issuer)?));
        let hold = Arc::new(Hold::default());
        let holders: Arc<Mutex<Vec<JoinHandle<()>>>> = Arc::default();
        let (f, s, h, list) = (faults.clone(), state.clone(), hold.clone(), holders.clone());
        let worker = thread::Builder::new().spawn(move || {
            let mut next = phase(2, 0);
            while next == 3 {
                let accepted = listener.accept();
                let snap = *lock(&f);
                next = phase(3, (accepted.is_err() || snap.is_none()) as u32);
                if next == 0 {
                    break;
                }
                let (mut stream, _) = accepted.unwrap();
                let faults = snap.unwrap();
                let timeout = Some(Duration::from_secs(ffi::id_timeout().unwrap()));
                let timeouts = stream
                    .set_read_timeout(timeout)
                    .and_then(|_| stream.set_write_timeout(timeout));
                next = phase(4, timeouts.is_err() as u32);
                if next == 3 {
                    continue;
                }
                let mut wire = vec![0; 512];
                let mut rx = vec![];
                let mut spans = [0; 10];
                let mut eof = false;
                let result = loop {
                    let want = ffi::id_read(&rx, &mut spans, eof, true).unwrap();
                    if want <= 0 {
                        break want;
                    }
                    let p = rx.len();
                    rx.resize(p + want as usize, 0);
                    let count = stream.read(&mut rx[p..]).unwrap_or(0);
                    eof = count == 0;
                    rx.truncate(p + count);
                };
                next = phase(5, (result != 0) as u32);
                let mut epoch = u64::MAX;
                let n = if next == 8 {
                    ffi::id_bad(&mut wire).unwrap()
                } else {
                    let field = |i: usize| &rx[spans[i] as usize..spans[i + 1] as usize];
                    let reply = lock(&s).process(
                        field(0),
                        field(2),
                        field(4),
                        (spans[8] != 0).then(|| field(6)),
                        faults,
                        0,
                    );
                    let custom = faults.token_status.unwrap_or_default().as_bytes();
                    let mut n =
                        ffi::id_write(reply.code, reply.kind, custom, &reply.data, &mut wire)
                            .unwrap();
                    if n > wire.len() as u64 {
                        wire.resize(
                            u32::try_from(n).expect("response exceeds K slice limit") as usize,
                            0,
                        );
                        n = ffi::id_write(reply.code, reply.kind, custom, &reply.data, &mut wire)
                            .unwrap();
                    }
                    if reply.refresh {
                        epoch = h.event(1);
                    }
                    next = phase(6, (epoch != u64::MAX) as u32);
                    n
                };
                wire.truncate(n as usize);
                if next == 7 {
                    let held = h.clone();
                    lock(&list).push(thread::spawn(move || {
                        held.wait(epoch);
                        let _ = stream.write_all(&wire);
                    }));
                } else {
                    let _ = stream.write_all(&wire);
                }
                next = phase(next, 0);
            }
        })?;
        Ok(Self {
            addr,
            issuer,
            faults,
            state,
            hold,
            holders,
            worker: Some(worker),
        })
    }
    pub fn issuer(&self) -> &str {
        &self.issuer
    }
    pub fn set_faults(&self, f: FaultConfig) {
        *lock(&self.faults) = Some(f)
    }
    fn control(&self, event: u32) -> u64 {
        let mut s = lock(&self.state);
        let State { m, db, .. } = &mut *s;
        ffi::id_control(m, db, event).unwrap()
    }
    pub fn refreshes(&self) -> u64 {
        self.control(0)
    }
    pub fn served(&self) -> Vec<Served> {
        lock(&self.state).rows(4)
    }
    pub fn expire_access(&self) {
        self.control(1);
    }
    pub fn revoke_refresh(&self) {
        self.control(2);
    }
    pub fn hold_refresh(&self) {
        self.hold.event(0);
    }
    pub fn wait_refresh_held(&self, bound: Duration) -> bool {
        let (mut state, _) = self
            .hold
            .moved
            .wait_timeout_while(lock(&self.hold.state), bound, |s| {
                ffi::id_hold(s, 4, 0).unwrap() == 0
            })
            .unwrap();
        ffi::id_hold(&mut *state, 4, 0).unwrap() != 0
    }
    pub fn release_refresh(&self) {
        self.hold.event(3);
    }
}
impl Drop for TestIdp {
    fn drop(&mut self) {
        *lock(&self.faults) = None;
        let mut next = 9;
        loop {
            match next {
                9 => {
                    let _ = TcpStream::connect(self.addr);
                }
                10 => {
                    if let Some(worker) = self.worker.take() {
                        let _ = worker.join();
                    }
                }
                11 => self.release_refresh(),
                12 => {
                    for holder in lock(&self.holders).drain(..) {
                        let _ = holder.join();
                    }
                }
                _ => break,
            }
            next = phase(next, 0);
        }
    }
}
