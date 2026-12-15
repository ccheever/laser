use exact_core_engine::{CoreEngine, CoreLifecycle, HostInputs, Lifecycle, LifecyclePublisher};
use exact_engine_api::*;
use serde_json::json;
use std::{cell::Cell, rc::Rc};

struct Fixed;
impl StyledPlatform for Fixed {
    fn measure(&self, _: &exact_scene::text::Measurement<'_>) -> Metrics {
        Metrics {
            width: 40.,
            height: 16.,
            baseline: 12.,
        }
    }
}

fn host(width: f32, height: f32) -> HostInputs {
    HostInputs {
        viewport: Viewport {
            width,
            height,
            font: 16.,
        },
        platform: Box::new(Fixed),
        column: exact_core_plan::StyleColumn::Web,
    }
}

struct Publisher(Rc<Cell<bool>>);
impl LifecyclePublisher<CoreEngine> for Publisher {
    type Publication = Revision;
    const SCOPED_INPUT: bool = false;
    fn run(&mut self, e: &mut CoreEngine) -> Verdict {
        self.0.set(true);
        e.run()
    }
    fn take(&mut self, e: &mut CoreEngine) -> Result<Option<Revision>, String> {
        e.take_revision()
    }
    fn acknowledge(&mut self, e: &mut CoreEngine, shown: Acknowledgement) -> Verdict {
        e.acknowledge(shown)
    }
    fn refuse(&mut self, e: &mut CoreEngine, shown: Acknowledgement) -> Verdict {
        e.refuse(shown)
    }
}

fn verdict(v: Verdict) -> u32 {
    match v {
        Verdict::Accepted => 0,
        Verdict::OutOfOrder => 1,
        Verdict::Suspended => 2,
        Verdict::Queued => 3,
        Verdict::QueueFull => 4,
        Verdict::AppRefused => 5,
        Verdict::Idle => 6,
        Verdict::Ended => 7,
        Verdict::WrongSession => 8,
        _ => panic!("unexpected {v:?}"),
    }
}

