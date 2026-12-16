#![allow(dead_code, unused_imports, unused_macros)]
include!(env!("STORE_TOOLS"));

fn main() {
    let mut s = store(512, 1024);
    let es: Vec<_> = (0..1024).map(|i| s.at(i).unwrap()).collect();
    let snapshot = s.capture();
    let mut sum = 0u64;
    let start = std::time::Instant::now();
    for i in 0..65536u32 {
        let e = es[(i as usize * 73) % es.len()];
        let mut g = s.require_mut::<Place>(e);
        let old = std::hint::black_box(g.0);
        let next = old + (i & 1);
        assert_eq!(g.set_if_neq(Place(next)), old != next);
        assert_eq!(g.0, next);
        drop(g);
        sum += s.require::<Place>(e).0 as u64;
    }
    let elapsed = start.elapsed().as_nanos();
    drop(snapshot);
    println!("{elapsed},{sum}");
}
