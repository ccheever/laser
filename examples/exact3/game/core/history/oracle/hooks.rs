pub fn record_hook(n: u64) {
    let mut sim = hooked();
    sim.hold_confirmation();
    sim.step(n);
    let mut load = Sim::load::<Hooked>(&sim.save()).unwrap();
    load.rebuild_derived();
    let on_load = seen(&mut load);
    let checkpoint = sim.checkpoint();
    sim.edit(|_| ());
    sim.step(1);
    sim.restore(&checkpoint).unwrap();
    let ticks = seen(&mut sim);
    fn values(seq: &[u64]) -> String {
        seq[..seq.len()-1].iter().map(|n| n.to_string()).collect::<Vec<_>>().join(" ")
    }
    println!("hooks {n} {} {}", values(&on_load), values(&ticks));
}
