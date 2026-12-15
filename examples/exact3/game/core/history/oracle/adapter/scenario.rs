
// Included in the same private fixture module for both builds.
pub fn adapter_scenario() {
    let (mut sim, _) = started(2);
    let initial = sim.lifetime().clone();
    let _recording = sim.record_inputs();
    sim.input(InputEvent { at: Tick(2), player: Player(0), kind: InputKind::Pressed("jump".into()) }).unwrap();
    let mut cp = sim.checkpoint();
    let mut frames = vec![];
    sim.advance_with(3, &Settings::default(), &mut |s| frames.push(s.tick().0));
    sim.edit(|_| ());
    sim.restore(&cp).unwrap();
    let held = sim.inputs_queued(0).unwrap().len();
    cp.release_inputs(Tick(2));
    sim.restore(&cp).unwrap();
    let released = sim.inputs_queued(0).unwrap().len();
    let same = &initial == sim.lifetime();
    let open = cp.open().lifetime() == &initial;
    let mut delivery = Delivery::new(sim.lifetime());
    let refused = sim.fork(ForkBudget { ticks: 1, bytes: 7 }).err().unwrap().to_string();
    let mut child = sim.fork(ForkBudget { ticks: 1, bytes: 8 }).unwrap();
    child.step(1);
    let foreign = child.deliver(&mut delivery, Policy::Live).unwrap_err().to_string();
    sim.confirm(Tick(1)).unwrap();
    let confirmed = sim.confirmed_through().unwrap().0;
    println!("{frames:?} {held} {released} {same} {open} {confirmed} {} {} {refused} {foreign}",
             sim.tick().0, child.tick().0);
}
