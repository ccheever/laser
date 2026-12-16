mod applier_helpers;
#[path = "abi/forms.rs"]
mod k;
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;

struct Count;
static CALLS: AtomicU64 = AtomicU64::new(0);
static BYTES: AtomicU64 = AtomicU64::new(0);

unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        CALLS.fetch_add(1, Relaxed);
        BYTES.fetch_add(layout.size() as u64, Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}
#[global_allocator]
static HEAP: Count = Count;

fn extract(source: &str, mode: usize, capacity: usize, laser: bool) -> Vec<u8> {
    if laser {
        let mut bytes = vec![0; capacity];
        let n = k::at_navigation_extract(source.as_bytes(), mode as u32, &mut bytes).unwrap();
        assert_eq!(n as usize, capacity);
        assert_eq!(bytes.pop(), Some(0));
        bytes
    } else {
        use applier_helpers::*;
        [
            extract_applier_animation_helpers,
            extract_applier_departing_methods,
            extract_scene_content,
        ][mode](source)
        .into_bytes()
    }
}

fn main() {
    let applier = std::fs::read_to_string("Applier.swift").unwrap();
    let app = std::fs::read_to_string("App.swift").unwrap();
    let inputs = [&applier, &applier, &app];
    let mut sizes = [0; 3];
    for (i, input) in inputs.iter().enumerate() {
        let reference = extract(input, i, 0, false);
        sizes[i] = reference.len() + 1;
        assert_eq!(reference, extract(input, i, sizes[i], true));
    }
    let sample = |laser| {
        CALLS.store(0, Relaxed);
        BYTES.store(0, Relaxed);
        let start = Instant::now();
        for _ in 0..100 {
            for (i, source) in inputs.iter().enumerate() {
                black_box(extract(black_box(source), i, sizes[i], laser));
            }
        }
        (start.elapsed().as_nanos(), CALLS.load(Relaxed), BYTES.load(Relaxed))
    };
    println!("pair,rust_ns,k_ns,control_ns,rust_allocs,k_allocs,rust_bytes,k_bytes");
    for pair in 0..21 {
        let (r, k) = if pair % 2 == 0 {
            (sample(false), sample(true))
        } else {
            let k = sample(true);
            (sample(false), k)
        };
        let c = sample(false);
        println!("{pair},{},{},{},{},{},{},{}", r.0, k.0, c.0, r.1, k.1, r.2, k.2);
    }
}
