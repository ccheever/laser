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
    for command in ["retire 3", "life 3 Inactive", "life 3 HiddenPaused"] {
        let sender = setup(RetiredReply, 100);
        let mut receiver = setup(Counter, 100);
        receiver.step(Command::from_text(command).unwrap());
        let v = receiver.deliver(
            sender.capability(1).unwrap(),
            Completion { sequence: 0, answer: Answer::Value(5) },
        );
        println!("{v:?} {command} {:?} {:?}", receiver.observe(), receiver.records());
    }
    let top = Model::new(Counter, u64::MAX, PressMode::Posted);
    println!("top {:?}", top.into_durable().to_text());
    for f in Fixture::ALL {
        let image = setup(f, 100).into_durable().to_text();
        let bytes = (0..image.len()).step_by(2)
            .map(|i| u8::from_str_radix(&image[i..i+2], 16).unwrap())
            .collect::<Vec<_>>();
        let image = String::from_utf8(bytes).unwrap();
        let (header, rest) = image.split_once('\n').unwrap();
        for i in [3, 4] {
            for value in [u64::MAX - 1, u64::MAX] {
                let mut fields = header.split_whitespace().map(str::to_owned).collect::<Vec<_>>();
                fields[i] = value.to_string();
                let text = format!("{}\n{rest}", fields.join(" "));
                let d = DurableState::from_text(&text.bytes().map(|b| format!("{b:02x}")).collect::<String>()).unwrap();
                let mut m = Model::from_durable(f, d, PressMode::Posted);
                for command in f.setup().into_iter().chain(vec![Command::Drain; 3]) {
                    m.step(command);
                }
                println!("{f:?} {i} {value} {:?} {:?}", m.observe(), m.into_durable().to_text());
            }
        }
    }
}
