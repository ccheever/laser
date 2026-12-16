include!("adapter.rs");
use contract::gallery::cells as reference;
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize,Ordering::Relaxed};

struct Meter;
static BYTES: AtomicUsize = AtomicUsize::new(0);
static CALLS: AtomicUsize = AtomicUsize::new(0);
#[global_allocator]
static ALLOC: Meter = Meter;
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        BYTES.fetch_add(l.size(), Relaxed);
        CALLS.fetch_add(1, Relaxed);
        unsafe {System.alloc(l)}
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {unsafe {System.dealloc(p,l)}}
}

fn v(p: &str, o: &[&str]) -> (String, Vec<String>) {
    (p.into(), o.iter().map(|s| s.to_string()).collect())
}

fn bench(input: &Variants) {
    use std::hint::black_box;
    let sample = |f: fn(&Variants)->Rows| {
        let start = std::time::Instant::now();
        for _ in 0..2000 {black_box(f(black_box(input)));}
        start.elapsed().as_nanos()
    };
    for (name, f) in [("rust",reference as fn(&Variants)->Rows), ("k",cells)] {
        BYTES.store(0, Relaxed);
        CALLS.store(0, Relaxed);
        black_box(f(input));
        let costs = (BYTES.load(Relaxed), CALLS.load(Relaxed));
        println!("{name} bytes {} allocs {}", costs.0, costs.1);
    }
    println!("pair,rust_ns,k_ns,rust_repeat_ns");
    for i in 0..11 {
        let (r,k) = if i%2==0 {(sample(reference),sample(cells))}
                    else {let k=sample(cells);(sample(reference),k)};
        println!("{i},{r},{k},{}",sample(reference));
    }
}

fn main() {
    let example = include!("unit.in");
    let workload = vec![v("tone",&["quiet","loud",""]),v("compact",&["false","true"]),
                        v("unused",&[]),v("tone",&["first","last"])];
    if std::env::args().nth(1).as_deref()==Some("bench") {
        assert_eq!(cells(&workload),reference(&workload));
        return bench(&workload);
    }
    let mut inputs = vec![example, vec![], workload, vec![v("x",&[])],
                          vec![v("名前",&["","é","é"])],vec![v("",&["a"]),v("b",&[]) ]];
    let mut seed=917u32;
    let mut draw=|| {seed=seed.wrapping_mul(1664525).wrapping_add(1013904223); seed>>16};
    for _ in 0..24 {
        inputs.push((0..draw()%5).map(|_| ((draw()%3).to_string(),
            (0..draw()%4).map(|_|(draw()%7).to_string()).collect())).collect());
    }
    for variants in inputs {
        let want=reference(&variants);
        assert_eq!(cells(&variants),want);
        let mut dict=Text::default();
        let data=dict.pack(&variants);
        let mut codes=vec![want[0].len() as u32];
        for (key,val) in want.iter().flatten() {
            codes.extend([dict.id(key),dict.id(val)]);
        }
        println!("{data:?}\t{codes:?}");
    }
}
