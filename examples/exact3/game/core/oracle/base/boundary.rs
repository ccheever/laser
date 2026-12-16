include!("hooked.rs");

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    for n in 0..8 {
        {
            let mut sim = hooked();
            sim.hold_confirmation();
            sim.step(n);
            let observed = seen(&mut sim);
            println!("{}", observed.len());
            println!("{}", observed[observed.len() - 2]);
            let mut loaded = Sim::load::<Hooked>(&sim.save()).unwrap();
            let first = seen(&mut loaded);
            println!("{}", first.len());
            println!("{}", first[0]);
            loaded.rebuild_derived();
            let second = seen(&mut loaded);
            println!("{}", second.len());
            println!("{}", second[2]);
            let checkpoint = sim.checkpoint();
            sim.step(1);
            sim.restore(&checkpoint).unwrap();
            let resumed = seen(&mut sim);
            println!("{}", resumed.len());
            println!("{}", resumed[resumed.len() - 3]);
            println!("{}", resumed[resumed.len() - 2]);
        }
        let mut sim = hooked();
        DROPS.with(|d| d.set(0));
        let result = catch_unwind(AssertUnwindSafe(|| {
            sim.edit(|w| w.capability_mut::<Probe>().write = true)
        }));
        let error = result.unwrap_err();
        println!("{}", u64::from(error.downcast_ref::<String>().unwrap().contains("read-only")));
        println!("{}", DROPS.with(Cell::get));
        drop(sim);
        let mut sim = hooked();
        DROPS.with(|d| d.set(0));
        ARMED.with(|a| a.set(true));
        let result = catch_unwind(AssertUnwindSafe(|| {
            sim.edit(|w| w.capability_mut::<Probe>().panic = true)
        }));
        ARMED.with(|a| a.set(false));
        println!("{}", u64::from(result.is_err()));
        println!("{}", DROPS.with(Cell::get));
        drop(sim);
        println!("{}", DROPS.with(Cell::get));
    }
}
