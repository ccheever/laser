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
