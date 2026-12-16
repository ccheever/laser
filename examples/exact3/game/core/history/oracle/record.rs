mod initial;
mod hooks;
#[allow(dead_code, unused_imports)]
mod poison;
#[allow(dead_code, unused_imports)]
mod loaded;
#[path = "physics_baseline.rs"]
mod physics;
mod scratch;
mod field;
include!("games.rs");

fn main() {
    if std::env::args().nth(1).as_deref() == Some("scenario") {
        return poison::adapter_scenario();
    }
    harvest();
    initial::record_initial();
    initial::record_session();
    initial::record_metadata();
    initial::record_retained();
    for n in [0, 1, 2, 8] { hooks::record_hook(n); }
    physics::record_game();
    field::record_game();
    loaded::record_game();
    scratch::record_game();
    loaded::record_loaded();
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    transactions();
    poison::record_interruptions();
    poison::record_tally();
    poison::record_capture();
    poison::record_retries();
    std::panic::set_hook(hook);
    let mut x = 0x8db1f771_u32;
    for ticks in [0, 1, 2, 4, 5, 12, 50, 300, 600, 65536].into_iter().chain((0..16).map(|_| {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        x >> 22
    })) {
        println!("physics {ticks} {}", physics::run(ticks));
    }
}

use exact_game_core::*;

fn text(tag: u32, a: u64, b: u64, input: &str, value: impl std::fmt::Display) {
    fn hex(s: &str) -> String {
        s.bytes().map(|b| format!("{b:02x}")).collect()
    }
    println!("text {tag} {a} {b} x{} {}", hex(input), hex(&value.to_string()));
}

fn harvest() {
    text(1, 255, 0, "jump▲", Refused::PressLimit { player: Player(255), action: "jump▲".into() });
    text(2, 3, 12, "", Refused::InputBeforeNow { at: Tick(3), now: Tick(12) });
    text(3, 4, 4, "", Refused::RestoreConfirmed { checkpoint: Tick(4), confirmed: Tick(4) });
    for (a, b) in [(3, 4), (4, 3), (7771623755017703449, 16941810153312736505)] {
        text(3, a, b, "", Refused::RestoreConfirmed { checkpoint: Tick(a), confirmed: Tick(b) });
    }
    text(4, 0, 0, "", Refused::RestoreOtherHistory);
    text(5, 0, 0, "", Refused::RestoreOtherRecording);
    text(6, u64::MAX, 4, "", Refused::ConfirmAhead { through: Tick(u64::MAX), now: Tick(4) });
    text(7, 0, 0, "", Refused::DeliveryOtherHistory);
    use data::DecodeError::*;
    let fragment = data::refusal::Fragment::new("α detail".into(), "E0494", vec![]);
    text(0, 0, 0, "α detail", Refused::Content(fragment));
    text(11, 9, 0, "", Refused::Arguments(End { at: 9 }));
    text(12, usize::MAX as u64, 0, "a bool", Refused::Arguments(Invalid { at: usize::MAX, what: "a bool" }));
    text(13, 1, 0, "", Refused::Arguments(UnknownField { ty: 1, tag: 0 }));
    text(14, 255, u32::MAX as u64, "", Refused::Arguments(MissingField { ty: 255, tag: u32::MAX }));
    text(15, 987, 34, "", Refused::Arguments(UnknownVariant { ty: 987, tag: 34 }));
    for (capacity, len) in [(7usize, 12usize), (u32::MAX as usize, 1usize << 32),
                            (1usize << 32, (1usize << 32) + 1)] {
        text(16, capacity as u64, len as u64, "", Refused::Arguments(TooLong { capacity, len }));
    }
    text(11, 1u64 << 32, 0, "", Refused::Arguments(End { at: 1usize << 32 }));
    text(16, 0, usize::MAX as u64, "", Refused::Arguments(TooLong { capacity: 0, len: usize::MAX }));
    text(17, u64::MAX, 0, "", Refused::Arguments(Reshaped { ty: u64::MAX }));
    text(17, 16051330573011412420, 5427337570942515215, "]}foo", Refused::Arguments(Reshaped { ty: 16051330573011412420 }));
    let bytes = data::encode(&Identity { logic: 0x0102, content: 0xff00 });
    for n in 0..=17 {
        let mut input = bytes.clone();
        input.resize(n, 1);
        let (code, at, a, b) = match data::decode::<Identity>(&input) {
            Ok(id) => (0, n, id.logic, id.content),
            Err(End { at }) => (1, at, 0, 0),
            Err(Invalid { at, what: "the end of the value" }) => (2, at, 0, 0),
            other => panic!("{other:?}"),
        };
        println!("identity x{} {code} {at} {a} {b}", input.iter().map(|b| format!("{b:02x}")).collect::<String>());
    }
    text(9, 8, 7, "tally", ForkRefused { capability: "tally", bytes: 8, budget: 7 });
    text(10, 0, 0, "", format!("{:?}", fresh().lifetime()));
    for n in [0, 1, 2, 3, 4, 12, 50] {
        let mut sim = fresh();
        sim.hold_confirmation();
        sim.step(n);
        for at in [0, 1, n.saturating_sub(1), n, n+1, 0, u64::MAX] {
            let before = sim.confirmed_through().map_or(0, |t| t.0+1);
            let (code, value) = match sim.confirm(Tick(at)) {
                Ok(()) => (0, sim.confirmed_through().unwrap().0 + 1),
                Err(Refused::ConfirmAhead { through, now }) if through == Tick(at) => (4, now.0),
                other => panic!("{other:?}"),
            };
            println!("confirm {n} {before} {at} {code} {value}");
        }
        let mut frames = vec![];
        fresh().advance_with(n, &Settings::default(), &mut |s| frames.push(s.tick().0));
        println!("frames {n} {}", frames.iter().map(u64::to_string).collect::<Vec<_>>().join(" "));
    }
    for same in [false, true] {
        for active in [false, true] {
            for captured in [false, true] {
                for past in [false, true] {
                    let mut sim = fresh();
                    sim.step(4);
                    let guard = captured.then(|| sim.record_inputs());
                    let cp = if same { sim.checkpoint() } else { fresh().checkpoint() };
                    if !active { drop(guard); }
                    let _new = (active && !captured).then(|| sim.record_inputs());
                    if past { sim.step(1); }
                    let (code, value) = match sim.restore(&cp) {
                        Ok(()) => (0, sim.tick().0),
                        Err(Refused::RestoreOtherHistory) => (1, 0),
                        Err(Refused::RestoreOtherRecording) => (2, 0),
                        Err(Refused::RestoreConfirmed { checkpoint, confirmed }) if checkpoint == cp.tick() => (3, confirmed.0),
                        x => panic!("{x:?}"),
                    };
                    println!("restore {same} {active} 1 {} {} {} {code} {value}", captured as u64, cp.tick().0, sim.confirmed_through().unwrap().0+1);
                }
            }
        }
    }
}

