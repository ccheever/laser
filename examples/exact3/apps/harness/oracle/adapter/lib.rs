mod limits;
use limits::{grow, width};
mod k {
    include!(env!("APP_BINDINGS"));
}
mod markdown;
use exact_plan::Value;
use exact_terminal::CallHandler;
use keys::Keys;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
include!("wire.rs");
pub mod keys;

/// Build-time generated product links for `apps/harness/terminal.contract`.
pub mod terminal_links {
    include!(concat!(env!("OUT_DIR"), "/terminal_links.rs"));
}
/// Maximum mounted inline transcript entries before scrollback retirement advances.
pub const INLINE_ENTRIES: usize = 32;

/// Path to `apps/harness/terminal.contract`.
pub fn terminal_contract_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("terminal.contract")
}

#[derive(Clone, Debug)]
pub struct Block {
    pub id: String,
    pub kind: String,
    pub lang: String,
    pub body: String,
}

#[derive(Clone, Debug, Default)]
pub struct Entry {
    pub id: String,
    pub kind: String,
    pub busy: bool,
    pub title: String,
    pub status: String,
    pub model: String,
    pub link: String,
    pub image: String,
    pub blocks: Vec<Block>,
}

#[derive(Clone, Debug, Default)]
pub struct Approval {
    pub id: String,
    pub tool: String,
    pub summary: String,
    pub detail: String,
}

#[derive(Clone, Debug)]
pub struct ModelChoice {
    pub id: String,
    pub label: String,
    pub provider: String,
    pub available: bool,
}

#[derive(Clone, Debug)]
pub struct Options {
    pub config_dir: Option<PathBuf>,
    pub cwd: String,
}

impl Default for Options {
    fn default() -> Self {
        let cwd = std::env::current_dir()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|_| ".".into());
        Self {
            config_dir: keys::default_dir(),
            cwd,
        }
    }
}

