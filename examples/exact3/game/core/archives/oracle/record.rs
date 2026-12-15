use exact_game_core::AutosaveError;
use exact_game_durable::{Refusal, Store};
use std::cell::RefCell;
#[allow(dead_code, unused_imports)]
mod gc {
    include!(env!("GC_ABI"));
}
#[path = "auto.rs"]
mod auto;
mod reader {
    include!(env!("READER_ADAPTER"));
}
type Log = Vec<(String, Result<Option<Vec<u8>>, Refusal>)>;
struct Probe<'a, S>(&'a S, RefCell<Log>);
impl<S: Store> Store for Probe<'_, S> {
    fn put(&mut self, _: &str, _: &[u8]) -> Result<(), Refusal> {
        unreachable!()
    }
    fn drop(&mut self, _: &str) -> Result<(), Refusal> {
        unreachable!()
    }
    fn names(&self) -> Result<Vec<String>, Refusal> {
        unreachable!()
    }
    fn get(&self, key: &str) -> Result<Option<Vec<u8>>, Refusal> {
        let r = self.0.get(key);
        self.1.borrow_mut().push((key.into(), r.clone()));
        r
    }
}
struct Replay(RefCell<Log>);
impl Store for Replay {
    fn put(&mut self, _: &str, _: &[u8]) -> Result<(), Refusal> {
        unreachable!()
    }
    fn drop(&mut self, _: &str) -> Result<(), Refusal> {
        unreachable!()
    }
    fn names(&self) -> Result<Vec<String>, Refusal> {
        unreachable!()
    }
    fn get(&self, key: &str) -> Result<Option<Vec<u8>>, Refusal> {
        let (name, r) = self.0.borrow_mut().remove(0);
        assert_eq!(key, name);
        r
    }
}
fn assemble_autosave<S: Store>(store: &S, prefix: &str) -> Result<Vec<u8>, AutosaveError> {
    let p = Probe(store, RefCell::default());
    let expected = exact_game_core::assemble_autosave(&p, prefix);
    let log = p.1.into_inner();
    let mut w = exact_game_core::data::Writer::new();
    w.str(prefix);
    w.len(log.len());
    for (name, res) in &log {
        w.str(name);
        match res {
            Ok(Some(b)) => {
                w.u8(1);
                w.bytes(b)
            }
            Ok(None) => w.u8(0),
            Err(e) => {
                w.u8(2);
                w.str(&format!("{e:?}"))
            }
        }
    }
    match &expected {
        Ok(b) => {
            w.u8(1);
            w.bytes(b)
        }
        Err(e) => {
            w.u8(0);
            w.str(&format!("{e:?}"))
        }
    }
    record("assembly", w.as_bytes());
    let r = Replay(RefCell::new(log));
    let got = reader::assemble_autosave(&r, prefix);
    assert!(r.0.borrow().is_empty());
    assert_eq!(got, expected);
    expected
}
fn record(kind: &str, b: &[u8]) {
    use std::io::Write;
    let t = std::thread::current();
    let name = t.name().unwrap();
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(format!("trace/{kind}-{name}"))
        .unwrap();
    f.write_all(&u32::try_from(b.len()).unwrap().to_le_bytes())
        .unwrap();
    f.write_all(b).unwrap();
}

