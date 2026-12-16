// Shadow only the clock and the process records in this deterministic
// instantiation of counter.rs. The normal Cargo run uses real host calls.
mod counter {
    mod std {
        pub use ::std::{mem, process};
        pub mod time {
            pub struct Instant;
            impl Instant {
                pub fn now() -> Self {
                    Self
                }
                pub fn elapsed(&self) -> ::std::time::Duration {
                    ::std::time::Duration::from_nanos(29)
                }
            }
        }
    }
    mod libc {
        use ::std::sync::atomic::{AtomicU32, Ordering};
        #[allow(non_camel_case_types)]
        pub struct rusage_info_v4 {
            pub ri_instructions: u64,
            pub ri_system_time: u64,
        }
        pub unsafe fn proc_pid_rusage(_: i32, version: i32, d: *mut rusage_info_v4) -> i32 {
            assert_eq!(version, 4);
            static INDEX: AtomicU32 = AtomicU32::new(0);
            let second = (INDEX.fetch_add(1, Ordering::SeqCst) % 2) as u64;
            d.write(rusage_info_v4 {
                ri_instructions: 100 + second * 123,
                ri_system_time: 42 + second * 10,
            });
            0
        }
    }
    include!("counter.inc");
}
mod pool {
    include!("resident.inc");
    pub fn boundaries() {
        // Provide an aligned slab. Normalize real addresses to the same
        // 32 KiB aligned base as the replay, independent of ASLR.
        let mut resident = Resident::new();
        let layout = Layout::from_size_align(SLAB, 32768).unwrap();
        unsafe {
            let slab = System.alloc(layout);
            assert!(!slab.is_null());
            let base = slab as usize;
            resident.pools.get_mut().next = base;
            resident.pools.get_mut().end = base + SLAB;
            for (size, align) in [(1, 1), (16385, 4096), (16384, 16384), (32768, 1)] {
                let block = resident.alloc(Layout::from_size_align(size, align).unwrap());
                let address = block as usize - base + 0x750000;
                let next = resident.pools.get_mut().next - base + 0x750000;
                println!(r#"["address",[{size},{align}],[{address},{next}]]"#);
            }
            System.dealloc(slab, layout);
        }
        for size in [1usize << 46, (1 << 46) + 1, 1 << 47] {
            println!(r#"["waiting",[{size}],{}]"#, waiting(size));
        }
    }
    pub fn observe(layouts: &[(usize, usize)]) {
        for &(size, align) in layouts {
            let mut r = Resident::new();
            let l = Layout::from_size_align(size, align).unwrap();
            let (index, block) = class(size, align);
            unsafe {
                let a = r.alloc(l);
                let asked = r.pools.get_mut().asked;
                r.dealloc(a, l);
                let reused = r.alloc(l) == a;
                let grown = r.realloc(a, l, block);
                let moved = r.realloc(grown, l, block * 2);
                println!(
                    "[\"pool\",[{size},{align}],[{index},{block},{asked},{reused},{},{}]]",
                    grown == a,
                    moved != a
                );
            }
        }
    }
}
fn main() {
    let (value, cost, system) = counter::marked(|| 17);
    assert_eq!(value, 17);
    println!(
        "[\"counter\",[100,42,29,223,52],[{},{},{}]]",
        cost.instructions, cost.ns, system
    );
    pool::observe(include!("layouts.inc"));
    pool::boundaries();
}
