"""Additional skip controls for the caller's typed providers. Run after check.sh."""
import os
from pathlib import Path
import subprocess
import sys

out = Path(sys.argv[1]).resolve()
paired = out / 'paired'
os.chdir(paired)
os.environ['CARGO_PKG_NAME'] = 'exact-game-core'
fixture = Path(os.environ['RUST_TREE'], 'game/core/tests/frozen_snapshot_018.rs').read_text()
game = fixture[fixture.index('mod content_and_paged_game'):fixture.index('#[test]')]
Path('providers.rs').write_text('''
use exact_game_core::{components, Component, Content, Data, Game, Identity, Input,
    PagedMap, PagedVec, Registration, Sim, World, AutosaveTracker, assemble_autosave};
use exact_game_durable::FaultStore;
''' + game + '''
fn main() {
    use content_and_paged_game::{G, Palette};
    let content = Content::default();
    let digest = content.add(exact_game_core::data::encode(&Palette {
        entries: [1,2,3,4,5,6,7,8]
    }));
    let mut sim = Sim::new_with::<G>(128,9,Identity {logic:7,content:3},
        &content,&[(Palette::ID,digest)]).unwrap();
    let frozen = sim.freeze();
    println!("{:?}",frozen.supplied_content());
    println!("{}",frozen.open::<G>().unwrap().hash());
    let mut store = FaultStore::default();
    let mut tracker = AutosaveTracker::new("x").unwrap();
    for _ in 0..2 {
        let d = tracker.capture_delta(&sim);
        println!("{} {}",d.rows_encoded(),d.spans_encoded());
        println!("{:?}",tracker.commit(&mut store,d));
        println!("{:?}",assemble_autosave(&store,"x"));
        sim.step(1);
    }
    skips::run();
}

// Each scenario makes one adapter call observable: delta names seed the
// attempt and are reclaimed, a waiting Keep coalesces with the queue tail,
// one dirty column of two is chosen, and a mostly rewritten blob compacts.
mod skips {
    use exact_game_core::{components, assemble_autosave, AutosaveTracker, BackgroundSaver,
        Data, Game, Identity, Input, Registration, Sim, World};
    use exact_game_durable::{FaultStore, Refusal, Step, Store};
    use std::sync::{Arc, Condvar, Mutex};
    #[derive(Clone, Copy, Debug, PartialEq, Data)]
    #[data(name = "archives.skips.Pos")]
    pub struct Pos { pub n: u32 }
    #[derive(Clone, Copy, Debug, PartialEq, Data)]
    #[data(name = "archives.skips.Vel")]
    pub struct Vel { pub v: u32 }
    // A wide column outweighs the generation and alive spans, so a blob
    // whose column pages are mostly rewritten falls under a quarter live.
    #[derive(Clone, Copy, Debug, PartialEq, Data)]
    #[data(name = "archives.skips.Wide")]
    pub struct Wide { pub w: [u32; 31] }
    components! { saved: [Pos, Vel, Wide], resources: [], }
    pub struct Two;
    impl Game for Two {
        type Args = u32;
        fn registration() -> Registration { Registration::new().list(list()).page_rows(64) }
        fn setup(w: &mut World, n: &u32) {
            for i in 0..*n {
                let e = w.spawn(Pos { n: i });
                w.insert(e, Vel { v: i });
            }
        }
        fn tick(w: &mut World, _: &Input, _: &u32) {
            for (e, mut v) in w.query::<&mut Vel>().iter() {
                if e.index < 256 { v.v += 1; }
            }
        }
    }
    // Mixed words keep the wide column from compressing away.
    fn mix(x: u32, k: u32) -> u32 {
        (x ^ k.wrapping_mul(0x9e3779b9)).wrapping_mul(0x85ebca6b).rotate_left(13).wrapping_mul(0xc2b2ae35)
    }
    pub struct One;
    impl Game for One {
        type Args = u32;
        fn registration() -> Registration { Registration::new().list(list()).page_rows(64) }
        fn setup(w: &mut World, n: &u32) {
            for i in 0..*n {
                let e = w.spawn(Pos { n: i });
                w.insert(e, Wide { w: std::array::from_fn(|k| mix(i, k as u32)) });
            }
        }
        fn tick(w: &mut World, _: &Input, _: &u32) {
            for (e, mut p) in w.query::<&mut Wide>().iter() {
                if e.index < 576 { p.w = std::array::from_fn(|k| mix(p.w[k], k as u32)); }
            }
        }
    }
    fn digest(b: &[u8]) -> u64 {
        b.iter().fold(0xcbf29ce484222325u64, |h, x| (h ^ u64::from(*x)).wrapping_mul(0x100000001b3))
    }
    #[derive(Clone, Default)]
    struct Gate(Arc<(Mutex<(bool, bool, Vec<String>)>, Condvar)>);
    impl Store for Gate {
        fn put(&mut self, k: &str, b: &[u8]) -> Result<(), Refusal> {
            let (m, cv) = &*self.0;
            let mut s = m.lock().unwrap();
            s.2.push(format!("put {k} {:x}", digest(b)));
            s.0 = true;
            cv.notify_all();
            while !s.1 { s = cv.wait(s).unwrap(); }
            Ok(())
        }
        fn get(&self, _: &str) -> Result<Option<Vec<u8>>, Refusal> { Ok(None) }
        fn drop(&mut self, _: &str) -> Result<(), Refusal> { Ok(()) }
        fn names(&self) -> Result<Vec<String>, Refusal> { Ok(Vec::new()) }
    }
    pub fn run() {
        let id = Identity { logic: 3, content: 4 };
        // Dirty selection, attempts from delta names, and reclaim.
        let mut sim = Sim::new::<Two>(320, 5, id).unwrap();
        let mut store = FaultStore::default();
        let mut t = AutosaveTracker::new("x").unwrap();
        let d = t.capture_delta(&sim);
        println!("{} {} {:?}", d.spans_encoded(), d.rows_encoded(), t.commit(&mut store, d));
        sim.step(1);
        let d = t.capture_delta(&sim);
        println!("{} {} {:?}", d.spans_encoded(), d.rows_encoded(), t.commit(&mut store, d));
        store.put("x-d-0000000000000009", b"orphan").unwrap();
        store.put("x-d-000000000000000g", b"other").unwrap();
        let mut t = AutosaveTracker::open("x", &store).unwrap();
        println!("{}", t.adopt_loaded_sim(&sim));
        sim.step(1);
        let d = t.capture_delta(&sim);
        println!("{} {} {:?}", d.spans_encoded(), d.rows_encoded(), t.commit(&mut store, d));
        let mut names = store.names().unwrap();
        names.sort();
        println!("{names:?} {:?}", assemble_autosave(&store, "x").map(|b| digest(&b)));
        // A mostly rewritten baseline is compacted into the next delta.
        let mut sim = Sim::new::<One>(640, 6, id).unwrap();
        let mut store = FaultStore::default();
        let mut t = AutosaveTracker::new("y").unwrap();
        for _ in 0..3 {
            let d = t.capture_delta(&sim);
            println!("{:?}", t.commit(&mut store, d));
            sim.step(1);
        }
        println!("{:?}", assemble_autosave(&store, "y").map(|b| digest(&b)));
        // Two commits; the newest root is then damaged below.
        let mut sim = Sim::new::<Two>(320, 7, id).unwrap();
        let mut store = FaultStore::default();
        let mut t = AutosaveTracker::new("z").unwrap();
        for _ in 0..2 {
            let d = t.capture_delta(&sim);
            println!("{:?}", t.commit(&mut store, d));
            sim.step(1);
        }
        // A span whose bytes match its digest but whose run count passes the
        // data loads, then fails assembly: the reader falls back to the
        // older root. The newest root's first span of blob 2 is repointed.
        let name = "z-d-0000000000000002";
        let mut blob = store.get(name).unwrap().unwrap();
        let first = 5 + u32::from_le_bytes(blob[17..21].try_into().unwrap());
        let raw = 1000u32.to_le_bytes();
        let at = blob.len() as u32;
        blob.push(0);
        blob.extend(4u32.to_le_bytes());
        blob.extend(raw);
        store.put(name, &blob).unwrap();
        let mut h = exact_game_core::data::Hasher::new();
        h.bytes(&raw);
        let span_hash = h.finish();
        let mut key = 2u64.to_le_bytes().to_vec();
        key.extend(16u32.to_le_bytes());
        key.extend(first.to_le_bytes());
        for slot in ["z-r-a", "z-r-b"] {
            let mut root = store.get(slot).unwrap().unwrap();
            if let Some(q) = root.windows(16).position(|w| w == key.as_slice()) {
                root[q + 8..q + 12].copy_from_slice(&at.to_le_bytes());
                root[q + 12..q + 16].copy_from_slice(&9u32.to_le_bytes());
                root[q + 16..q + 24].copy_from_slice(&span_hash.to_le_bytes());
                let mut h = exact_game_core::data::Hasher::new();
                h.bytes(&root[16..]);
                root[8..16].copy_from_slice(&h.finish().to_le_bytes());
                println!("repointed {slot}");
                store.put(slot, &root).unwrap();
            }
        }
        println!("{:?}", assemble_autosave(&store, "z").map(|b| digest(&b)));
        // A failed root put leaves the tracker uncertain; the next commit
        // recovers its baseline from the store.
        let mut store = FaultStore::default().stopping_on_call(Step::Rename, 3);
        let mut t = AutosaveTracker::new("u").unwrap();
        for _ in 0..2 {
            let d = t.capture_delta(&sim);
            println!("{:?} {}", t.commit(&mut store, d), t.is_uncertain());
            sim.step(1);
        }
        let mut store = store.reopen();
        let d = t.capture_delta(&sim);
        println!("{:?} {}", t.commit(&mut store, d), t.is_uncertain());
        println!("{:?}", assemble_autosave(&store, "u").map(|b| digest(&b)));
        // Failed drops leave reclaim owed until a later commit drops the orphan.
        let mut store = FaultStore::default();
        store.put("w-d-0000000000000009", b"orphan").unwrap();
        let mut store = store.stopping(Step::Drop);
        let mut t = AutosaveTracker::open("w", &store).unwrap();
        let d = t.capture_delta(&sim);
        println!("{:?} {}", t.commit(&mut store, d), t.reclaim_owed());
        let mut store = store.reopen();
        sim.step(1);
        let d = t.capture_delta(&sim);
        println!("{:?} {}", t.commit(&mut store, d), t.reclaim_owed());
        let mut names = store.names().unwrap();
        names.sort();
        println!("{names:?}");
        // Keeps of one name coalesce behind the job the worker holds.
        let gate = Gate::default();
        let bg = BackgroundSaver::spawn(gate.clone());
        let f1 = sim.freeze();
        sim.step(1);
        let f2 = sim.freeze();
        sim.step(1);
        let f3 = sim.freeze();
        bg.submit_keep("k", f1);
        {
            let (m, cv) = &*gate.0;
            let mut s = m.lock().unwrap();
            while !s.0 { s = cv.wait(s).unwrap(); }
        }
        bg.submit_keep("k", f2);
        bg.submit_keep("k", f3);
        {
            let (m, cv) = &*gate.0;
            m.lock().unwrap().1 = true;
            cv.notify_all();
        }
        println!("{:?} {:?}", bg.flush(), bg.poll_status());
        println!("{:?}", gate.0 .0.lock().unwrap().2);
    }
}
''')
common = ['rustc','--edition','2021','-Lnative='+str(out),
          *Path('../libs').read_text().splitlines(), *Path('externs').read_text().splitlines()]
