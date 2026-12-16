
// Included in the same private fixture module for both builds.
pub fn adapter_scenario() {
    std::panic::set_hook(Box::new(|_| {}));
    let id = Identity { logic: 7, content: u64::MAX };
    let encoded = data::encode(&id);
    assert_eq!(data::decode::<Identity>(&encoded).unwrap(), id);
    let mut shape = data::Writer::new();
    Identity::shape().encode(&mut shape);
    println!("{:?}", shape.into_bytes());
    for n in [16383, 16384, 16385, 65536, 1048576] {
        let action = "x".repeat(n - 1) + "🚀";
        for code in ["E0494", "custom"] {
            let item = data::refusal::Fragment::new(action.clone(), code, vec![]);
            assert_eq!(Refused::Content(item).to_string(), action);
        }
        let result = Refused::PressLimit { player: Player(255), action: action.clone() }.to_string();
        assert!(result.contains(&action));
        println!("{} {:?} {:?}", result.len(), &result[..17], &result[result.len()-12..]);
    }
    assert!(matches!(Sim::new::<RejectedBake>((), 0, Identity::default()),
                     Err(SimError::InitialContent(_))));
    let mut scalar = Sim::new::<Scalar>(false, 0, Identity::default()).unwrap();
    scalar.set_args(true);
    let mut loaded = Sim::load::<Scalar>(&scalar.save()).unwrap();
    loaded.step(1);
    let mut switched = Sim::new::<SwitchGame>(Switch::default(), 0, Identity::default()).unwrap();
    switched.set_args(Switch { paused: true });
    assert!(switched.is_paused());
    switched.set_args(Switch { paused: false });
    switched.step(1);
    assert_eq!(switched.tick().0, 1);
    let mut cursor = Delivery::new(switched.lifetime());
    let sent = switched.deliver(&mut cursor, Policy::Live).unwrap();
    assert!(matches!(&sent[..], [Outbound::Message(m)] if m.topic == "switch"));
    assert!(switched.deliver(&mut cursor, Policy::Live).unwrap().is_empty());
    let (mut sim, _) = started(2);
    let initial = sim.lifetime().clone();
    let _recording = sim.record_inputs();
    sim.input(InputEvent { at: Tick(2), player: Player(0), kind: InputKind::Pressed("jump".into()) }).unwrap();
    let mut cp = sim.checkpoint();
    let mut frames = vec![];
    sim.advance_with(3, &Settings::default(), &mut |s| frames.push(s.tick().0));
    sim.edit(|_| ());
    cp.release_inputs(Tick(1));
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
    let exhausted = panics(|| child.step(1)).unwrap();
    let other = child.restore(&cp).unwrap_err();
    let foreign = child.deliver(&mut delivery, Policy::Live).unwrap_err().to_string();
    sim.confirm(Tick(1)).unwrap();
    let confirmed = sim.confirmed_through().unwrap().0;
    let (mut shown, _) = started(1);
    let mut view = View::default();
    shown.advance_views(&mut [&mut view], 2, &Settings::default(), &mut |_, _| {});
    let current = shown.checkpoint();
    let moving = view.camera().unwrap().1.is_some();
    shown.restore(&current).unwrap();
    shown.view(&mut view, &Settings::default());
    let kept = view.camera().unwrap().1.is_some();
    let _ = panics(|| shown.edit(|_| panic!("edit interrupted"))).unwrap();
    let poisoned = panics(|| shown.step(1)).unwrap();
    println!("{moving} {kept} {exhausted} {other} {poisoned}");
    println!("{frames:?} {held} {released} {same} {open} {confirmed} {} {} {refused} {foreign}",
             sim.tick().0, child.tick().0);
}

// Queued changes exercise the live adapter through Sim::refresh_pause.
#[derive(Clone, Copy, Default, Data)]
struct Switch { paused: bool }
struct SwitchGame;
impl Game for SwitchGame {
    type Args = Switch;
    fn registration() -> Registration { Registration::new().pause("paused") }
    fn setup(_: &mut World, _: &Switch) {}
    fn tick(w: &mut World, _: &Input, _: &Switch) { w.emit("switch", 1u32); }
}

struct Scalar;
impl Game for Scalar {
    type Args = bool;
    fn registration() -> Registration { Registration::new() }
    fn setup(_: &mut World, _: &bool) {}
    fn tick(_: &mut World, _: &Input, value: &bool) { assert!(*value); }
}

struct RejectedBake;
impl Game for RejectedBake {
    type Args = ();
    fn registration() -> Registration { Registration::new() }
    fn look_bake() -> Result<Option<exact_game_core::authoring::LookBake>, data::refusal::Fragment> {
        Err(data::refusal::Fragment::new("rejected".into(), "E0752", vec![]))
    }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}
