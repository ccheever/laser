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
fn blocks(s: &str) -> Vec<(String, u32, String, String)> {
    let mut result = vec![];
    for (tag, label, body) in markdown::segments(s) {
        let mut widths = vec![0; body.len() + 1];
        let mut b = vec![0; 256 + 40 * body.len() + label.len()];
        loop {
            let n =
                k::ha_blocks(tag, label.as_bytes(), body.as_bytes(), &mut widths, &mut b).unwrap();
            if n == 0 {
                b.resize(b.len() * 2, 0);
                continue;
            }
            let Value::List(items) = read(&mut &b[..n as usize]) else {
                unreachable!()
            };
            for item in items.iter() {
                let Value::Record(f) = item else {
                    unreachable!()
                };
                result.push((
                    f[0].as_str().unwrap().into(),
                    f[1].as_number().unwrap() as u32,
                    f[2].as_str().unwrap().into(),
                    f[3].as_str().unwrap().into(),
                ))
            }
            break;
        }
    }
    result
}
pub fn markdown_to_blocks(md: &str) -> Vec<Block> {
    let mut rows = blocks(md);
    if rows.is_empty() {
        rows.push(("text".into(), 0, "".into(), "".into()))
    }
    rows.into_iter()
        .enumerate()
        .map(|(i, (kind, _, lang, body))| Block {
            id: format!("b{i}"),
            kind,
            lang,
            body,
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
struct Session {
    store: Store,
    cwd: String,
    keys: Keys,
}
fn mask(keys: &Keys) -> u32 {
    keys::NAMES[..3]
        .iter()
        .enumerate()
        .fold(0, |bits, (i, name)| bits | ((keys.has(name) as u32) << i))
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
            b.resize(b.len() * 2, 0)
        }
    }
    fn advance(&mut self, printed: &str, seq: i64, kind: &str, a: &str, arg: &str, notice: bool) {
        let scrubbed;
        let s = if !notice && kind == "submit" {
            scrubbed = keys::scrub(keys::trim(a), &self.keys.secrets());
            &scrubbed
        } else {
            a
        };
        let mut cap = 1;
        let mut next = loop {
            let mut v = self.store.clone();
            v.m.resize(v.m.len() * cap, 0);
            v.bytes.resize(v.bytes.len() * cap, 0);
            v.toast.resize(v.toast.len() * cap, 0);
            v.queue.resize(v.queue.len() * cap, 0);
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
            cap *= 2
        };
        if next.m[16] != 0 {
            let result = if next.m[16] == 1 {
                let path = std::env::temp_dir().join(format!(
                    "exact3-harness-{}-{}.png",
                    std::process::id(),
                    next.m[17]
                ));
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
            next.bytes.resize(next.bytes.len() + msg.len() + 64, 0);
            next.toast.resize(next.toast.len() + msg.len() + 64, 0);
            assert!(k::ha_complete(
                &mut next.m,
                &mut next.bytes,
                &mut next.toast,
                mask(&self.keys),
                failed,
                arg.is_empty(),
                msg.as_bytes()
            )
            .unwrap())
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
    pub fn push_background_notice(&self, t: &str) {
        self.inner.lock().unwrap().advance("", 0, "", t, "", true)
    }
    pub fn retired_count(&self) -> usize {
        self.inner.lock().unwrap().store.m[3] as usize
    }
    pub fn entry_count(&self) -> usize {
        self.inner.lock().unwrap().store.m[1] as usize
    }
    pub fn active_model(&self) -> String {
        let Value::Record(r) = self.inner.lock().unwrap().view("inline") else {
            unreachable!()
        };
        r[0].as_str().unwrap().into()
    }
    pub fn entry_models(&self) -> Vec<(String, String)> {
        let Value::Record(r) = self.inner.lock().unwrap().view("fullscreen") else {
            unreachable!()
        };
        let Value::List(entries) = &r[7] else {
            unreachable!()
        };
        entries
            .iter()
            .filter_map(|v| {
                let Value::Record(f) = v else { unreachable!() };
                let model = f[5].as_str()?;
                (!model.is_empty()).then(|| (f[1].as_str().unwrap().into(), model.into()))
            })
            .collect()
    }
}
impl CallHandler for HarnessData {
    fn call(&mut self, src: &str, args: &[Value]) -> Result<Value, String> {
        if src != "session" {
            return Err(format!("unknown harness source `{src}`"));
        }
        let get = |i| args.get(i).and_then(Value::as_str).unwrap_or("");
        let seq = args.get(3).and_then(Value::as_number).unwrap_or(0.) as i64;
        let mut s = self.inner.lock().unwrap();
        s.advance(get(1), seq, get(4), get(5), get(6), false);
        Ok(s.view(get(0)))
    }
    fn poll_changed(&mut self) -> bool {
        k::ha_poll(&mut self.inner.lock().unwrap().store.m).unwrap()
    }
}
