use exact_game_core::*;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[development_commands]
#[derive(Clone, Copy, Debug, PartialEq, Data)]
enum Signal {
    Set(#[hint(0..=24, step = 1)] u32),
}

#[test]
fn command() {
    for tick in [0, u64::MAX] {
        let cmd = Signal::Set(18);
        let topic = development::topic::<Signal>();
        let event = development::event(Tick(tick), cmd);
        println!(
            "DEV {} {} {} {} {}",
            hex(topic[10..].as_bytes()),
            hex(topic.as_bytes()),
            hex(&data::encode(&cmd)),
            hex(&data::encode(&event)),
            tick
        );
    }
}

struct ReadPress;
impl Game for ReadPress {
    type Args = ();
    fn registration() -> Registration {
        Registration::new()
    }
    fn setup(_: &mut World, _: &()) {}
    fn tick(w: &mut World, input: &Input, _: &()) {
        let t = w.tick().0;
        if t != 13 && t != 70 && t != 71 {
            return;
        }
        let mut ps = Writer::new();
        if t == 71 {
            ps.len(0)
        } else {
            ps.len(1);
            ps.u8(0);
            ps.str("jump");
            ps.u64(10);
        }
        for pl in [1, 0] {
            let p = input.player(Player(pl));
            let mut done = Writer::new();
            done.len(0);
            for ticks in [0, 2, 3, 4, 60] {
                println!(
                    "PRESS {} {} {} {} {} {}",
                    hex(ps.as_bytes()),
                    hex(done.as_bytes()),
                    pl,
                    t,
                    ticks,
                    u8::from(p.pressed_within("jump", ticks))
                );
            }
            if t == 70 && pl == 0 {
                p.consume("jump");
                let mut consumed = Writer::new();
                consumed.len(1);
                consumed.u8(0);
                consumed.str("jump");
                println!(
                    "PRESS {} {} {} {} 60 {}",
                    hex(ps.as_bytes()),
                    hex(consumed.as_bytes()),
                    pl,
                    t,
                    u8::from(p.pressed_within("jump", 60))
                );
            }
        }
    }
}
use exact_game_core::data::Writer;
#[test]
fn press_window() {
    let mut sim = Sim::new::<ReadPress>((), 7, Identity::default()).unwrap();
    sim.input(InputEvent {
        at: Tick(10),
        player: Player(0),
        kind: InputKind::Pressed("jump".into()),
    })
    .unwrap();
    sim.step(72);
}

// Calls development::capsule_input through whichever crate this file is
// linked against. The adapter tree must print the same lines as Rust.
#[test]
fn capsule() {
    let topics = ["", "exact.dev", "exact.dev/", "exact.dev/x", "exact.dev?", "Exact.dev/", "xexact.dev/", "λexact.dev/"];
    for (i, topic) in topics.iter().enumerate() {
        for kind in [
            InputKind::Message(Inbound { topic: topic.to_string(), payload: vec![i as u8] }),
            InputKind::Arguments(topic.as_bytes().to_vec()),
            InputKind::Pressed(topic.to_string()),
        ] {
            let tag = match kind { InputKind::Message(_) => 5, InputKind::Arguments(_) => 4, _ => 0 };
            let event = InputEvent { at: Tick(i as u64), player: Player(i as u8), kind };
            let code = development::capsule_input(&event).err().map(|e| e.data.code).unwrap_or("");
            println!("CAPSULE {} {tag} {code:?} {}", hex(topic.as_bytes()), development::reserved(&event));
        }
    }
}

// A pointer's press anchor once its down has been admitted: the primary
// anchor list answers, through whichever crate this file is linked against.
#[test]
fn held_anchor() {
    let mut sim = Sim::new::<ReadPress>((), 7, Identity::default()).unwrap();
    let pointer = |tick: u64, view: u32, phase: PointerPhase, at: [i32; 2]| InputEvent {
        at: Tick(tick),
        player: Player(1),
        kind: InputKind::Pointer(Pointer { position: at, view_size: [9, 9], view, phase, ray: None }),
    };
    sim.input(pointer(1, 5, PointerPhase::Down, [3, -4])).unwrap();
    sim.input(pointer(1, 6, PointerPhase::Down, [i32::MIN, i32::MAX])).unwrap();
    sim.input(pointer(4, 5, PointerPhase::Up, [0, 0])).unwrap();
    for _ in 0..6 {
        let tick = sim.tick().0;
        for (player, view) in [(1, 5), (1, 6), (0, 5), (1, 7)] {
            println!("HOLD {tick} {player} {view} {:?}", sim.contact_anchor(Player(player), view));
        }
        sim.step(1);
    }
}