fn main() {
    // Use the fixture of lifecycle_delegates_retire_step_and_post_viewport_never_underflows.
    let tests = include_str!(concat!(
        env!("RUST_TREE"),
        "/engine/core-engine/tests/audit_p2p3_regressions.rs"
    ));
    let source = tests
        .split_once("fn lifecycle_delegates_retire_step")
        .unwrap()
        .1
        .split_once("r#\"")
        .unwrap()
        .1
        .split_once("\"#;")
        .unwrap()
        .0;
    let plan = contract::compile(source).unwrap();
    // Check admission before capacity, including the first disallowed
    // dimension, both signed zeros, and the last representable body font.
    let router_cases = include_str!(concat!(env!("RUST_TREE"), "/engine/core-engine/src/routing_tests.rs"));
    let typed = router_cases.lines().find_map(|s| s.strip_prefix("const TYPED: &str = ")).unwrap();
    let plain: String = serde_json::from_str(typed.trim_end_matches(';')).unwrap();
    let tabbed = plain.replacen("  home", "  tab home", 1);
    const WITHOUT: u32 = !exact_core_plan::TABS;
    for text in [&plain, &tabbed] {
        let p = contract::compile(text).unwrap();
        for select in [WITHOUT, u32::MAX] {
            let links = exact_core_link::dynamic(exact_core_plan::StyleColumn::Web);
            let mask = links.property_mask;
            let flags: Vec<u8> = p.routes.iter().map(|r| r.tab as u8).collect();
            let result = if select == WITHOUT {
                CoreEngine::<true, true, true, WITHOUT>::product(&p, 7, host(320., 640.), links).map(|_| ())
            } else {
                CoreEngine::<true, true, true, {u32::MAX}>::product(&p, 7, host(320., 640.), links).map(|_| ())
            };
            println!("{}", json!(["tabs", select, mask, exact_core_plan::TABS, flags, result.err()]));
        }
    }
    for (width, height, font) in [
        (320., 640., 16.), (0., 640., f32::NAN), (320., 0., -1.),
        (-1., 640., 16.), (1./128., 1./128., f32::from_bits(1)),
        (320., 640., 0.), (320., 640., -0.), (320., 640., -1.),
        (320., 640., 3355443.), (320., 640., 3355443.25),
        (320., 640., f32::INFINITY), (320., 640., f32::NAN),
    ] {
        let mut h = host(width, height);
        h.viewport.font = font;
        let err = CoreEngine::new(&plan, 7, h).err();
        println!("{}", json!(["product", width.to_bits(), height.to_bits(), font.to_bits(), err]));
    }
    let mut samples = Lifecycle::select(CoreEngine::new(&plan, 8, host(320., 240.)).unwrap());
    let mut probe = |width: u32, height: u32, font: u32| {
        let v = samples.post_viewport(Viewport {
            width: f32::from_bits(width),
            height: f32::from_bits(height),
            font: f32::from_bits(font),
        });
        println!("{}", json!(["admit", width, height, font, verdict(v)]));
    };
    let one = 1f32.to_bits();
    for word in [0, 0x80000000, 1, 0x3bffffff, 0x3c000000, 0x4bffffff,
                 0x4c000000, 0x7f800000, 0x7fc00001, 0xff800000] {
        probe(word, one, one);
        probe(one, word, one);
    }
    for word in [0, 0x80000000, 1, one, 0x4a4ccccc, 0x4a4ccccd,
                 0x7f800000, 0x7fc00001, 0xbf800000] {
        probe(one, one, word);
    }
    for _ in 0..17 {
        probe(one, one, one);
    }
    probe(0, one, one);
    probe(one, one, 0);
    let mut revisions = CoreEngine::new(&plan, 9, host(320., 240.)).unwrap();
    for (opened, flight) in [(false, false), (true, false), (true, true)] {
        if opened && !flight {
            revisions.open("/").unwrap();
        }
        let observed = revisions.take_revision().unwrap().is_some();
        println!("{}", json!(["revision", opened, flight, observed]));
    }
    let engine = CoreEngine::new(&plan, 10, host(320., 240.)).unwrap();
    let called = Rc::new(Cell::new(false));
    let mut lifecycle = Lifecycle::with_publisher(engine, Publisher(called.clone()));
    lifecycle.open("/").unwrap();
    let h = lifecycle.take_publication().unwrap().unwrap().header;
    probe_requests(Acknowledgement::new(h.session, h.revision, h.generation));
    count_reads::<false>(Acknowledgement::new(h.session, h.revision, h.generation));
    count_reads::<true>(Acknowledgement::new(h.session, h.revision, h.generation));
    let Ok(Answered::Node(Some(btn))) = lifecycle.sync(Question::Find {
        test_id: "btn".into(),
    }) else {
        panic!()
    };
    let mut operations = vec![
        (1, 0),
        (0, 0),
        (6, 0),
        (3, 0),
        (2, 400),
        (5, 0),
        (2, 500),
        (4, 0),
        (4, 0),
        (1, 0),
        (1, 0),
        (2, 420),
        (3, 0),
        (4, 0),
        (0, 0),
        (4, 0),
        (4, 0),
        (4, 0),
    ];
    for i in 0..18 {
        operations.push((2, 500 + i));
    }
    operations.push((2, 0));
    operations.extend(std::iter::repeat_n((4, 0), 18));
    let mut seed = 0x9b0753u32;
    for _ in 0..64 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        operations.push((
            [2, 3, 4, 4, 4, 5, 0, 1][(seed >> 29) as usize],
            300 + seed % 128,
        ));
    }
    for (op, x) in operations {
        let n = lifecycle.session_records().len();
        let before = lifecycle.engine().lifecycle_posted_len();
        let turn = lifecycle.next_turn_index();
        called.set(false);
        let width = if x == 0 { f32::NAN } else { x as f32 };
        let v = match op {
            0 => lifecycle.post_session_activity(SessionActivity::Running),
            1 => lifecycle.post_session_activity(SessionActivity::Suspended),
            2 => lifecycle.post_viewport(Viewport {
                width,
                height: 300.,
                font: 16.,
            }),
            3 => lifecycle.post(Event::Press { node: btn }),
            4 => lifecycle.run(),
            5 => lifecycle.engine_mut().run(),
            6 => lifecycle.acknowledge(Acknowledgement::new(h.session, h.revision, h.generation)),
            _ => unreachable!(),
        };
        let after = lifecycle.engine().lifecycle_posted_len();
        let sample = lifecycle.engine().viewport_sample();
        let recorded = lifecycle.session_records().len() - n;
        if recorded != 0 {
            let r = lifecycle.session_records().last().unwrap();
            assert_eq!(r.verdict, v);
            assert_eq!(r.after_turns, turn);
            assert_eq!(
                r.input,
                SessionInput::Activity(if op == 1 {
                    SessionActivity::Suspended
                } else {
                    SessionActivity::Running
                })
            );
        }
        println!(
            "{}",
            json!([
                "life",
                op,
                width.to_bits(),
                before,
                after,
                verdict(v),
                called.get() as u32,
                sample.width.to_bits(),
                sample.height.to_bits(),
                sample.font.to_bits(),
                recorded,
                lifecycle.completions_held() as u32,
                turn
            ])
        );
    }
    // Keep the opaque stamp in this process. Session matching is checked
    // even during suspension. No clock can be advanced by these refusals.
    let _ = lifecycle.post_session_activity(SessionActivity::Suspended);
    assert!(lifecycle.completions_held());
    let session = lifecycle.engine().lifecycle_session();
    let mut epoch = reply_authority::ReplyEpoch::default();
    for (incoming, owner, reading) in [
        (session + 1, 0, 7.5_f64),
        (session, u64::MAX, -0.0),
        (session, 0, 0.125),
        (session + 1, 1, 100.0),
        (session, 9, 9007199254740992.0),
    ] {
        let stamp = epoch.issue_for_owner(incoming, 1, owner).1;
        let arm = ArmedDeadline {
            time: Deadline { at_ms: 41.5, now_ms: 19., tolerance_ms: 2.25 },
            owner,
            construction: Construction { session: incoming, generation: 23, stamp },
        };
        let turn = lifecycle.next_turn_index();
        let before = lifecycle.session_records().len();
        let result = lifecycle.post_deadline(arm, reading);
        let rows = &lifecycle.session_records()[before..];
        if incoming == session {
            assert_eq!(rows, [SessionRecord {
                after_turns: turn,
                input: SessionInput::Wake { arm, now_ms: reading },
                verdict: Verdict::Suspended,
            }]);
            let SessionInput::Wake { now_ms, .. } = &rows[0].input else { unreachable!() };
            assert_eq!(now_ms.to_bits(), reading.to_bits());
        } else {
            assert!(rows.is_empty());
        }
        let payload = [owner, incoming, arm.construction.generation, arm.time.at_ms.to_bits(),
                       arm.time.now_ms.to_bits(), arm.time.tolerance_ms.to_bits(), reading.to_bits()];
        println!("{}", json!(["wake", session, turn, payload, verdict(result), rows.len()]));
    }
    // The clock interval carries a unique id through wraparound and transfer.
    let mut queue = CoreEngine::new(&plan, 22, host(320., 240.)).unwrap();
    queue.open("/").unwrap();
    let mut serial = 0;
    for (pushes, pops) in [(18, 7), (9, 12), (15, 17), (4, 1)] {
        for _ in 0..pushes {
            serial += 1;
            let status = queue.post(Event::Clock {
                by_ms: Some(f64::from(serial)),
            });
            println!(
                "{}",
                json!(["queue", 0, serial, verdict(status), queue.posted_len()])
            );
        }
        for _ in 0..pops {
            let status = queue.run();
            let id = if status == Verdict::Idle {
                0
            } else if let Cause::Event(Event::Clock { by_ms: Some(id) }) =
                &queue.latest_turn().unwrap().cause
            {
                *id as u32
            } else {
                panic!("unexpected clock turn")
            };
            println!(
                "{}",
                json!(["queue", 1, id, verdict(status), queue.posted_len()])
            );
        }
        let held = queue.take_posted().unwrap();
        assert!(queue.posted_is_empty());
        queue.restore_posted(held).unwrap();
        let events = queue.take_posted_events();
        for (i, event) in events.iter().enumerate() {
            let Event::Clock { by_ms: Some(id) } = event else {
                panic!()
            };
            println!("{}", json!(["queue", 2, *id as u32, i, events.len()]));
        }
        queue.restore_posted_events(events);
    }
    // A plan without a router refuses a non-root even after a successful open.
    let mut plain = CoreEngine::new(&plan, 31, host(320., 240.)).unwrap();
    for url in ["", "/other", "/é", "/", "/", "/invalid"] {
        let before = plain.next_turn_index();
        let result = plain.open(url);
        if let Err(e) = &result {
            assert_eq!(e.detail, url);
            assert_eq!(e.fix, "open / for a plan without routes");
        }
        println!(
            "{}",
            json!(["open", url, before, result.is_ok(), plain.next_turn_index()])
        );
    }
    let notes = include_str!(concat!(
        env!("RUST_TREE"),
        "/engine/core-engine/src/kept_answers_tests.rs"
    ));
    let source = notes
        .split_once("const KEPT_NOTES: &str = r#\"")
        .unwrap()
        .1
        .split_once("\"#;")
        .unwrap()
        .0;
    let plan = contract::compile(source).unwrap();
    for (i, account) in [None, Some(""), Some("account")].into_iter().enumerate() {
        for image in [&[][..], b"bad image"] {
            let mut e = CoreEngine::new(&plan, 50 + i as u64, host(390., 844.)).unwrap();
            let open = |e: &mut CoreEngine| match account {
                None => e.open_kept("/item/42", image),
                Some(key) => e.open_kept_for_account("/item/42", key, image),
            };
            let first = open(&mut e).unwrap();
            let second = open(&mut e).unwrap_err();
            assert_eq!(second.detail, "session is already open");
            let cold = e.take_kept().is_some();
            let work = e.take_work();
            let v = e.deliver(
                &work[0].capability,
                Reply::Response {
                    status: 200,
                    headers: vec![("Cache-Control".into(), "max-age=60".into())],
                    body: br#"{"title":"Hello Kept"}"#.to_vec(),
                },
            );
            assert_eq!(v, Verdict::Accepted);
            let live = e.take_kept();
            let clean = e.take_kept().is_some();
            println!(
                "{}",
                json!([
                    "kept",
                    i,
                    !image.is_empty(),
                    first,
                    cold,
                    live.is_some(),
                    clean
                ])
            );
        }
    }
    for flags in 0..4 {
        let mut links = exact_core_link::dynamic(exact_core_plan::StyleColumn::Web);
        if flags & 1 == 0 {
            links.regions = None;
        }
        if flags & 2 == 0 {
            links.routes = None;
        }
        println!(
            "{}",
            json!([
                "selection",
                flags,
                exact_core_engine::edits(&links),
                exact_core_engine::routes(&links)
            ])
        );
    }
    // Same construction, host inputs and clock as the retirement case in initial_tests.
    let path = std::path::Path::new(env!("RUST_TREE")).join("apps/hello/app.contract");
    let plan = exact_plan::Plan::decode(&contract::compile_path(&path).unwrap().encode()).unwrap();
    let mut engine = CoreEngine::new(&plan, 1, host(390., 844.)).unwrap();
    assert_eq!(engine.live_clock(Box::new(|| 100.)), Verdict::Accepted);
    engine.open("/").unwrap();
    let mut answers = vec![];
    while !engine.retire_step() {
        answers.push(false);
        assert!(answers.len() < 10000);
    }
    answers.push(true);
    answers.push(engine.retire_step());
    println!(
        "{}",
        json!([
            "retire",
            answers,
            verdict(engine.live_clock(Box::new(|| 200.)))
        ])
    );
}

