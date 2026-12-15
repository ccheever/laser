use exact_layout::*;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::hint::black_box;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;

mod k {
    include!(env!("LA_BINDING"));
}
use k::LaSample;

struct Count;
static BYTES: AtomicU64 = AtomicU64::new(0);
#[global_allocator]
static ALLOC: Count = Count;
// Test instrumentation only. Forward the same layout and pointer to System.
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        BYTES.fetch_add(layout.size() as u64, Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

struct Source(Cell<u64>, LeafMetrics);
impl MeasureLeaf for Source {
    fn measure(&self, _: [Option<LayoutUnit>; 2]) -> Result<LeafMetrics, LeafFailure> {
        self.0.set(self.0.get() + 1);
        Ok(self.1)
    }
}

#[inline(never)]
fn stock(rows: &[LaSample]) -> u64 {
    let axes = [HostAxis::Definite, HostAxis::Maximum, HostAxis::Fit];
    let u = LayoutUnit::from_raw;
    let mut checksum = 0u64;
    for r in rows {
        let source = Source(Cell::new(0), LeafMetrics::fixed([u(r.w), u(r.h)]));
        let Ok(b) = HostBlock::measure(&source, [axes[r.ax as usize], axes[r.ay as usize]]) else {
            return 0;
        };
        if source.0.get() != 1 {
            return 0;
        }
        let rect = LayoutRect {
            x: u(r.x),
            y: u(r.y),
            width: u(r.width),
            height: u(r.height),
        };
        let [x, y] = b.used(rect, [u(r.right), u(r.bottom)]);
        checksum = checksum.wrapping_add((x.raw() as u32 as u64) | ((y.raw() as u32 as u64) << 32));
    }
    checksum
}

fn laser(rows: &[LaSample]) -> u64 {
    k::la_measure_batch(rows).unwrap()
}

fn sample(rows: &[LaSample], f: fn(&[LaSample]) -> u64, expected: u64) -> (u128, u64) {
    let before = BYTES.load(Relaxed);
    let mut checksum = 0u64;
    let start = Instant::now();
    for _ in 0..1024 {
        checksum = checksum.wrapping_add(black_box(f(black_box(rows))));
    }
    let elapsed = start.elapsed().as_nanos();
    let bytes = BYTES.load(Relaxed) - before;
    assert_eq!(checksum, expected.wrapping_mul(1024));
    (elapsed, bytes)
}

fn main() {
    let mut state = 0x5eed1186u32;
    let mut next = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        state
    };
    let rows: [LaSample; 1024] = std::array::from_fn(|_| LaSample {
        ax: next() % 3,
        ay: next() % 3,
        w: (next() >> 1) as i32,
        h: (next() >> 1) as i32,
        x: next() as i32,
        y: next() as i32,
        width: (next() >> 1) as i32,
        height: (next() >> 1) as i32,
        right: next() as i32,
        bottom: next() as i32,
    });
    let expected = stock(&rows);
    assert_ne!(expected, 0);
    for row in &rows {
        let one = std::slice::from_ref(row);
        assert_eq!(stock(one), laser(one));
    }
    let arms: [fn(&[LaSample]) -> u64; 3] = [stock, laser, stock];
    for f in arms {
        sample(&rows, f, expected);
    }
    println!(
        "round,first,rust_ns,k_ns,control_ns,rust_heap_bytes,k_host_heap_bytes,control_heap_bytes,input_bytes,checksum"
    );
    for i in 0..15 {
        let mut results = [(0, 0); 3];
        for j in 0..3 {
            let slot = (i + j) % 3;
            results[slot] = sample(&rows, arms[slot], expected);
        }
        let [(a, d), (b, e), (c, f)] = results;
        println!(
            "{i},{},{a},{b},{c},{d},{e},{f},{},{expected}",
            i % 3,
            std::mem::size_of_val(&rows)
        );
    }
    // Export the exact rows and unmodified Rust answers outside the timed interval.
    use std::io::Write;
    let mut file = std::io::BufWriter::new(
        std::fs::File::create(std::env::args_os().nth(1).unwrap()).unwrap(),
    );
    for r in &rows {
        for word in [
            r.ax as i32, r.ay as i32, r.w, r.h, r.x, r.y, r.width, r.height, r.right, r.bottom,
        ] {
            file.write_all(&word.to_le_bytes()).unwrap();
        }
    }
    for r in &rows {
        file.write_all(&stock(std::slice::from_ref(r)).to_le_bytes()).unwrap();
    }
    file.write_all(&expected.to_le_bytes()).unwrap();
    file.flush().unwrap();
}
