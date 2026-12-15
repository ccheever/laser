// Compile unchanged against each library. Compare both published blobs,
// assembled bytes and reloaded state after updating a disordered root.
use exact_game_core::{
    assemble_autosave, components,
    data::{Hasher, Reader, Shape, Writer},
    AutosaveError, AutosaveTracker, Data, Game, Identity, Input, Registration, Sim, World,
    CHANCE_ID,
};
use exact_game_durable::{FaultStore, Store};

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
fn scaling() {
    for n in [2000, 5000, 10000, 20000] {
        let mut store = FaultStore::default();
        store.put("q-r-a", &root(0, n)).unwrap();
        let start = std::time::Instant::now();
        // Missing deltas force validation to stop at the first requested key.
        let mut t = AutosaveTracker::open("q", &store).unwrap();
        eprintln!("descending {n} {:?}", start.elapsed());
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
}
fn main() {
    scaling();
    saturated();
    unsorted();
}
