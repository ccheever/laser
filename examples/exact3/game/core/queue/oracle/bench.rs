use exact_game_core::*;
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

struct Count;
static CALLS: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);
#[global_allocator]
static COUNTER: Count = Count;
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        CALLS.fetch_add(1, Relaxed);
        BYTES.fetch_add(layout.size(), Relaxed);
        // The layout is forwarded to the system allocator unchanged.
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        // Allocation and release use the same allocator and layout.
        unsafe { System.dealloc(p, layout) }
    }
}
struct Empty;
impl Game for Empty {
    type Args = ();
    fn registration() -> Registration {
        Registration::new()
    }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}

fn messages(count: usize) {
    let mut sim = Sim::new::<Empty>((), 0, Identity::default()).unwrap();
    let _guard = sim.record_inputs();
    let start = Instant::now();
    CALLS.store(0, Relaxed);
    BYTES.store(0, Relaxed);
    for i in 0..count {
        sim.send("ordinary", u64::try_from(i).unwrap()).unwrap();
    }
    let rows = sim.inputs_queued(0).unwrap();
    let ns = start.elapsed().as_nanos();
    let calls = CALLS.load(Relaxed);
    let bytes = BYTES.load(Relaxed);
    assert_eq!(rows.len(), count);
    assert_eq!(sim.input_cursor(), count);
    let mut checksum = 0u64;
    for (i, (when, event)) in rows.iter().enumerate() {
        let InputKind::Message(m) = &event.kind else {
            panic!("expected message")
        };
        assert_eq!(
            (*when, event.at, event.player),
            (Tick(0), Tick(0), Player(0))
        );
        assert_eq!(m.topic, "ordinary");
        let value = data::decode::<u64>(&m.payload).unwrap();
        assert_eq!(value, u64::try_from(i).unwrap());
        checksum = checksum.rotate_left(5) ^ value;
    }
    println!("{ns} {calls} {bytes} {checksum}");
}

fn main() {
    if let Some(n) = std::env::args().nth(1) {
        return messages(n.parse().unwrap());
    }
    let events: Vec<InputEvent> = (0..32)
        .map(|i| InputEvent {
            at: Tick(0),
            player: Player(i % 4),
            kind: InputKind::Pressed(format!("jump{}", i % 8)),
        })
        .collect();
    let mut checksum = 0u64;
    let mut ns = 0;
    let mut calls = 0;
    let mut bytes = 0;
    for _ in 0..256 {
        let mut sim = Sim::new::<Empty>((), 0, Identity::default()).unwrap();
        let start = Instant::now();
        CALLS.store(0, Relaxed);
        BYTES.store(0, Relaxed);
        let recording = sim.record_inputs();
        for e in &events {
            sim.input(e.clone()).unwrap()
        }
        let cursor = sim.input_cursor();
        let rows = sim.inputs_queued(0).unwrap();
        for ((at, e), expected) in rows.iter().zip(&events) {
            assert_eq!(at.0, 0);
            assert_eq!(e, expected);
            checksum = checksum.rotate_left(5) ^ e.player.0 as u64;
        }
        assert_eq!((cursor, rows.len()), (32, 32));
        drop(rows);
        drop(recording);
        assert!(sim.inputs_queued(0).unwrap().is_empty());
        calls += CALLS.load(Relaxed);
        bytes += BYTES.load(Relaxed);
        ns += start.elapsed().as_nanos();
        checksum = checksum.wrapping_add(cursor as u64);
    }
    println!("{ns} {calls} {bytes} {checksum}");
}
