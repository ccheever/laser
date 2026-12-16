use contract::snapshot::{admits, admits_prop};
use exact_kernel_style::{StyleId, PropId};
use std::{alloc::{GlobalAlloc, Layout, System}, hint::black_box, sync::atomic::{AtomicUsize, Ordering::Relaxed}, time::Instant};
mod k { include!("abi/admission.rs"); }

struct Meter;
static ALLOCATED: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATED.fetch_add(layout.size(), Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) { unsafe { System.dealloc(p,layout) } }
}
#[global_allocator]
static METER: Meter = Meter;

fn round(use_k: bool) -> usize {
    let mut count = 0;
    for &id in black_box(&StyleId::ALL) {
        count += if use_k { k::cli_snapshot_admits(id as u32).unwrap() } else { admits(id) } as usize;
    }
    for &id in black_box(&PropId::ALL) {
        count += if use_k { k::cli_snapshot_admits_prop(id as u32).unwrap() } else { admits_prop(id) } as usize;
    }
    count
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("bench") {
        let expected = round(false);
        assert_eq!(round(true),expected);
        println!("pair\tengine\trounds\tadmitted\tns\tallocated_bytes");
        for pair in 0..9 {
            for use_k in [pair%2==0, pair%2!=0] {
                let start = Instant::now();
                let heap = ALLOCATED.load(Relaxed);
                let total: usize = (0..2000).map(|_|black_box(round(use_k))).sum();
                let ns = start.elapsed().as_nanos();
                let bytes = ALLOCATED.load(Relaxed)-heap;
                assert_eq!(total,2000*expected);
                println!("{pair}\t{}\t2000\t{total}\t{ns}\t{bytes}", if use_k {"K"} else {"Rust"});
            }
        }
        return
    }
    for id in StyleId::ALL {
        println!("style\t{}\t{}\t{}",id as u32,id.name(),admits(id) as u8);
    }
    for id in PropId::ALL {
        println!("prop\t{}\t{}\t{}",id as u32,id.name(),admits_prop(id) as u8);
    }
}
