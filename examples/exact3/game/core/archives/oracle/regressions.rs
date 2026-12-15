// Compile unchanged against each library. Compare both published blobs,
// assembled bytes and reloaded state after updating a disordered root.
use exact_game_core::{
    assemble_autosave, components,
    data::{Hasher, Reader, Shape, Writer},
    AutosaveError, AutosaveTracker, Data, Game, Identity, Input, Registration, Sim, World,
    CHANCE_ID,
};
use exact_game_durable::{FaultStore, Refusal, Store};

#[derive(Clone, Copy, Data)]
#[data(name = "archives.Row")]
struct Row {
    n: u32,
}
components! { saved: [Row], resources: [], }
struct G;
impl Game for G {
    type Args = u32;
    fn registration() -> Registration {
        Registration::new().list(list()).page_rows(64)
    }
    fn setup(w: &mut World, _: &u32) {
        for n in 0..140 {
            w.spawn(Row { n });
        }
    }
    fn tick(w: &mut World, _: &Input, _: &u32) {
        for (e, mut row) in w.query::<&mut Row>().iter() {
            if e.index == 130 {
                row.n += 1;
            }
        }
    }
}
fn seal(root: &mut [u8]) {
    let mut h = Hasher::new();
    h.bytes(&root[16..]);
    root[8..16].copy_from_slice(&h.finish().to_le_bytes());
}
fn unsorted() {
    let mut sim = Sim::new::<G>(
        1,
        2,
        Identity {
            logic: 9,
            content: 7,
        },
    )
    .unwrap();
    let mut store = FaultStore::default();
    let mut t = AutosaveTracker::new("u").unwrap();
    t.commit(&mut store, t.capture_delta(&sim)).unwrap();
    let mut root = store.get("u-r-a").unwrap().unwrap();
    let mut r = Reader::new(&root);
    r.take(60).unwrap();
    Shape::decode(&mut r).unwrap();
    r.take(32).unwrap();
    for _ in 0..2 {
        let n = r.len().unwrap();
        r.take(n * 32).unwrap();
    }
    let _cols = r.len().unwrap();
    r.u64().unwrap();
    Shape::decode(&mut r).unwrap();
    assert_eq!(r.len().unwrap(), 3);
    let at = r.position();
    root[at..at + 64].rotate_left(32);
    seal(&mut root);
    store.put("u-r-a", &root).unwrap();
    let mut t = AutosaveTracker::open("u", &store).unwrap();
    assert!(t.adopt_loaded_sim(&sim));
    sim.step(1);
    let d = t.capture_delta(&sim);
    assert_eq!(d.spans_encoded(), 1);
    t.commit(&mut store, d).unwrap();
    let bytes = assemble_autosave(&store, "u").unwrap();
    let restored = Sim::load::<G>(&bytes).unwrap();
    assert_eq!(restored.hash(), sim.hash());
    assert_eq!(bytes, sim.save());
    println!(
        "unsorted {:?} {:?} {:?} {}",
        store.get("u-r-b").unwrap().unwrap(),
        store.get("u-d-0000000000000002").unwrap().unwrap(),
        bytes,
        restored.hash()
    );
}