// Every read of the pending count is observable through CoreLifecycle.
// Pack the exact order of reads and effects as octal digits.
struct Probe<const SCOPED: bool> {
    pending: usize,
    stalled: bool,
    trace: Cell<u64>,
}

impl<const S: bool> Probe<S> {
    fn effect(&self, digit: u64) {
        self.trace.set(self.trace.get().checked_mul(8).unwrap() + digit);
    }
}

impl<const S: bool> Engine for Probe<S> {
    type Capability = ();
    fn info(_: &()) -> CapabilityInfo { CapabilityInfo { ticket: 42, session: 1, generation: 1, owner: 3, kind: Kind::OneShot } }
    fn post(&mut self, _: Event) -> Verdict { unreachable!() }
    fn run(&mut self) -> Verdict {
        self.effect(2);
        if self.pending == 0 || self.stalled {
            Verdict::Idle
        } else {
            self.pending -= 1;
            Verdict::Accepted
        }
    }
    fn sync(&mut self, _: Question) -> Result<Answered, Verdict> { self.effect(4); Err(Verdict::AppRefused) }
    fn deliver(&mut self, _: &(), _: Reply) -> Verdict { self.effect(5); Verdict::Accepted }
    fn take_work(&mut self) -> Vec<Work<()>> { self.effect(5); Vec::new() }
    fn take_cancelled(&mut self) -> Vec<Ticket> { self.effect(6); Vec::new() }
    fn resize(&mut self, _: Viewport) -> Verdict {
        self.effect(4);
        Verdict::Accepted
    }
    fn acknowledge(&mut self, _: Acknowledgement) -> Verdict { Verdict::Accepted }
    fn refuse(&mut self, _: Acknowledgement) -> Verdict { unreachable!() }
    fn take_revision(&mut self) -> Result<Option<Revision>, String> { unreachable!() }
    fn open(&mut self, _: &str) -> Result<String, Refusal> { self.effect(5); Ok("/".to_owned()) }
    fn url(&self) -> String { unreachable!() }
    fn turns(&self, _: u64) -> Vec<Turn> { unreachable!() }
    fn next_turn_index(&self) -> u64 { 0 }
}

