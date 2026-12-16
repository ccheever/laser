// Exactly one API call per bracket. Build inputs before entering and
// observe opaque return values after leaving, so neither can mask a skip.
use exact_model::{fixtures::Fixture, *};

macro_rules! probe {
    ($name:literal, $target:literal, $call:expr $(, $project:ident)?) => {{
        eprintln!("begin {} {}", $name, $target);
        if option_env!("MODEL_RETURN_RUST") == Some($name) {
            eprintln!("end {}", $name);
            println!("{}", option_env!("MODEL_ANSWER").unwrap());
        } else {
            let value = $call;
            eprintln!("end {}", $name);
            $(let value = $project(value);)?
            println!("{} {:?}", $name, value);
        }
    }};
}

fn observe(m: Model<Fixture>) -> Observation {
    m.observe()
}
fn present(k: Vec<u8>) -> bool {
    !k.is_empty()
}
fn issued() -> Model<Fixture> {
    let mut m = Fixture::Durable.model();
    for c in Fixture::Durable.setup() {
        m.step(c);
    }
    m
}

fn main() {
    let f = Fixture::Durable;
    let state = State::from([(0, 72)]);
    let mut reads = Reads::new(&state);
    probe!("Fixture::from_id", "model_run/10", Fixture::from_id(10));
    probe!("Fixture::setup", "model_run/10", f.setup());
    probe!("Fixture::model", "model_session/1", f.model(), observe);
    probe!("Fixture::initial", "model_encode/22", f.initial());
    probe!("Fixture::durable_keys", "model_encode/23", f.durable_keys());
    probe!("Fixture::laws", "model_encode/24", f.laws(state.clone()));
    probe!(
        "Fixture::propose",
        "model_ledger/1",
        f.propose(
            Input::Action {
                owner: 3,
                action: 0
            },
            &mut reads
        )
    );
    probe!("Reads::get", "model_ledger/0", reads.get(0));
    probe!(
        "Verdict::delivered",
        "model_delivered",
        Verdict::Accepted.delivered()
    );
    probe!("Verdict::fix", "model_run/6", Verdict::WrongSession.fix());
    let a = InstanceKey::new(4, 3, vec!["row".into()], 1);
    probe!(
        "InstanceKey::child",
        "model_encode/15",
        a.child(7, 4, Some("x".into()), 3)
    );
    probe!("InstanceKey::owner_key", "model_encode/12", a.owner_key());
    probe!(
        "InstanceKey::create_command",
        "model_encode/13",
        a.create_command()
    );
    probe!(
        "InstanceKey::reload_compatible",
        "model_encode/14",
        a.reload_compatible(&a)
    );
    probe!(
        "InstanceKey::reload_compatible_with_slots",
        "model_encode/14",
        a.reload_compatible_with_slots(&a, &["a"], &["a"])
    );
    let m = issued();
    let c = m.capability(1).unwrap();
    let info = c.info();
    probe!("Capability::class", "model_encode/28", c.class());
    probe!("CapabilityInfo::class", "model_encode/28", info.class());
    probe!(
        "Model::new",
        "model_session/1",
        Model::new(f, 101, PressMode::Posted),
        observe
    );
    probe!("Model::observe", "model_session/11", m.observe());
    probe!("Model::records", "model_session/0", m.records());
    probe!(
        "Model::state_key",
        "model_session/9",
        m.state_key(),
        present
    );
    probe!("Model::capability", "model_session/4", m.capability(1));
    let mut receiver = issued();
    probe!(
        "Model::deliver",
        "model_session/3",
        receiver.deliver(
            c,
            Completion {
                sequence: 42,
                answer: Answer::Failed(1)
            }
        )
    );
    let mut fresh = f.model();
    probe!("Model::step", "model_session/2", fresh.step(Command::Drain));
    let records = m.records();
    let requests = m.observe().requests;
    let from = issued();
    probe!(
        "Model::into_durable",
        "model_session/8",
        from.into_durable()
    );
    let image = m.into_durable();
    let other = image.clone();
    probe!(
        "Model::from_durable",
        "model_session/14",
        Model::from_durable(f, other, PressMode::Posted),
        observe
    );
    let schedule = Schedule {
        scenario: 6,
        seed: 9,
        commands: f.setup(),
    };
    let cmd = Command::Drain;
    let durable = image.to_text();
    let scheduled = schedule.to_text();
    let log = trace_text(&records);
    let req = request_text(&requests);
    probe!(
        "Command::from_text",
        "model_run/5",
        Command::from_text("drain")
    );
    probe!("Command::to_text", "model_encode/5", cmd.to_text());
    probe!(
        "Schedule::from_text",
        "model_run/1",
        Schedule::from_text(&scheduled)
    );
    probe!("Schedule::to_text", "model_encode/1", schedule.to_text());
    probe!(
        "DurableState::from_text",
        "model_run/4",
        DurableState::from_text(&durable)
    );
    probe!("DurableState::to_text", "model_encode/4", image.to_text());
    probe!("trace_text", "model_encode/2", trace_text(&records));
    probe!("request_text", "model_encode/3", request_text(&requests));
    probe!("parse_trace", "model_run/2", parse_trace(&log));
    probe!("parse_requests", "model_run/3", parse_requests(&req));
}