#[path = "frozen_cases.rs"]
mod frozen_cases;
use exact_game_core::{FrozenSnapshot, LoadError, Sim};
mod chance {
    pub use exact_game_core::CHANCE_ID;
}
mod data {
    pub use exact_game_core::data::DecodeError;
}
mod compact {
    include!(env!("COMPACT_ADAPTER"));
}
fn compact_case(b: &[u8]) {
    let want = exact_game_core::compact_save(b);
    let mut w = exact_game_core::data::Writer::new();
    w.bytes(b);
    match &want {
        Ok(bytes) => {
            w.u8(1);
            w.bytes(bytes)
        }
        Err(e) => {
            w.u8(0);
            w.str(&format!("{e:?}"))
        }
    }
    record("compact", w.as_bytes());
    assert_eq!(compact::compact_save(b), want);
}
fn capture(sim: &Sim) -> FrozenSnapshot {
    let snap = sim.freeze();
    if !snap.supplied_content().is_empty() {
        let mut store = exact_game_durable::FaultStore::default();
        let mut t = AutosaveTracker::new("content").unwrap();
        let base = t.capture_delta(sim);
        t.logged(&mut store, base).unwrap();
        assert_eq!(assemble_autosave(&store, "content").unwrap(), sim.save());
        let next = t.capture_delta(sim);
        assert_eq!(t.logged(&mut store, next).unwrap().puts, 1);
        let old = t.capture_delta(sim);
        t.invalidate_history();
        assert_eq!(t.logged(&mut store, old), Err(AutosaveError::StaleHistory));
    }
    let b = snap.uncompressed_bytes();
    let desc = gc::gc_sim_freeze(
        b,
        sim.tick().0,
        u32::try_from(snap.supplied_content().len()).unwrap(),
    )
    .unwrap();
    let id = gc::gc_frozen_snapshot_identity(&desc).unwrap();
    assert_eq!(
        (id.logic, id.content),
        (snap.identity().logic, snap.identity().content)
    );
    assert_eq!(gc::gc_frozen_snapshot_tick(&desc).unwrap(), snap.tick().0);
    assert_eq!(
        gc::gc_frozen_snapshot_supplied_content(&desc).unwrap() as usize,
        snap.supplied_content().len()
    );
    assert_eq!(
        gc::gc_frozen_snapshot_uncompressed_bytes(&desc).unwrap() as usize,
        b.len()
    );
    assert_eq!(
        gc::gc_frozen_snapshot_open(&desc).unwrap(),
        !snap.supplied_content().is_empty()
    );
    compact_case(b);
    compact_case(&snap.to_save_bytes().unwrap());
    snap
}
#[test]
fn tiny() {
    let mut w = exact_game_core::data::Writer::new();
    w.raw(b"EXACT3GS");
    w.u32(3);
    w.u64(11);
    w.u64(22);
    w.u32(60);
    w.u64(chance::CHANCE_ID);
    w.u8(3);
    w.len(1);
    w.u64(10);
    w.u8(0);
    w.u8(3);
    w.len(1);
    w.u64(12);
    w.u8(1);
    w.u64(85);
    w.u64(8);
    w.u64(42);
    for bytes in [
        b"args".as_slice(),
        b"c",
        b"alloc",
        &[3; 512],
        b"",
        b"i",
        b"m",
        b"q",
    ] {
        w.bytes(bytes);
    }
    w.u64(91);
    w.len(2);
    w.str("B");
    w.bytes(b"v");
    w.str("A");
    w.bytes(b"cap");
    let b = w.into_bytes();
    assert!(exact_game_core::compact_save(&b).is_ok());
    compact_case(&b);
    for i in 0..b.len() {
        compact_case(&b[..i]);
    }
    for i in [0, 8, 32, 40, 41, 53, 54, 67, 68, b.len() - 5] {
        let mut bad = b.clone();
        bad[i] ^= 255;
        compact_case(&bad);
    }
}

// A forwarding Store preserves the exact result of every request, including
// failures that consumed their one-shot fault. Record bytes before returning.
struct CommitStore<'a, S>(&'a mut S, RefCell<exact_game_core::data::Writer>);
impl<S: Store> Store for CommitStore<'_, S> {
    fn put(&mut self, key: &str, b: &[u8]) -> Result<(), Refusal> {
        let result = self.0.put(key, b);
        let mut w = self.1.borrow_mut();
        w.u8(1);
        w.str(key);
        w.bytes(b);
        w.str(&format!("{result:?}"));
        result
    }
    fn drop(&mut self, key: &str) -> Result<(), Refusal> {
        let result = self.0.drop(key);
        let mut w = self.1.borrow_mut();
        w.u8(2);
        w.str(key);
        w.str(&format!("{result:?}"));
        result
    }
    fn names(&self) -> Result<Vec<String>, Refusal> {
        let result = self.0.names();
        let mut w = self.1.borrow_mut();
        w.u8(3);
        w.str(&format!("{result:?}"));
        result
    }
    fn get(&self, key: &str) -> Result<Option<Vec<u8>>, Refusal> {
        let result = self.0.get(key);
        let mut w = self.1.borrow_mut();
        w.u8(4);
        w.str(key);
        match &result {
            Ok(Some(b)) => {
                w.u8(1);
                w.bytes(b)
            }
            Ok(None) => w.u8(0),
            Err(e) => {
                w.u8(2);
                w.str(&format!("{e:?}"))
            }
        }
        result
    }
}
use exact_game_core::{AutosaveDelta, AutosaveStats, AutosaveTracker};
trait Logged {
    fn logged<S: Store>(
        &mut self,
        s: &mut S,
        d: AutosaveDelta,
    ) -> Result<AutosaveStats, AutosaveError>;
}
impl Logged for AutosaveTracker {
    fn logged<S: Store>(
        &mut self,
        s: &mut S,
        d: AutosaveDelta,
    ) -> Result<AutosaveStats, AutosaveError> {
        let mut w = exact_game_core::data::Writer::new();
        w.u64(d.captured_revision().0);
        w.u64(d.spans_encoded());
        w.u64(d.rows_encoded());
        let mut probe = CommitStore(s, RefCell::new(w));
        let r = self.commit(&mut probe, d);
        let mut w = probe.1.into_inner();
        w.u8(0);
        w.str(&format!("{r:?}"));
        w.bool(self.is_uncertain());
        w.bool(self.reclaim_owed());
        record("commit", w.as_bytes());
        r
    }
}