stock = Path(os.environ['CARGO_TARGET_DIR'])/'debug/libexact_game_core.rlib'
for name, lib in [('stock', stock), ('archive', 'libbackend.rlib')]:
    subprocess.run([*common, '--extern', 'exact_game_core='+str(lib),
                    'providers.rs','-o','providers-'+name], check=True)
expected = subprocess.check_output(['./providers-stock'], timeout=300)
assert subprocess.check_output(['./providers-archive'], timeout=300) == expected
for op in ['pin', 'page', 'resource_reply', 'count_span', 'resource', 'header', 'expand', 'ack',
           'attempt', 'tail_slot', 'sparse', 'dirty', 'reclaimed', 'adopt', 'compact', 'extra',
           'observe', 'reclaim', 'scan', 'target', 'fallback', 'debt', 'recovered', 'finish',
           'next', 'shutdown']:
    entry = 'gc_archives_'+op
    try:
        r = subprocess.run(['./providers-archive'], env={**os.environ,'SKIP_ENTRY':entry},
                           capture_output=True, timeout=60)
    except subprocess.TimeoutExpired:
        print(entry,'hung-60s','refused')
        continue
    assert ('skipped '+entry).encode() in r.stderr, entry
    assert r.returncode or r.stdout != expected, entry
    print(entry,'refused')
# The crate's own unit test is the only caller of these entries: build the
# skip-seeded backend as a test binary and require that test to fail.
subprocess.run(['rustc','--edition','2021','--test','--crate-name','backend','-Lnative='+str(out),
                *Path('../libs').read_text().splitlines(), *Path('externs').read_text().splitlines(),
                'integrated/game/core/src/lib.rs','-o','backend-tests'],
               env={**os.environ,'GC_ABI':str(paired/'controls.rs')}, check=True)
unit = ['./backend-tests', '--exact', '--nocapture',
        'save::autosave::assemble::tests::assemble_column_spans_refuses_u32_overflow_instead_of_panicking']
r = subprocess.run(unit, capture_output=True, timeout=300)
assert r.returncode == 0 and b'1 passed' in r.stdout, r.stdout
for op in ['delta', 'push', 'hash', 'merge', 'read_span']:
    entry = 'gc_archives_'+op
    r = subprocess.run(unit, env={**os.environ,'SKIP_ENTRY':entry}, capture_output=True, timeout=300)
    assert ('skipped '+entry).encode() in r.stderr, entry
    assert r.returncode, entry
    print(entry,'refused')
