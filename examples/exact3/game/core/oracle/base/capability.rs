#![allow(dead_code, unused_imports)]
include!("tally.rs");
mod counters {
    include!("counter.rs");
    pub fn first<const REVERSE: bool>() -> u64 {
        let mut sim = Sim::new::<Build<REVERSE>>((), 0, Identity::default()).unwrap();
        sim.edit(|world| world.capability::<Counter>().1)
    }
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    for n in 0..15u64 {
        let mut sim = Sim::new::<Brittle>((), 1, Identity::default()).unwrap();
        sim.hold_confirmation();
        let initial = sim.edit(|w| w.capability::<brittle::Tally>().0);
        sim.step(n);
        let mut tally = sim.edit(|w| brittle::Tally(w.capability::<brittle::Tally>().0));
        let Cost::Bytes(cost) = tally.checkpoint_cost() else { panic!() };
        let saved = tally.checkpoint();
        tally.0 = u64::MAX - n;
        PANIC_IN.set("capability");
        let fault = catch_unwind(AssertUnwindSafe(|| tally.restore(&*saved)));
        PANIC_IN.set("");
        let interrupted = tally.0;
        tally.restore(&*saved);
        for word in [initial, cost, *saved.downcast_ref::<u64>().unwrap(), u64::from(fault.is_err()),
                     interrupted, tally.0, counters::first::<false>(), counters::first::<true>()] {
            println!("{word}");
        }
    }
}
