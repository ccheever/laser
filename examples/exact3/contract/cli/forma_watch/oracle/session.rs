// Compare the two private Checkers through identical channels. No thread
// is started by this fixture. The actual worker is exercised by Cargo.
mod fw { include!("abi/watch.rs"); include!("pool.rs"); }
mod reference {
    include!("checker_body.rs");
    fn work(_:Receiver<Job>, _:Sender<(Job, Outcome)>) { unreachable!() }
    include!("events.rs");
}
mod port {
    include!("port_checker.rs");
    fn work(_:Receiver<Job>, _:Sender<(Job, Outcome)>) { unreachable!() }
    include!("port_events.rs");
}
fn main() {
    let count:usize=std::env::args().nth(1).unwrap().parse().unwrap();
    let mut a=reference::observer();
    let mut b=port::observer();
    let mut seed=0x79c57ee2u32;
    for i in 0..count {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let left=a(seed);
        let right=b(seed);
        assert_eq!(left,right,"event {i}: {seed}");
    }
    eprintln!("compared {count} session events");
}
