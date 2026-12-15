// Compile this same carrier against the reference and the integrated library.
use exact_model::{fixtures::Fixture, *};
fn setup(f: Fixture, ns: u64) -> Model<Fixture> {
    let mut m = Model::new(f, ns, PressMode::Posted);
    for c in f.setup() {
        m.step(c);
    }
    m
}
fn main() {
    use Fixture::*;
    for (from, to, ns, reload) in [
        (Timer, Durable, 100, false),
        (Timer, Timer, 100, false),
        (Timer, Subscription, 100, false),
        (Subscription, Timer, 100, false),
        (Timer, Timer, 200, false),
        (Timer, Timer, 100, true),
        (Durable, Counter, 100, false),
        (Timer, Counter, 100, false),
    ] {
        let sender = setup(from, ns);
        let mut receiver = setup(to, 100);
        if reload {
            receiver.step(Command::Reload);
        }
        let cap = sender.capability(1).unwrap();
        let v = receiver.deliver(
            cap,
            Completion {
                sequence: 0,
                answer: Answer::Value(5),
            },
        );
        println!(
            "{from:?} {to:?} {ns} {reload} {v:?} {:?} {:?}",
            receiver.observe(),
            receiver.records()
        );
    }
}