impl<const S: bool> CoreLifecycle for Probe<S> {
    fn lifecycle_session(&self) -> u64 { 1 }
    fn lifecycle_posted_len(&self) -> usize {
        self.effect(1);
        self.pending
    }
    fn lifecycle_clock_selected(&self) -> bool { false }
    fn lifecycle_queued_wake_owner(&self) -> Option<u64> { None }
    fn lifecycle_turns_from_mut(&mut self, _: u64) -> &mut [Turn] { unreachable!() }
    fn apply_posted_viewport(&mut self, _: Viewport) -> Verdict {
        self.effect(3);
        Verdict::Accepted
    }
}

struct ReadPublisher;
impl<const S: bool> LifecyclePublisher<Probe<S>> for ReadPublisher {
    type Publication = Revision;
    const SCOPED_INPUT: bool = S;
    fn run(&mut self, e: &mut Probe<S>) -> Verdict { e.run() }
    fn take(&mut self, _: &mut Probe<S>) -> Result<Option<Revision>, String> { unreachable!() }
    fn acknowledge(&mut self, e: &mut Probe<S>, a: Acknowledgement) -> Verdict { e.acknowledge(a) }
    fn refuse(&mut self, _: &mut Probe<S>, _: Acknowledgement) -> Verdict { unreachable!() }
}