fn root(columns: usize, spans: usize) -> Vec<u8> {
    let mut w = Writer::new();
    w.raw(b"E3RT");
    w.u32(1);
    w.u64(0);
    w.u64(1);
    w.u64(u64::MAX);
    w.u64(9);
    w.u64(7);
    w.u32(60);
    w.u64(CHANCE_ID);
    w.u8(0);
    w.u64(0);
    w.u64(2);
    w.u32(64);
    w.u32(0);
    w.u64(0);
    w.len(spans);
    for i in (1..=spans).rev() {
        w.u32(0);
        w.u32(64);
        w.u64(i as u64);
        w.u32(16);
        w.u32(i as u32);
        w.u64(0);
    }
    w.len(0);
    w.len(columns);
    for i in 1..=columns {
        w.u64(i as u64);
        w.u8(0);
        w.len(0);
    }
    w.len(0);
    w.bytes(&[0; 24]);
    w.u8(0);
    for _ in 0..3 {
        w.bytes(b"");
    }
    w.u64(0);
    w.len(0);
    let mut b = w.into_bytes();
    seal(&mut b);
    b
}
fn saturated() {
    let mut store = FaultStore::default();
    store.put("c-r-a", &root(67, 0)).unwrap();
    let bytes = assemble_autosave(&store, "c").unwrap();
    println!("columns {} {:?}", bytes.len(), bytes);
    let mut t = AutosaveTracker::open("c", &store).unwrap();
    let mut sim = Sim::new::<G>(
        1,
        2,
        Identity {
            logic: 9,
            content: 7,
        },
    )
    .unwrap();
    let s = t.commit(&mut store, t.capture_delta(&sim)).unwrap();
    assert_eq!(s.attempt, u64::MAX);
    sim.step(1);
    let a = t.capture_delta(&sim);
    let b = t.capture_delta(&sim);
    let s = t.commit(&mut store, a).unwrap();
    assert_eq!(s.attempt, u64::MAX);
    assert!(matches!(
        t.commit(&mut store, b),
        Err(AutosaveError::StaleHistory)
    ));
    println!("saturated {} {} StaleHistory", s.generation, s.attempt);
}
// The tally of distinct attempts must not grow quadratically: the best of
// five opens at 64000 attempts may take at most 400 times the best at 2000.
// Stock Rust gives about 32; the K-backed build gives 61 to 75 alone and
// 121 with three copies running beside it; the earlier quadratic tally
// would grow about 1000x (32 squared) over this range.
fn scaling() {
    let mut best = Vec::new();
    for n in [2000, 5000, 10000, 20000, 64000] {
        let mut store = FaultStore::default();
        store.put("q-r-a", &root(0, n)).unwrap();
        let mut fastest = std::time::Duration::MAX;
        for _ in 0..5 {
            let start = std::time::Instant::now();
            // Missing deltas force validation to stop at the first requested key.
            drop(AutosaveTracker::open("q", &store).unwrap());
            fastest = fastest.min(start.elapsed());
        }
        best.push(fastest);
        let mut t = AutosaveTracker::open("q", &store).unwrap();
        eprintln!("descending {n} {:?}", fastest);
        let sim = Sim::new::<G>(
            1,
            2,
            Identity {
                logic: 9,
                content: 7,
            },
        )
        .unwrap();
        let s = t.commit(&mut store, t.capture_delta(&sim)).unwrap();
        assert_eq!((s.generation, s.attempt), (1, u64::MAX));
        println!("descending {n} {} {}", s.generation, s.attempt);
    }
    let ratio = best[4].as_secs_f64() / best[0].as_secs_f64();
    eprintln!("descending ratio {ratio:.1}");
    assert!(ratio <= 400.0, "open grows superlinearly: {ratio:.1}");
}
// A store whose read of one key fails.
struct Refusing {
    inner: FaultStore,
    key: &'static str,
}
impl Store for Refusing {
    fn put(&mut self, k: &str, b: &[u8]) -> Result<(), Refusal> {
        self.inner.put(k, b)
    }
    fn get(&self, k: &str) -> Result<Option<Vec<u8>>, Refusal> {
        if k == self.key {
            return Err(Refusal::Fault);
        }
        self.inner.get(k)
    }
    fn drop(&mut self, k: &str) -> Result<(), Refusal> {
        self.inner.drop(k)
    }
    fn names(&self) -> Result<Vec<String>, Refusal> {
        self.inner.names()
    }
}
// The newest root references attempts 1 and 2. Attempt 1 is cut to its
// 16-byte header, which still names it, so its spans fail only later; the
// read of attempt 2 then fails, and that store error is the answer.
fn header_only() {
    let mut sim = Sim::new::<G>(
        1,
        2,
        Identity {
            logic: 9,
            content: 7,
        },
    )
    .unwrap();
    let mut store = FaultStore::default();
    let mut t = AutosaveTracker::new("h").unwrap();
    t.commit(&mut store, t.capture_delta(&sim)).unwrap();
    sim.step(1);
    t.commit(&mut store, t.capture_delta(&sim)).unwrap();
    let first = store.get("h-d-0000000000000001").unwrap().unwrap();
    store.put("h-d-0000000000000001", &first[..16]).unwrap();
    let store = Refusing {
        inner: store,
        key: "h-d-0000000000000002",
    };
    println!(
        "header_only {:?} {:?}",
        assemble_autosave(&store, "h").map(|b| b.len()),
        AutosaveTracker::open("h", &store).map(|t| (t.is_uncertain(), t.reclaim_owed()))
    );
}
// A root with one resource entry of storage tag `tag` (1 is Absent), no
// columns and no spans. Rust refuses tags past 2 when it opens the root.
fn tagged(tag: u8) -> Vec<u8> {
    let mut w = Writer::new();
    w.raw(b"E3RT");
    w.u32(1);
    w.u64(0);
    w.u64(6);
    w.u64(3);
    w.u64(9);
    w.u64(7);
    w.u32(60);
    w.u64(CHANCE_ID);
    w.u8(0);
    w.u64(0);
    w.u64(2);
    w.u32(64);
    w.u32(0);
    w.u64(0);
    w.len(0);
    w.len(0);
    w.len(0);
    w.len(1);
    w.u64(5);
    w.u8(tag);
    w.u8(0);
    w.bytes(&[0; 24]);
    w.u8(0);
    for _ in 0..3 {
        w.bytes(b"");
    }
    w.u64(0);
    w.len(0);
    let mut b = w.into_bytes();
    seal(&mut b);
    b
}
// Open over each tagged root, then commit: a root Rust refuses leaves a full
// first commit; one it accepts continues its generation and attempt.
fn resource_tags() {
    for tag in [0u8, 1, 2, 3, 255] {
        let mut store = FaultStore::default();
        store.put("g-r-a", &tagged(tag)).unwrap();
        let sim = Sim::new::<G>(
            1,
            2,
            Identity {
                logic: 9,
                content: 7,
            },
        )
        .unwrap();
        let line = match AutosaveTracker::open("g", &store) {
            Ok(mut t) => format!(
                "{:?}",
                t.commit(&mut store, t.capture_delta(&sim))
                    .map(|s| (s.generation, s.attempt, s.puts))
            ),
            Err(e) => format!("{e:?}"),
        };
        println!("tag {tag} {line} {:?}", assemble_autosave(&store, "g").map(|b| b.len()));
    }
}
fn main() {
    resource_tags();
    header_only();
    scaling();
    saturated();
    unsorted();
}
