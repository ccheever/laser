// Run this exact source with the original model and the integrated adapter.
use exact_model::{fixtures::Fixture, *};

fn main() {
    for id in (0..=10).chain([u16::MAX]) {
        println!("fixture {id} {:?}", Fixture::from_id(id));
    }
    for v in Verdict::ALL {
        println!("verdict {v:?} {} {}", v.delivered(), v.fix());
    }
    for kind in [
        Kind::OneShot,
        Kind::Subscription,
        Kind::Durable(Recovery::Unknown),
        Kind::Durable(Recovery::Idempotent),
    ] {
        let info = CapabilityInfo {
            ticket: 1,
            session: 2,
            generation: 3,
            owner: 4,
            kind,
        };
        println!("class {kind:?} {:?}", info.class());
    }
    for path in [
        vec![],
        vec![String::new()],
        vec!["ab".into(), "c".into()],
        vec!["a".into(), "bc".into()],
        vec!["\0\t\n🚂".into()],
    ] {
        let a = InstanceKey::new(u64::MAX, u32::MAX, path, 1);
        let mut b = a.clone();
        b.mount_incarnation = 2;
        for row in [None, Some("".into()), Some("\n\"".into())] {
            let c = a.child(19, 13, row, 0);
            println!(
                "key {c:?} {} {:?} {} {} {} {}",
                c.owner_key(),
                c.create_command(),
                a.reload_compatible(&b),
                a.reload_compatible(&c),
                a.reload_compatible_with_slots(&b, &["a", "b"], &["a", "b"]),
                a.reload_compatible_with_slots(&b, &["a", "b"], &["ab"])
            );
        }
    }
    for f in Fixture::ALL {
        let base = f.initial();
        println!(
            "app {f:?} {base:?} {:?} {:?} {:?}",
            f.durable_keys(),
            f.laws(base.clone()),
            f.laws(State::new())
        );
        for limit in [0, i64::MIN, i64::MAX, -1, 7] {
            let state = State::from([(0, limit), (1, limit), (2, limit), (65535, -17)]);
            let mut reads = Reads::new(&state);
            for key in [65535, 3, 3, 0, 2] {
                println!("read {key} {}", reads.get(key));
            }
            for key in (4..48).rev() {
                reads.get(key);
            }
            println!("ledger {:?}", reads.finish());
            let mut reads = Reads::new(&state);
            reads.get(65535);
            for action in [0, 1, 2, 3, 4, 65535] {
                let p = f.propose(Input::Action { owner: 3, action }, &mut reads);
                println!("action {action} {p:?}");
            }
            for sequence in [0, i64::MAX as u64, u64::MAX] {
                for answer in [
                    Answer::Value(1),
                    Answer::Value(-1),
                    Answer::Failed(u16::MAX),
                ] {
                    let p = f.propose(
                        Input::Completion {
                            owner: 3,
                            handler: 1,
                            completion: Completion { sequence, answer },
                        },
                        &mut reads,
                    );
                    println!("reply {sequence} {answer:?} {p:?}");
                }
            }
            println!("combined {:?}", reads.finish());
            let mut reads = Reads::new(&state);
            let p = f.propose(
                Input::Completion {
                    owner: 3,
                    handler: 1,
                    completion: Completion {
                        sequence: u64::MAX,
                        answer: Answer::Value(1),
                    },
                },
                &mut reads,
            );
            println!("refusal {p:?} {:?}", reads.finish());
        }
    }
    let mut m = Fixture::Timer.model();
    let s = Schedule {
        scenario: 5,
        seed: 1,
        commands: Fixture::Timer.setup(),
    }
    .to_text();
    println!("schedule {s:?}");
    for c in Schedule::from_text(&s).unwrap().commands {
        println!(
            "step {:?}",
            m.step(Command::from_text(&c.to_text()).unwrap())
        );
    }
    println!("key present {}", !m.state_key().is_empty());
    let cap = m.capability(1).unwrap();
    println!("carrier {:?} {:?}", cap.info(), cap.class());
    println!(
        "verdict {:?}",
        m.deliver(
            cap,
            Completion {
                sequence: 0,
                answer: Answer::Value(8)
            }
        )
    );
    let trace = trace_text(&m.records());
    let requests = request_text(&m.observe().requests);
    println!("trace {trace:?} {:?}", parse_trace(&trace));
    println!("requests {requests:?} {:?}", parse_requests(&requests));
    let image = m.into_durable().to_text();
    println!("image {image:?} {:?}", DurableState::from_text(&image));

    for f in Fixture::ALL {
        for ns in [0, u64::MAX - 1, u64::MAX] {
            let mut original = Model::new(f, ns, PressMode::Posted);
            for c in f.setup() {
                original.step(c);
            }
            let d = original.into_durable();
            println!(
                "external {f:?} {ns} {:?}",
                DurableState::from_text(&d.to_text())
            );
            let mut restored = Model::from_durable(f, d, PressMode::Posted);
            println!("typed {:?} {:?}", restored.observe(), restored.records());
            restored.step(Command::Drain);
            println!("drained {:?} {:?}", restored.observe(), restored.records());
        }
    }
}