fn count_reads<const S: bool>(ack: Acknowledgement) {
    for pending in [0, 1, 2, u32::MAX as usize, 1usize << 32, 1usize << 40, usize::MAX - 16] {
        for mask in 0..16 {
            // A direct, running, unstalled drain would require billions of calls.
            // Observe single runs and all bounded direct cases at these counts.
            if pending > 2 && mask & 14 == 8 && (S || mask & 1 != 0) {
                continue;
            }
            let probe = Probe::<S> { pending, stalled: mask & 2 != 0, trace: Cell::new(0) };
            let mut l = Lifecycle::with_publisher(probe, ReadPublisher);
            assert_eq!(l.acknowledge(ack), Verdict::Accepted);
            let viewport = Viewport { width: 320., height: 240., font: 16. };
            if mask & 1 != 0 {
                assert_eq!(l.post_viewport(viewport), Verdict::Queued);
            }
            if mask & 4 != 0 {
                assert_eq!(l.post_session_activity(SessionActivity::Suspended), Verdict::Accepted);
            }
            l.engine().trace.set(0);
            let v = if mask & 8 == 0 { l.run() } else { l.resize(viewport) };
            let flags = mask + if S { 16 } else { 0 };
            println!("{}", json!(["reads", flags, pending, verdict(v), l.engine().trace.get()]));
        }
    }
}

