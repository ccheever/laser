// The same executable source is linked once to stock and once to the
// overlay. It observes public state only. It never imports the bindings.
use exact_game_core::*;
struct Empty;
impl Game for Empty {
    type Args = u32;
    fn registration() -> Registration {
        Registration::new()
    }
    fn setup(_: &mut World, _: &u32) {}
    fn tick(_: &mut World, _: &Input, _: &u32) {}
}
fn press(n: u32) -> InputEvent {
    InputEvent {
        at: Tick(0),
        player: Player(0),
        kind: InputKind::Pressed(format!("jump{n}")),
    }
}
fn diagnostic(run: impl FnOnce()) {
    let error = std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)).unwrap_err();
    let message = error
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| error.downcast_ref::<&str>().copied())
        .unwrap();
    println!("{message}");
}
fn main() {
    let mode = std::env::args().nth(1).unwrap();
    let mut s = Sim::new::<Empty>(1, 0, Identity::default()).unwrap();
    match mode.as_str() {
        // An unrecorded message owns the zeroed allocation but never reads
        // its payload. The pending press and capsule probes must not pack it.
        "wide" => {
            let mut big = press(0);
            big.kind = InputKind::Message(Inbound {
                topic: "ordinary".into(),
                payload: vec![0; 1usize << 32],
            });
            s.input(big).unwrap();
            s.input(press(1)).unwrap();
            s.check_capsule_inputs().unwrap();
            let guard = s.record_capsule_inputs().unwrap();
            println!("{} {}", guard.is_attached(), s.input_cursor());
        }
        "diagnostics" => {
            std::panic::set_hook(Box::new(|_| {}));
            diagnostic(|| s.set_args(false));
            diagnostic(|| s.release_inputs(Tick(0)));
            let mut first = s.record_inputs();
            diagnostic(|| drop(s.record_inputs()));
            first.detach();
            let second = s.record_inputs();
            diagnostic(|| first.attach());
            drop(second);
            first.attach();
            println!("{}", s.inputs_queued(17).unwrap_err());
            let mut invalid = press(0);
            invalid.kind = InputKind::Arguments(vec![]);
            println!("{}", s.input(invalid).unwrap_err());
            s.step(1);
            println!("{}", s.input(press(0)).unwrap_err());
            for n in 0..256 {
                let mut e = press(n);
                e.at = s.tick();
                s.input(e).unwrap();
            }
            let mut last = press(256);
            last.at = s.tick();
            println!("{}", s.input(last).unwrap_err());
        }
        "is_paused" => println!("{}", s.is_paused()),
        "inject_input_fault" => {
            s.inject_input_fault(InputFault::UnboundedPresses);
            for i in 0..256 {
                s.input(press(i)).unwrap()
            }
            println!("{:?}", s.input(press(256)));
        }
        "check_capsule_inputs" => {
            s.send("exact.dev/", 1u32).unwrap();
            println!("{:?}", s.check_capsule_inputs());
        }
        "record_capsule_inputs" => {
            let _guard = s.record_capsule_inputs().unwrap();
            println!("{:?}", s.send("exact.dev/", 1u32));
        }
        "new" | "is_attached" => println!("{}", s.record_inputs().is_attached()),
        "release_inputs" => {
            let _guard = s.record_inputs();
            s.input(press(0)).unwrap();
            s.step(1);
            s.release_inputs(Tick(0));
            println!("{:?}", s.input_log_usage());
        }
        _ => {
            let mut guard = s.record_inputs();
            match mode.as_str() {
                "input" => println!("{:?}", s.input(press(0))),
                "set_args" => s.set_args(7u32),
                "send" => s.send("ordinary", 2u32).unwrap(),
                _ => s.input(press(0)).unwrap(),
            }
            match mode.as_str() {
                "drop" => drop(guard),
                "detach" => guard.detach(),
                "attach" => {
                    guard.detach();
                    guard.attach()
                }
                _ => (),
            }
            println!(
                "{} {:?} {:?} {:?}",
                s.input_cursor(),
                s.input_log_usage(),
                s.inputs_queued(0),
                s.holding()
            );
        }
    }
}
