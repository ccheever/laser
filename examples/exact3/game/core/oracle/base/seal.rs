#![allow(dead_code, unused_imports)]
include!("supplied.rs");

fn sample(sim: &Sim, a: *const u8, b: *const u8) {
    let saved = Sim::inspect(&sim.save()).unwrap();
    let [(id, digest)] = saved.content.as_slice() else { panic!() };
    let bytes = sim.world().resource::<Blob>();
    let ptr = bytes.0.as_ptr();
    for word in [*id, *digest, bytes.0.len() as u64, u64::from(bytes.0[0]),
                 u64::from(*bytes.0.last().unwrap()), u64::from(ptr == a), u64::from(ptr == b)] {
        println!("{word}");
    }
}
fn run(n: usize) {
    let (source, a, b) = source(n);
    let mut sim = start::<0>(&source, a);
    sim.hold_confirmation();
    let before = sim.checkpoint();
    let first = sim.world().resource::<Blob>().0.as_ptr();
    sample(&sim, first, std::ptr::null());
    edit(&mut sim, Blob::ID, b, 0).unwrap();
    let pending = sim.checkpoint();
    let mut sibling = pending.open();
    sample(&sibling, first, std::ptr::null());
    sim.step(1);
    let second = sim.world().resource::<Blob>().0.as_ptr();
    sample(&sim, first, second);
    sibling.step(1);
    sample(&sibling, first, second);
    sim.restore(&before).unwrap();
    sample(&sim, first, second);
    sim.restore(&pending).unwrap();
    sample(&sim, first, second);
    sim.step(1);
    sample(&sim, first, second);
    let mut fork = pending.open();
    fork.step(1);
    sample(&fork, first, second);
    sample(&before.open(), first, second);
    for seed in [17, 29] {
        let wire = encode(&Blob(vec![seed; n]));
        assert_eq!(wire.len(), n+4);
        eprintln!("{}",wire.len());
        for byte in wire { eprintln!("{byte}"); }
    }
}
fn main() {
    eprintln!("{}", Blob::ID);
    for n in [1, 16, 129, 1024] { run(n); }
}