impl<const S: bool> InsetViewport for Probe<S> {
    fn resize_with_insets(&mut self, v: Viewport, _: SafeAreaInsets) -> Verdict {
        self.resize(v)
    }
}

impl<const S: bool> EnvViewport for Probe<S> {
    fn resize_with_sample(&mut self, sample: ViewportSample) -> Verdict {
        self.resize(sample.viewport())
    }
}

impl<const S: bool> Calls for Probe<S> {
    fn take_calls(&mut self) -> Vec<Call<()>> {
        self.effect(5);
        Vec::new()
    }
}

impl<const S: bool> Deadlines for Probe<S> {
    fn live_clock(&mut self, _: Box<dyn FnMut() -> f64>) -> Verdict {
        self.effect(5);
        Verdict::Accepted
    }
    fn deadline(&self) -> Option<Deadline> { self.effect(6); None }
    fn armed_deadline(&mut self) -> Option<ArmedDeadline> { self.effect(5); None }
    fn post_deadline(&mut self, _: ArmedDeadline, _: f64) -> Verdict {
        self.effect(5);
        Verdict::Queued
    }
}

fn probe_requests(ack: Acknowledgement) {
    for suspended in [false, true] {
        for op in 0..16 {
            let probe = Probe::<true> { pending: 1, stalled: false, trace: Cell::new(0) };
            let mut l = Lifecycle::with_publisher(probe, ReadPublisher);
            assert_eq!(l.acknowledge(ack), Verdict::Accepted);
            if suspended {
                assert_eq!(l.post_session_activity(SessionActivity::Suspended), Verdict::Accepted);
            }
            let v = Viewport { width: 320., height: 240., font: 16. };
            let before = l.session_records().len();
            let status = match op {
                0 => verdict(l.run()),
                1 => verdict(l.sync(Question::Find { test_id: "x".into() }).err().unwrap()),
                2 => verdict(l.resize(v)),
                3 => verdict(l.resize_recorded(v, None).0),
                4 => verdict(l.resize_with_insets(v, SafeAreaInsets::default())),
                5 => verdict(l.resize_with_sample(ViewportSample::from_viewport(v))),
                6 => match l.open("/") {
                    Ok(url) => { assert_eq!(url, "/"); 0 }
                    Err(e) => {
                        assert_eq!(e.reason, exact_location::Reason::Table);
                        assert_eq!(e.detail, "Suspended");
                        assert_eq!(e.fix, Verdict::Suspended.fix());
                        2
                    }
                },
                7 => { assert!(l.take_work().is_empty()); 0 }
                8 => { assert!(l.take_calls().is_empty()); 0 }
                9 => verdict(l.live_clock(Box::new(|| 2.))),
                10 => { assert!(l.armed_deadline().is_none()); 0 }
                11 => verdict(l.deliver(&(), Reply::Response { status: 200, headers: vec![], body: vec![] })),
                12 => {
                    let mut epoch = reply_authority::ReplyEpoch::default();
                    let stamp = epoch.issue_for_owner(1, 1, 3).1;
                    let arm = ArmedDeadline {
                        time: Deadline { at_ms: 41.5, now_ms: 19., tolerance_ms: 2.25 },
                        owner: 3,
                        construction: Construction { session: 1, generation: 1, stamp },
                    };
                    verdict(l.post_deadline(arm, 1.))
                }
                13 => u32::from(l.completions_held()),
                14 => { assert!(l.take_cancelled().is_empty()); 0 }
                15 => { assert!(l.deadline().is_none()); 0 }
                _ => unreachable!(),
            };
            let rows = &l.session_records()[before..];
            if let Some(record) = rows.first() {
                assert_eq!(record.verdict, Verdict::Suspended);
                match record.input {
                    SessionInput::Reply(42) if op == 11 => (),
                    SessionInput::Wake { arm, .. } if op == 12 && arm.owner == 3 => (),
                    _ => panic!("unexpected refusal"),
                }
            }
            println!("{}", json!(["request", suspended, op, status, l.engine().trace.get(), rows.len()]));
        }
    }
}