struct Empty;
impl Game for Empty {
    type Args = ();
    fn registration() -> Registration { Registration::new() }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}

fn fresh() -> Sim {
    Sim::new::<Empty>((), 1, Identity::default()).unwrap()
}

fn transactions() {
    // edges.rs and poison.rs exercise these histories at the same frontiers.
    for (start, budget, request) in [(50, 300, 300), (2, 1, 2), (0, 0, 1), (2, 2, 1), (0, 1, 0)] {
        let mut parent = fresh();
        parent.hold_confirmation();
        parent.step(start);
        let cp = parent.checkpoint();
        let mut child = parent.fork(ForkBudget { ticks: budget, bytes: 0 }).unwrap();
        let refused = caught(|| child.step(request));
        let foreign = matches!(child.restore(&cp), Err(Refused::RestoreOtherHistory));
        let child_tick = child.tick().0;
        let confirmed = child.confirmed_through().map_or(0, |tick| tick.0 + 1);
        let mut delivery = Delivery::new(child.lifetime());
        let sealed = child.deliver(&mut delivery, Policy::Live).unwrap().is_empty();
        println!("fork {start} {budget} {request} {refused} {foreign} {child_tick} {confirmed} {sealed}");
    }
    let mut sim = fresh();
    sim.hold_confirmation();
    sim.step(2);
    let cp = sim.checkpoint();
    let interrupted = caught(|| sim.edit(|_| panic!("edit")));
    let step = caught(|| sim.step(1));
    let checkpoint = caught(|| drop(sim.checkpoint()));
    let restore = caught(|| { let _ = sim.restore(&cp); });
    let mut opened = cp.open();
    opened.step(2);
    println!("poison 2 {interrupted} {step} {checkpoint} {restore} {} {} {}",
        sim.tick().0, opened.tick().0, sim.lifetime() == opened.lifetime());
}

fn caught(f: impl FnOnce()) -> bool {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).is_err()
}