impl Options {
    pub fn offline(dir: Option<PathBuf>) -> Self {
        Self {
            config_dir: dir,
            cwd: "/workspace".into(),
        }
    }
}
pub fn markdown_to_blocks(s: &str) -> Vec<Block> {
    let mut result = vec![];
    for (tag, label, body) in markdown::segments(s) {
        let mut b = vec![
            0;
            (256 + 40 * width(body.len()) as usize + width(label.len()) as usize)
                .min(1 << 20)
        ];
        loop {
            let n =
                k::ha_blocks(tag, label.as_bytes(), body.as_bytes(), &mut b).unwrap();
            if n == 0 {
                b.resize(grow(b.len()) as usize, 0);
                continue;
            }
            result.extend_from_slice(&b[1..n as usize - 1]);
            break;
        }
    }
    let mut b = vec![0; 64 + result.len() * 2];
    let n = k::ha_publish(&result, &mut b).unwrap();
    assert!(n > 0);
    let Value::List(items) = read(&mut &b[..n as usize]) else {
        unreachable!()
    };
    items
        .iter()
        .map(|item| {
            let Value::Record(f) = item else {
                unreachable!()
            };
            Block {
                id: f[0].as_str().unwrap().into(),
                kind: f[1].as_str().unwrap().into(),
                lang: f[2].as_str().unwrap().into(),
                body: f[3].as_str().unwrap().into(),
            }
        })
        .collect()
}
#[derive(Clone, Default)]
struct Store {
    m: Vec<u32>,
    bytes: Vec<u8>,
    queue: Vec<u8>,
    toast: Vec<u8>,
}
impl Store {
    // The loans for one K call: what the session holds (header and entry
    // rows, log bytes, toast and queue bytes, as K counts them) plus room
    // for this call that doubles only while K refuses for want of it. The
    // session keeps nothing else, so its memory follows what it holds, not
    // how many calls it has seen (audit F5).
    fn lend(&self, cap: usize, extra: usize) -> Store {
        let keep = |v: &[u8], used: u32, room: usize| {
            let used = (used as usize).min(v.len());
            let mut x = Vec::with_capacity(used + room);
            x.extend_from_slice(&v[..used]);
            x.resize(width((used + room).min(u32::MAX as usize)) as usize, 0);
            x
        };
        let rows = (24 + 6 * self.m[1] as usize).min(self.m.len());
        let words = (rows.max(30) + 12 * cap).min(u32::MAX as usize);
        let mut m = Vec::with_capacity(words);
        m.extend_from_slice(&self.m[..rows]);
        m.resize(width(words) as usize, 0);
        Store {
            m,
            bytes: keep(&self.bytes, self.m[0], cap.saturating_mul(4096 + extra)),
            queue: keep(&self.queue, self.m[18], cap.saturating_mul(512)),
            toast: keep(&self.toast, self.m[15], cap.saturating_mul(512 + extra)),
        }
    }
    fn held(&self) -> usize {
        4 * self.m.capacity() + self.bytes.capacity() + self.queue.capacity() + self.toast.capacity()
    }
}
struct Session {
    store: Store,
    cwd: String,
    keys: Keys,
}
fn mask(keys: &Keys) -> u32 {
    k::ha_mask(&keys.values).unwrap()
}
impl Session {
    fn new(opts: Options) -> Self {
        let keys = Keys::load(opts.config_dir);
        let mut store = Store {
            m: vec![0; 128],
            bytes: vec![0; opts.cwd.len() + 4096],
            queue: vec![0; 512],
            toast: vec![0; 512],
        };
        assert!(k::ha_init(
            &mut store.m,
            &mut store.bytes,
            opts.cwd.as_bytes(),
            mask(&keys)
        )
        .unwrap());
        Self {
            store,
            cwd: opts.cwd,
            keys,
        }
    }
    fn view(&self, mode: &str) -> Value {
        let v = &self.store;
        let mut b = vec![0; 4096];
        loop {
            let n = k::ha_view(
                &v.m,
                &v.bytes,
                &v.queue,
                &v.toast,
                self.cwd.as_bytes(),
                mode.as_bytes(),
                &mut b,
            )
            .unwrap();
            if n > 0 {
                return read(&mut &b[..n as usize]);
            }
            b.resize(grow(b.len()) as usize, 0)
        }
    }
    fn advance(&mut self, printed: &str, seq: i64, kind: &str, a: &str, arg: &str, notice: bool) {
        let scrubbed;
        let s = if k::ha_redact_prompt(kind.as_bytes(), notice).unwrap() {
            scrubbed = keys::scrub(keys::trim(a), &self.keys.secrets());
            &scrubbed
        } else {
            a
        };
        let mut cap = 1;
        let mut next = loop {
            let mut v = self.store.lend(cap, s.len() + arg.len() + printed.len());
            if k::ha_session(
                &mut v.m,
                &mut v.bytes,
                &mut v.queue,
                &mut v.toast,
                self.cwd.as_bytes(),
                printed.as_bytes(),
                seq,
                kind.as_bytes(),
                s.as_bytes(),
                arg.as_bytes(),
                notice,
            )
            .unwrap()
            {
                break v;
            }
            assert!(cap < 1 << 32, "K refused the largest session loans");
            cap *= 2
        };
        if next.m[16] != 0 {
            let result = if next.m[16] == 1 {
                let mut filename = [0; 64];
                let len = k::ha_image_path(std::process::id(), next.m[17], &mut filename).unwrap();
                let path = std::env::temp_dir()
                    .join(std::str::from_utf8(&filename[..len as usize]).unwrap());
                let mut png = [0; 1620];
                let n = k::ha_png(&mut png).unwrap();
                assert_eq!(n, 1620);
                std::fs::write(&path, &png[..n as usize])
                    .map(|_| path.display().to_string())
                    .map_err(|e| e.to_string())
            } else {
                let name = keys::NAMES[next.m[16] as usize - 2];
                self.keys.set(name, arg).map(|_| name.to_owned())
            };
            let failed = result.is_err();
            let msg = result.unwrap_or_else(|e| e);
            // K refuses only for want of room: an entry row, log or toast
            // bytes. Retry the completion with larger loans, as above.
            let mut cap = 1;
            next = loop {
                let mut v = next.lend(cap, msg.len());
                if k::ha_complete(
                    &mut v.m,
                    &mut v.bytes,
                    &mut v.toast,
                    mask(&self.keys),
                    failed,
                    arg.is_empty(),
                    msg.as_bytes(),
                )
                .unwrap()
                {
                    break v;
                }
                // Past 2^32 every loan is already u32::MAX long.
                assert!(cap < 1 << 32, "K refused the largest session loans");
                cap *= 2
            };
        }
        self.store = next
    }
}
#[derive(Clone)]
pub struct HarnessData {
    inner: Arc<Mutex<Session>>,
}
impl Default for HarnessData {
    fn default() -> Self {
        Self::new(Options::default())
    }
}
impl HarnessData {
    pub fn new(opts: Options) -> Self {
        Self {
            inner: Arc::new(Mutex::new(Session::new(opts))),
        }
    }
    fn access<T>(&self, op: u32, action: impl FnOnce(&mut Session) -> T) -> T {
        let mut step = 0;
        let mut ok = true;
        let mut guard = None;
        let mut action = Some(action);
        let mut result = None;
        loop {
            step = k::ha_access(op, step, ok, false).unwrap();
            match step {
                1 => match self.inner.lock() {
                    Ok(g) => guard = Some(g),
                    Err(_) => ok = false,
                },
                2..=7 => result = Some(action.take().unwrap()(guard.as_deref_mut().unwrap())),
                8 | 12 => drop(guard.take()),
                9 => return result.unwrap(),
                11 => panic!("poisoned session"),
                _ => unreachable!(),
            }
        }
    }
    pub fn push_background_notice(&self, t: &str) {
        self.access(2, |s| s.advance("", 0, "", t, "", true))
    }
    pub fn retired_count(&self) -> usize {
        self.access(3, |s| s.store.m[3] as usize)
    }
    pub fn entry_count(&self) -> usize {
        self.access(3, |s| s.store.m[1] as usize)
    }
    pub fn active_model(&self) -> String {
        let Value::Record(r) = self.access(4, |s| s.view("inline")) else {
            unreachable!()
        };
        r[0].as_str().unwrap().into()
    }
    pub fn entry_models(&self) -> Vec<(String, String)> {
        self.access(5, |s| {
            let mut b = vec![0; 256];
            loop {
                let n = k::ha_models(&s.store.m, &mut b).unwrap();
                if n == 0 {
                    b.resize(grow(b.len()) as usize, 0);
                    continue;
                }
                let Value::List(entries) = read(&mut &b[..n as usize]) else {
                    unreachable!()
                };
                return entries
                    .iter()
                    .map(|v| {
                        let Value::Record(f) = v else { unreachable!() };
                        (f[0].as_str().unwrap().into(), f[1].as_str().unwrap().into())
                    })
                    .collect();
            }
        })
    }
}
impl CallHandler for HarnessData {
    fn call(&mut self, src: &str, args: &[Value]) -> Result<Value, String> {
        let mut b = vec![0; src.len() + 32];
        let n = k::ha_select(src.as_bytes(), &mut b).unwrap();
        if n > 0 {
            b.truncate(n as usize);
            return Err(String::from_utf8(b).unwrap());
        }
        let get = |i| args.get(i).and_then(Value::as_str).unwrap_or("");
        let seq = args.get(3).and_then(Value::as_number).unwrap_or(0.) as i64;
        self.access(6, |s| {
            s.advance(get(1), seq, get(4), get(5), get(6), false);
            Ok(s.view(get(0)))
        })
    }
    fn poll_changed(&mut self) -> bool {
        self.access(1, |s| k::ha_poll(&mut s.store.m).unwrap())
    }
}
#[cfg(test)]
mod loans {
    use super::*;
    // Audit F5: after many host completions the session must hold what Rust's
    // SessionState holds here (one entry and one toast), not loans that grew
    // with each completion. 4,096 key removals, each a host write and a K
    // completion, must leave the loans no larger than after 16.
    #[test]
    fn session_loans_stay_bounded() {
        let dir = std::env::temp_dir().join(format!("harness-loans-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut h = HarnessData::new(Options { config_dir: Some(dir.clone()), cwd: "/w".into() });
        let mut held = vec![];
        for seq in 1..=4096 {
            let args = ["inline", "", ""].map(Value::str).into_iter()
                .chain([Value::Number(seq as f64)])
                .chain(["setKey", "openai", ""].map(Value::str))
                .collect::<Vec<_>>();
            h.call("session", &args).unwrap();
            if seq == 16 || seq == 4096 {
                held.push(h.inner.lock().unwrap().store.held());
            }
        }
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(held[1] <= held[0], "session loans grew from {} to {} bytes", held[0], held[1]);
    }
}
