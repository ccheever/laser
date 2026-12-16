// Caught refusals must not keep memory. A counting allocator measures the
// live heap around 10,000 caught refusals of each kind after one warm-up.
use exact_game_camera::*;
use exact_game_core::math::Vec3;
use std::alloc::{GlobalAlloc, Layout, System};
use std::panic::catch_unwind;
use std::sync::atomic::{AtomicIsize, Ordering};

struct Counting;
static LIVE: AtomicIsize = AtomicIsize::new(0);
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        LIVE.fetch_add(l.size() as isize, Ordering::Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        LIVE.fetch_sub(l.size() as isize, Ordering::Relaxed);
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    // A template without arguments, one with a subject, one with a value.
    let cases: [fn(); 3] = [
        || {
            let _ = look_rotation(Vec3::ZERO, Vec3::Y);
        },
        || {
            let _ = look_rotation(Vec3::new(f32::NAN, 0., 0.), Vec3::Y);
        },
        || {
            let _ = safe_rect(
                exact_game_core::Size { width: -1., height: 1. },
                exact_game_core::Insets::default(),
            );
        },
    ];
    for case in cases {
        assert!(catch_unwind(case).is_err());
        let before = LIVE.load(Ordering::Relaxed);
        for _ in 0..10_000 {
            assert!(catch_unwind(case).is_err());
        }
        println!("{}", LIVE.load(Ordering::Relaxed) - before);
    }
}
