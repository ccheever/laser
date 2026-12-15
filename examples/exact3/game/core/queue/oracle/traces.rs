use exact_game_core::*;
use std::panic::{catch_unwind, AssertUnwindSafe};

struct Empty;
impl Game for Empty {
    type Args = u32;
    fn registration() -> Registration {
        Registration::new()
    }
    fn setup(_: &mut World, _: &u32) {}
    fn tick(_: &mut World, _: &Input, _: &u32) {}
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn view(s: &Sim, since: usize) {
    let (n, size) = s.input_log_usage();
    let mut w = data::Writer::new();
    let mut count = 0;
    let answer = s.inputs_queued(since);
    for (t, e) in answer.as_ref().into_iter().flatten() {
        count += 1;
        w.u64(t.0);
        w.bytes(&data::encode(e));
    }
    println!(
        "view {since} {} {n} {size} {} {count}|{}",
        s.input_cursor(),
        answer.is_ok(),
        hex(w.as_bytes())
    );
}
fn event(s: &mut Sim, e: InputEvent) {
    let at = s.tick().0;
    let result = s.input(e.clone());
    let status = match result {
        Ok(()) => 0,
        Err(Refused::InputBeforeNow { .. }) => 1,
        Err(Refused::PressLimit { .. }) => 2,
        Err(Refused::Arguments(_)) => 3,
        Err(Refused::Content(fragment)) => fragment.data.code[1..].parse().unwrap(),
        _ => unreachable!(),
    };
    println!(
        "event {at} {} {status} {}",
        s.input_cursor(),
        hex(&data::encode(&e))
    );
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut s = Sim::new::<Empty>(1, 0, Identity::default()).unwrap();
    s.hold_confirmation();
    let _guard = s.record_inputs();
    view(&s, 0);
    let mut seed = 0x5ea7_u64;
    for tick in 0..8 {
        for j in 0..4 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let at = if j == 0 { tick } else { tick + (seed >> 60) };
            let kind = match j {
                0 => InputKind::Pressed("jump".into()),
                1 => InputKind::Released("é".into()),
                2 => InputKind::Message(Inbound {
                    topic: "ordinary".into(),
                    payload: data::encode(&seed),
                }),
                _ => InputKind::Arguments(data::encode(&(seed as u32))),
            };
            event(
                &mut s,
                InputEvent {
                    at: Tick(at),
                    player: Player((seed >> 32) as u8),
                    kind,
                },
            );
        }
        let cursor = s.input_cursor();
        view(&s, cursor - 2);
        view(&s, cursor);
        s.step(1);
        let refused = catch_unwind(AssertUnwindSafe(|| s.release_inputs(Tick(tick)))).is_err();
        println!("release {tick} {tick} {refused}");
        s.confirm(Tick(tick)).unwrap();
        s.release_inputs(Tick(tick));
        println!("release {tick} {} false", tick + 1);
        view(&s, cursor);
        view(&s, 0);
    }
    for (at, kind) in [
        (7, InputKind::Pressed("old".into())),
        (8, InputKind::Arguments(vec![])),
        (
            8,
            InputKind::Content {
                resource: 9,
                digest: 0,
            },
        ),
        (u64::MAX, InputKind::Pressed("last".into())),
    ] {
        event(
            &mut s,
            InputEvent {
                at: Tick(at),
                player: Player(0),
                kind,
            },
        );
    }
    view(&s, 0);
}
