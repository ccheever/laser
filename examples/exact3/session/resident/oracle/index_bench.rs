use std::collections::BTreeSet;
use std::time::Instant;
mod k { include!("tickets.rs"); }

fn main() {
    for n in [20_000u64, 80_000] {
        let mut k = k::host::Session::new(1).unwrap();
        k.create(0).unwrap();
        let start = Instant::now();
        for t in (0..n).rev() { assert_eq!(k.put(0,t).unwrap(), (1<<32) + (n-t)); }
        for t in 0..n/2 { assert_eq!(u64::from(k.erase(0,t).unwrap()), n-t); }
        let k_ns = start.elapsed().as_nanos();
        let mut reference = BTreeSet::new();
        let start = Instant::now();
        for t in (0..n).rev() { assert!(reference.insert(t)); }
        for t in 0..n/2 { assert!(reference.remove(&t)); }
        let rust_ns = start.elapsed().as_nanos();
        let mut keys = vec![0; k.size(0).unwrap() as usize];
        assert!(k.keys(0,&mut keys).unwrap());
        assert!(keys.into_iter().eq(reference.iter().copied()));
        println!("{{\"tickets\":{n},\"remaining\":{},\"k_ns\":{k_ns},\"rust_ns\":{rust_ns}}}",reference.len());
    }
}
