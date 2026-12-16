//! Paired times with both implementations in one executable. Memory counters
//! are built into a second executable, never the timer.
#[cfg(not(feature = "placement"))]
use super::*;
#[cfg(not(feature = "placement"))]
use std::hint::black_box;

#[cfg(feature = "memory")]
mod memory {
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

    struct Count;
    #[global_allocator]
    static ALLOC: Count = Count;
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    static LIVE: AtomicUsize = AtomicUsize::new(0);
    static PEAK: AtomicUsize = AtomicUsize::new(0);

    // Forward each request unchanged. Default realloc uses alloc, copy, free
    // so both live buffers contribute to this conservative peak.
    unsafe impl GlobalAlloc for Count {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            let p = unsafe { System.alloc(layout) };
            if !p.is_null() {
                CALLS.fetch_add(1, Relaxed);
                let n = LIVE.fetch_add(layout.size(), Relaxed) + layout.size();
                PEAK.fetch_max(n, Relaxed);
            }
            p
        }
        unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
            LIVE.fetch_sub(layout.size(), Relaxed);
            unsafe { System.dealloc(ptr, layout) };
        }
    }

    pub fn record(name: &str, case: &str, side: &str, run: &mut dyn FnMut()) {
        let base = LIVE.load(Relaxed);
        PEAK.store(base, Relaxed);
        CALLS.store(0, Relaxed);
        run();
        let peak = PEAK.load(Relaxed) - base;
        let count = CALLS.load(Relaxed);
        assert_eq!(LIVE.load(Relaxed), base);
        println!("memory {name} {case} {side} {count} {peak}");
    }
}

pub(super) fn pair(
    action: &str,
    name: &str,
    case: &str,
    mut rust: impl FnMut(),
    mut laser: impl FnMut(),
) {
    rust();
    laser();
    #[cfg(feature = "memory")]
    {
        assert_eq!(action, "memory");
        memory::record(name, case, "Rust", &mut rust);
        memory::record(name, case, "K", &mut laser);
    }
    #[cfg(not(feature = "memory"))]
    {
        let process = action.parse::<u32>().unwrap();
        let rounds = if case == "disasm" { 12 } else { 120 };
        let time = |job: &mut dyn FnMut()| {
            let start = std::time::Instant::now();
            for _ in 0..rounds {
                job();
            }
            start.elapsed().as_nanos() / rounds
        };
        let mut order = [true, false].repeat(6);
        let mut seed = process + 37;
        for i in (1..order.len()).rev() {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            order.swap(i, seed as usize % (i + 1));
        }
        for (i, first) in order.into_iter().enumerate() {
            let (r, k) = if first {
                (time(&mut rust), time(&mut laser))
            } else {
                let k = time(&mut laser);
                (time(&mut rust), k)
            };
            println!("ns {name} {case} {process} {i} {r} {k}");
        }
    }
}

#[cfg(not(feature = "placement"))]
fn walk(code: &[u8], decode: impl Fn(&[u8], usize) -> Result<DecodedInst, DecodeError>) {
    let mut pc = 0;
    while pc < code.len() {
        let inst = decode(code, pc).unwrap();
        pc += inst.len;
        black_box(inst);
    }
}

#[cfg(not(feature = "placement"))]
pub fn run(action: &str, name: &str, m: &ModuleView<'_>) {
    let parts = functions(m);
    let codes = parts.as_slice();
    pair(
        action,
        name,
        "walk",
        || {
            for &code in black_box(codes) {
                walk(code, ibex_bc::decode_inst);
            }
        },
        || {
            for &code in black_box(codes) {
                walk(code, decode::decode_inst);
            }
        },
    );
    pair(
        action,
        name,
        "collect",
        || {
            for &code in black_box(codes) {
                black_box(ibex_bc::decode_all(code).unwrap());
            }
        },
        || {
            for &code in black_box(codes) {
                black_box(collect_k(code).unwrap());
            }
        },
    );
    pair(
        action,
        name,
        "disasm",
        || {
            black_box(ibex_bc::disassemble_module(black_box(m)));
        },
        || {
            black_box(disasm::disassemble_module(black_box(m)));
        },
    );
    let capacity = parts.iter().map(|c| c.len()).max().unwrap();
    if action == "memory" {
        println!(
            "scratch {name} {} bytes per reusable buffer",
            capacity * size_of::<k::Instruction>()
        );
    }
    let mut left = vec![k::Instruction::default(); capacity];
    let mut right = left.clone();
    pair(
        action,
        name,
        "reuse",
        || {
            for &code in black_box(codes) {
                let mut pc = 0;
                let mut n = 0;
                while pc < code.len() {
                    let inst = ibex_bc::decode_inst(code, pc).unwrap();
                    left[n] = flatten(inst);
                    n += 1;
                    pc += inst.len;
                }
                black_box(&left[..n]);
            }
        },
        || {
            for &code in black_box(codes) {
                let b = k::decode_all(code, &mut right).unwrap();
                assert_eq!(b.status, 0);
                black_box(&right[..b.count as usize]);
            }
        },
    );
    for (case, inline) in [("table", true), ("separate", false)] {
        pair(
            action,
            name,
            case,
            || {
                for &code in black_box(codes) {
                    let b = if inline {
                        flat::all(code, &mut left)
                    } else {
                        flat::run::<false>(code, &mut left)
                    };
                    assert_eq!(b.status, 0);
                    black_box(&left[..b.count as usize]);
                }
            },
            || {
                for &code in black_box(codes) {
                    let b = k::decode_all(code, &mut right).unwrap();
                    assert_eq!(b.status, 0);
                    black_box(&right[..b.count as usize]);
                }
            },
        );
    }
    let exact = codes
        .iter()
        .map(|code| ibex_bc::decode_all(code).unwrap().len())
        .max()
        .unwrap();
    let mut l = vec![0u32; exact];
    let mut r = l.clone();
    if action == "memory" {
        println!(
            "index {name} max_bytes={capacity} max_rows={exact} exact_retained={} reserved_retained={} row_retained={}",
            r.capacity() * 4,
            capacity * 4,
            right.capacity() * size_of::<k::Instruction>()
        );
    }
    pair(
        action,
        name,
        "count",
        || {
            for &code in black_box(codes) {
                black_box(flat::boundaries::<false>(code, &mut []));
            }
        },
        || {
            for &code in black_box(codes) {
                black_box(k::count_insts(code).unwrap());
            }
        },
    );
    for (case, size) in [("pcs", false), ("sized", true)] {
        pair(
            action,
            name,
            case,
            || {
                for &code in black_box(codes) {
                    let cap = if size {
                        flat::boundaries::<false>(code, &mut []).count as usize
                    } else {
                        exact
                    };
                    let b = flat::boundaries::<true>(code, &mut l[..cap]);
                    assert_eq!(b.status, 0);
                    black_box(&l[..b.count as usize]);
                }
            },
            || {
                for &code in black_box(codes) {
                    let cap = if size {
                        k::count_insts(code).unwrap().count as usize
                    } else {
                        exact
                    };
                    let b = k::decode_pcs(code, &mut r[..cap]).unwrap();
                    assert_eq!(b.status, 0);
                    black_box(&r[..b.count as usize]);
                }
            },
        );
    }
    // Repeat the same typed Rust walker on both sides for timing noise.
    let control = || {
        for &code in black_box(codes) {
            walk(code, ibex_bc::decode_inst);
        }
    };
    pair(action, name, "control", control, control);
}
