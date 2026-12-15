// One thread. Both binaries include the same allocator accounting.
use exact_game_core::*;
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

static COUNT: AtomicU64 = AtomicU64::new(0);
static BYTES: AtomicU64 = AtomicU64::new(0);
struct Counted;
#[global_allocator]
static ALLOC: Counted = Counted;

// Forward the original pointer and layout unchanged to the system allocator.
unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        COUNT.fetch_add(1, Relaxed);
        BYTES.fetch_add(layout.size() as u64, Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        COUNT.fetch_add(1, Relaxed);
        BYTES.fetch_add(layout.size() as u64, Relaxed);
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        COUNT.fetch_add(1, Relaxed);
        BYTES.fetch_add(size as u64, Relaxed);
        unsafe { System.realloc(ptr, layout, size) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

struct Read;
impl Game for Read {
    type Args = ();
    fn registration() -> Registration {
        Registration::new()
    }
    fn setup(_: &mut World, _: &()) {}
    fn tick(w: &mut World, input: &Input, _: &()) {
        let player = input.player(Player(0));
        let down = w.tick().0 % 2 == 0;
        assert_eq!(player.held("jump"), down);
        if down {
            assert!(player.pressed("jump"));
            player.consume("jump");
        } else {
            assert!(player.released("jump"));
        }
    }
}
fn main() {
    let mut sim = Sim::new::<Read>((), 7, Identity::default()).unwrap();
    let allocations = COUNT.load(Relaxed);
    let bytes = BYTES.load(Relaxed);
    let start = std::time::Instant::now();
    for t in 0..4096 {
        let kind = if t % 2 == 0 {
            InputKind::Pressed("jump".into())
        } else {
            InputKind::Released("jump".into())
        };
        sim.input(InputEvent {
            at: Tick(t),
            player: Player(0),
            kind,
        })
        .unwrap();
        sim.step(1);
    }
    let elapsed = start.elapsed().as_nanos();
    let allocations = COUNT.load(Relaxed) - allocations;
    let bytes = BYTES.load(Relaxed) - bytes;
    assert_eq!(sim.tick(), Tick(4096));
    println!("{elapsed},{allocations},{bytes},{}", sim.hash());
}
