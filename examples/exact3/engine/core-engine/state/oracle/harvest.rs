// Additional test module in the scratch copy. All production bodies and fixtures
// come from the reference. The oracle only projects values and observations.
use super::*;
use exact_core_plan::{ActionError, ReadSite, Trap};
use exact_plan::{ActionsId, SlotsId, Value};
use std::io::Write as _;

mod fault;
mod value_stream;
mod values;
fn hex(x: &[u8]) -> String {
    x.iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn state_vectors() {
    let mut out = std::fs::File::create(std::env::var("CE_VECTORS").unwrap()).unwrap();
    value_stream::generate(
        std::path::PathBuf::from(std::env::var("CE_VECTORS").unwrap()).with_extension("values"),
    );
    let plan = contract::compile(crate::failure_tests::FIXTURE).unwrap();
    let mut h = crate::failure_tests::Host::new(&plan);
    h.engine.open("/").unwrap();
    let engine = &mut h.engine;
    let session = engine.session.as_ref().unwrap();
    let owners: Vec<_> = plan.slots.iter().map(|s| s.owner.is_some() as u8).collect();
    let ids: Vec<_> = plan
        .slots
        .iter()
        .enumerate()
        .filter(|(_, s)| s.owner.is_none())
        .map(|(i, _)| i)
        .collect();
    let initial = journal::initial_writes(&plan, session);
    assert_eq!(initial.len(), ids.len());
    writeln!(out, "roots\t{}\t{:?}", hex(&owners), ids).unwrap();
    let mut write = |id: usize, v: &Value, w: Write| {
        let mut b = Vec::new();
        values::encode(v, &mut b);
        assert_eq!(w.source, None);
        writeln!(
            out,
            "write\t{}\t{}\t{}",
            hex(plan.str(plan.slots[id].name).as_bytes()),
            hex(&b),
            hex(format!("{}{}", w.slot, w.value).as_bytes())
        )
        .unwrap();
    };
    for (&id, w) in ids.iter().zip(initial) {
        write(id, session.slot(SlotsId(id as u32)).unwrap(), w);
    }
    for v in [
        Value::Bool(false),
        Value::Unit,
        Value::Option(None),
        Value::some(Value::Bool(true)),
        Value::str("a\nß𐀀\t\0\r\u{7}\"\\"),
        Value::Number(f64::NAN),
        Value::Number(-0.0),
        Value::Number(0.125),
        Value::Number(7.),
        Value::Number(19.),
        Value::Number(1e15),
        Value::record(vec![Value::list(vec![]), Value::some(Value::Number(-3.5))]),
    ] {
        write(0, &v, journal::write(&plan, SlotsId(0), &v));
    }
    let mut nested = Value::Unit;
    for depth in 1..=65 {
        nested = Value::list(vec![nested]);
        if depth >= 64 {
            write(0, &nested, journal::write(&plan, SlotsId(0), &nested));
        }
    }
    for (i, v) in Verdict::ALL.iter().copied().enumerate() {
        let mut turns = Vec::new();
        let mut a = Arrival::try_from(i as f64).unwrap();
        if i % 2 == 1 {
            a = a.with_observation(38.).unwrap();
        }
        let a = (i != 0).then_some(a);
        let effects = exact_core_plan::WorkEvents {
            released: vec![8, 9],
            cancelled: vec![2],
        };
        journal::record_with_arrival(
            &mut turns,
            i as u64 + 7,
            "/é",
            Cause::Deliver(123),
            v,
            vec![],
            effects,
            a,
        );
        let t = &turns[0];
        let Cause::Deliver(c) = t.cause else { panic!() };
        assert!(t.reads.is_empty() && t.writes.is_empty());
        assert_eq!(t.released, [8, 9]);
        assert_eq!(t.cancelled, [2]);
        let bits = |a: Option<Arrival>| {
            [
                a.map_or(0, |a| !a.ms().to_bits()),
                a.and_then(|a| a.observed_ms()).map_or(0, |x| !x.to_bits()),
            ]
        };
        writeln!(
            out,
            "turn\t{i}\t{:?}\t{}\t{c}\t{}\t{}\t{:?}",
            bits(a),
            t.index,
            t.verdict as u32,
            hex(t.url.as_bytes()),
            bits(t.arrival)
        )
        .unwrap();
    }
    use refusal::Reason as ReasonRow;
    use ActionError as A;
    let refused = CoreVerdict::Refused(RefusalCause::Fault(CoreFault::LayoutRefused(
        LayoutRefusalKey::GridTrackLimit,
    )));
    let mut cases = vec![
        A::UnknownAction(ActionsId(42)),
        A::Event(exact_core_regions::mounted::EventError::ControlPayload(
            "type".into(),
        )),
        A::Trap(Trap::NoResult),
        A::Trap(Trap::NonFiniteSourceArgument {
            pc: Some(3),
            argument: 2,
        }),
        A::Trap(Trap::UnwrapNone { pc: 4 }.at(ReadSite::Binding(exact_plan::BindingsId(5)))),
        A::Trap(Trap::Constraint("layout.limit. fix it").at(ReadSite::Region(3))),
        A::Core(CoreVerdict::ResourceExhausted),
        A::Core(CoreVerdict::Door(exact_core::door::DoorVerdict::Busy)),
        A::Core(CoreVerdict::InvalidPlan(CoreFault::TypeMismatch)),
        A::Core(CoreVerdict::Refused(RefusalCause::Fault(
            CoreFault::InvalidPlan,
        ))),
        A::Core(refused),
        A::Arity {
            action: "act".into(),
            expected: 2,
            actual: 42,
        },
        A::ArgumentType {
            action: "name".into(),
            param: "入力".into(),
        },
        A::NonFiniteValue {
            name: "a\"b\n".into(),
        },
        A::NonFiniteDerive { name: "d".into() },
        A::SlotType { slot: "t".into() },
        A::StringTooLong { name: "x".into() },
        A::NonFiniteClock,
        A::ClockOutOfRange,
        A::MissingRouter,
        A::RouterRefused,
        A::Core(CoreVerdict::ResourceExhausted),
    ];
    use exact_core_eval::QuestionSite;
    use exact_core_regions::mounted::EventError as E;
    cases.extend([
        A::Event(E::UnknownTarget(exact_core::SlotId {
            slot: 0,
            generation: u32::MAX,
        })),
        A::Event(E::ControlPayload(
            "a\u{301}\u{200d}\u{10ffff}\0\n\t\"'".into(),
        )),
        A::Event(E::Argument(Trap::SlotValue {
            slot: 47,
            typed: true,
        })),
        A::Event(E::Argument(
            Trap::Constraint("x\u{e000}")
                .at(ReadSite::Binding(exact_plan::BindingsId(3)))
                .asking(QuestionSite::Argument(7)),
        )),
        A::StringTooLong {
            name: "ab\u{200b}\u{301}\u{2028}竜".into(),
        },
        A::Core(CoreVerdict::InvalidPlan(CoreFault::LayoutRefused(
            LayoutRefusalKey::FontRange,
        ))),
    ]);
    for event in exact_plan::EventKind::ALL {
        cases.push(A::Event(E::MissingHandler(event)));
    }
    for fault in [
        CoreFault::DivByZero,
        CoreFault::CycleDetected,
        CoreFault::InvalidPhase,
        CoreFault::StepBudgetExceeded,
        CoreFault::DepthBudgetExceeded,
        CoreFault::InvalidOpcode,
        CoreFault::UnsupportedOpcode,
        CoreFault::TypeMismatch,
        CoreFault::StackUnderflow,
        CoreFault::OutOfBounds,
        CoreFault::AllocationRefused,
        CoreFault::ResourceExhausted,
        CoreFault::InvalidPlan,
        CoreFault::MalformedRecord,
        CoreFault::MalformedStyle,
        CoreFault::IntegerOverflow,
        CoreFault::StaleSlot,
        CoreFault::StaleBase,
        CoreFault::BudgetExceeded,
        CoreFault::StaleScope,
    ] {
        cases.push(A::Core(CoreVerdict::Refused(RefusalCause::Fault(fault))));
    }
    let short_start = cases.len();
    for c in ['\r', '\n', '\t', '\0', '"', '\\', 'x', '\u{c}', '\u{e}'] {
        cases.push(A::NonFiniteValue {
            name: format!("a{c}b"),
        });
    }
    for (i, error) in cases.into_iter().enumerate() {
        let f = fault::project(&error, Some(&plan));
        let id = (i != 21 && i < short_start).then_some(ActionsId(0));
        let (reason, v) = ReasonRow::delivery(id, error);
        let key = reason.key::<0>();
        let windows = reason.key::<65536>();
        let name = id.map_or("", |id| plan.str(plan.action(id).name));
        let (tag, retry, msg) = match &reason {
            ReasonRow::Named(_) => (0, false, String::new()),
            ReasonRow::Action(a) => (2, a.retry, a.message(&plan)),
            _ => unreachable!(),
        };
        let input = serde_json::json!([
            f.kind,
            f.core,
            f.layout,
            f.field,
            f.names,
            f.chain,
            f.x,
            f.y,
            name,
            id.is_some()
        ]);
        let result = serde_json::json!([tag, v as u32, retry, key, windows, msg]);
        writeln!(out, "fault\t{input}\t{result}").unwrap();
    }
    for (site, outer) in [
        (ReadSite::Derive(exact_plan::DerivesId(0)), 1),
        (ReadSite::Resource(0), 3),
    ] {
        let reason = ReasonRow::Action(ActionRefusal::new(
            None,
            A::Trap(Trap::NoResult.at(site)),
            false,
        ));
        writeln!(out, "reader\t{outer}\t{}", reason.key::<0>()).unwrap();
    }
    for i in 0..=17 {
        let q = engine.take_posted().unwrap();
        let count = q.len();
        engine.restore_posted(q).unwrap();
        let at = i as f64 * 10.;
        let verdict = engine.post_at(Event::Back, at);
        writeln!(
            out,
            "post\t{i}\t{count}\t{}\t{}\t{}",
            at.to_bits(),
            verdict as u32,
            engine.posted_len()
        )
        .unwrap();
    }
    let batch = engine.take_posted().unwrap();
    assert!(!batch.is_empty());
    assert_eq!(engine.post_at(Event::Back, 1.), Verdict::Queued);
    assert_eq!(engine.restore_posted(batch), Err(Verdict::OutOfOrder));
    engine.take_posted().unwrap();
    // Observe floor and verdict separately. Stale time takes precedence
    // over exhausted queue capacity even when only the last row raises it.
    for (n, at) in [
        (15, 8f64),
        (15, 15.),
        (16, 8.),
        (16, 15.),
        (16, 16.),
        (16, 17.),
    ] {
        for i in 1..=n {
            assert_eq!(engine.post_at(Event::Back, i as f64), Verdict::Queued);
        }
        let floor = engine.clock_floor();
        let v = engine.post_at(Event::Back, at);
        writeln!(
            out,
            "queue_floor\t{n}\t{}\t{}\t{}\t{}",
            at.to_bits(),
            floor.to_bits(),
            v as u32,
            engine.posted_len()
        )
        .unwrap();
        engine.take_posted().unwrap();
    }
    for i in 0..=8 {
        let mut log = TurnLog::default();
        log.forgotten = 3;
        for j in 0..i {
            let at = log.next_index();
            journal::record_with_arrival(
                &mut log.turns,
                at,
                "/",
                Cause::Deliver(3),
                Verdict::CommitRefused,
                vec![],
                Default::default(),
                None,
            );
            if j % 2 == 0 {
                log.refused.push((at, ReasonRow::Named("test")));
            }
        }
        for before in [0, 3, 4, 6, u64::MAX] {
            let old = log.forgotten;
            let len = log.turns.len();
            let kept = log.since(before).len();
            let next = log.next_index();
            let result = log.forget(before);
            writeln!(
                out,
                "forget\t{old}\t{len}\t{before}\t{kept}\t{next}\t{result}"
            )
            .unwrap();
        }
    }
    for width in [0, 1, 63, 64, 65, -1, 320 * 64, i32::MAX, i32::MIN] {
        let mut w = WindowState::new(Constraints::new(width, 41000), BodyFont::default(), None);
        w.insets = [width, 0, -9, 81];
        let env = w.layout_env();
        writeln!(
            out,
            "env\t{width}\t{}\t{}\t{}",
            env.viewport[0].to_bits(),
            env.safe_area[0].to_bits(),
            w.font_points().to_bits()
        )
        .unwrap();
    }
    for boxed in [false, true] {
        let mut w = WindowState::new(
            Constraints::new(64, 128),
            BodyFont::default(),
            Some([1.5, 2.25]),
        );
        w.rooted = true;
        w.webpage_origin = Some("example".into());
        w.seen_auth_epoch = u64::MAX;
        w.is_primary = false;
        w.local_app_scheme = 2;
        w.insets = [1, 2, 3, 4];
        w.pending_host_commands.push(HostCommand::Share(None));
        if boxed {
            w.env = Some(Box::new(state::BoxedEnv {
                announced_keyboard: 0.,
                preferences: 19,
                env: Default::default(),
                font: 21.5,
            }));
        }
        let child = w.sibling();
        let mut host = engine.host.sibling();
        host.native_button_sizing = true;
        host.platform_dark = true;
        host.image_intrinsics.insert(12, (3, (1.5, 2.5)));
        let mut other = host.sibling();
        let inputs = other.session_inputs(81, &child);
        writeln!(
            out,
            "sibling\t{:?}",
            [
                boxed as u64,
                child.rooted as u64,
                child.webpage_origin.is_some() as u64,
                child.seen_auth_epoch,
                child.is_primary as u64,
                child.local_app_scheme as u64,
                child.pending_host_commands.len() as u64,
                child.points.is_some() as u64,
                child.preferences() as u64,
                child.font_points().to_bits() as u64,
                other.image_intrinsics.len() as u64,
                other.platform_dark as u64,
                inputs.native_button_sizing as u64,
                inputs.layout_env.is_some() as u64,
                inputs.viewport_preferences as u64,
                inputs.viewport_points.is_some() as u64,
                inputs.insets[2] as u64
            ]
        )
        .unwrap();
    }
    let canonical = |x: f32| {
        if x.is_nan() {
            0x7fc00000u32
        } else {
            x.to_bits()
        }
    };
    for (sample, scale) in [
        (0f32, 1f32),
        (f32::NAN, 1.),
        (1., 0.),
        (0., f32::INFINITY),
        (-0., 1.),
        (-0.25, 2.),
        (1.25, 2.),
        (3.125, 3.),
        (127.5, 1.5),
        (8388608., 1.),
        (f32::MAX, 0.5),
    ] {
        let reference = libm::ceilf(sample * scale) / scale;
        let platform = (sample * scale).ceil() / scale;
        writeln!(
            out,
            "metric\t{}\t{}\t{}\t{}",
            sample.to_bits(),
            scale.to_bits(),
            canonical(reference),
            canonical(platform)
        )
        .unwrap();
    }
    for (old, new) in [(0f64, -0f64), (-0., 0.), (1., 5.), (6., 4.)] {
        engine.timing.arm = Default::default();
        engine
            .timing
            .arm
            .commit_arrival(Some(Arrival::try_from(old).unwrap()));
        engine
            .timing
            .arm
            .commit_arrival(Some(Arrival::try_from(new).unwrap()));
        let last = old.max(new);
        writeln!(
            out,
            "commit\t{}\t{}\t{}\t{}\t{}",
            old.to_bits(),
            new.to_bits(),
            last.to_bits(),
            engine.session.as_ref().unwrap().now().to_bits(),
            engine.clock_floor().to_bits()
        )
        .unwrap();
    }
    engine.timing.arm = Default::default();
    for (clock, shown) in [(true, false), (false, true), (false, false), (true, true)] {
        engine.set_captured_mode(clock, shown);
        let mode = engine.timing.arm.mode as u8;
        let refused = engine.refuses_raw_clock(&Event::Clock { by_ms: None });
        writeln!(out, "mode\t{clock}\t{shown}\t{mode}\t{refused}").unwrap();
    }
    engine.set_captured_mode(true, false);
    use crate::clock_arm::PostedOrder;
    for live in [false, true] {
        engine.timing.clock = if live { Some(Box::new(|| 20.0)) } else { None };
        for stamp in [
            None,
            Some(0.),
            Some(3.),
            Some(10.),
            Some(19.),
            Some(exact_core_plan::MAX_CLOCK),
            Some(exact_core_plan::MAX_CLOCK + 1.),
        ] {
            engine.take_posted().unwrap();
            assert_eq!(engine.post_at(Event::Back, 10.), Verdict::Queued);
            let floor = engine.clock_floor();
            let stamp = stamp.map(|ms| Arrival::try_from(ms).unwrap());
            let v = engine.post_worker_input(Event::Back, stamp).ok().unwrap();
            let (a, o, w) = engine.queue.get(1).map_or((0, 0, 0), |q| {
                let at = q.arrival.map_or(0, |x| !x.ms().to_bits());
                match q.order {
                    PostedOrder::Arrival => (at, 0, 0),
                    PostedOrder::Worker(ms) => (at, 1, ms.to_bits()),
                    PostedOrder::Untimed => (at, 2, 0),
                    _ => unreachable!(),
                }
            });
            writeln!(
                out,
                "worker\t{live}\t{}\t{}\t{}\t{a}\t{o}\t{w}",
                floor.to_bits(),
                stamp.map_or(0, |a| !a.ms().to_bits()),
                v as u32
            )
            .unwrap();
        }
    }
    engine.take_posted().unwrap();
    for (order, ms, observed, commit) in [
        (PostedOrder::Arrival, 3., None, false),
        (PostedOrder::Worker(3.), 7., None, false),
        (PostedOrder::Untimed, 10., None, true),
        (PostedOrder::Replay, 21., Some(29.), true),
        (PostedOrder::Replay, 30., None, false),
        (PostedOrder::Arrival, 31., None, true),
    ] {
        let before = engine.session.as_ref().unwrap().now();
        let mut arrival = Arrival::try_from(ms).unwrap();
        if let Some(t) = observed {
            arrival = arrival.with_observation(t).unwrap();
        }
        let mut a = Some(arrival);
        let v = engine.settle_timed_arrival(&mut a, order);
        let settled = engine.session.as_ref().unwrap().now();
        let sampled = engine.timing.arm.turn_sample.map_or(0, |x| !x.to_bits());
        engine.finish_timed_arrival(commit);
        let end = engine.session.as_ref().unwrap().now();
        let (order, worker) = match order {
            PostedOrder::Arrival => (0, 0),
            PostedOrder::Worker(t) => (1, t.to_bits()),
            PostedOrder::Untimed => (2, 0),
            PostedOrder::Replay => (3, 0),
        };
        let observation = a.unwrap().observed_ms().map_or(0, |x| !x.to_bits());
        let row = serde_json::json!([
            order,
            worker,
            !ms.to_bits(),
            observed.map_or(0, |x| !x.to_bits()),
            commit,
            before.to_bits(),
            v as u32,
            (settled - before).to_bits(),
            sampled,
            observation,
            settled.to_bits(),
            (end - settled).to_bits()
        ]);
        writeln!(out, "settle\t{row}").unwrap();
    }
}
