use crate::api::Answer;
use exact_engine_api::{Answered, Engine};

fn observe(rows: &mut Vec<Value>) {
    for &v in Verdict::ALL {
        rows.push(json!(["verdict", v as u32, v.delivered()]));
    }
    let temp = tempfile::tempdir().unwrap();
    let app = temp.path().join("app.contract");
    std::fs::write(&app, include_str!("../tests/scroll/app.contract")).unwrap();
    let engine = exact_core_engine::CoreEngine::from_app(&app, 23).unwrap();
    let mut state = State::new(engine, Box::new(|| unreachable!()), None, "here".into());
    assert!(matches!(
        state.handle(Op::Open("/".into())).unwrap(),
        Answer::Opened(Ok(_))
    ));
    for target in ["products", "order", "missing"] {
        let found = state.engine.sync(Question::Find {
            test_id: target.into(),
        });
        state.absorb(None);
        let node = match found {
            Ok(Answered::Node(node)) => node,
            _ => panic!("find"),
        };
        let Some(node) = node else {
            let err = state
                .layout(&[(target.into(), "width".into())])
                .unwrap_err();
            rows.push(json!(["find", target, err]));
            continue;
        };
        let mut p = exact_scene::Producer::new(1, 1).unwrap();
        p.walked(state.engine.resolved().unwrap().unwrap()).unwrap();
        let snap = p.snapshot();
        let (x, y, w, h) = snap.window_frame(node).unwrap();
        let baseline = snap.text_baseline(node);
        for d in [
            "width", "height", "x", "left", "y", "top", "right", "bottom", "centerX", "centerY",
            "baseline", "width!", "",
        ] {
            let result = state
                .layout(&[(target.into(), d.into())])
                .map(|r| r[0].to_bits());
            rows.push(json!([
                "layout",
                target,
                node,
                d,
                [x.to_bits(), y.to_bits(), w.to_bits(), h.to_bits()],
                snap.navigation_covered(node),
                baseline.map(f32::to_bits),
                result
            ]));
        }
    }
    queries(rows, &mut state);
    // The live reply fixture has a single HTTP resource.
    let source = include_str!("state_tests/reader_tests.rs")
        .split("r#\"")
        .nth(1)
        .unwrap()
        .split("\"#")
        .next()
        .unwrap();
    std::fs::write(&app, source).unwrap();
    for invalid in [true, false] {
        let engine = exact_core_engine::CoreEngine::from_app(&app, 23).unwrap();
        let mut s = State::new(engine, Box::new(|| unreachable!()), None, "here".into());
        s.handle(Op::Open("/".into())).unwrap();
        let Answer::Work(work) = s.handle(Op::TakeWork).unwrap() else {
            panic!()
        };
        let cap = &work[0].capability;
        let mut legacy = cap.clone();
        legacy.owner = 0;
        for c in [legacy, cap.clone(), cap.clone()] {
            let authorized = s.authorize(&c).is_ok();
            let before = s.turns();
            let reply = if invalid {
                Reply::Called(Ok(vec![]))
            } else {
                Reply::Response {
                    status: 200,
                    headers: vec![],
                    body: b"42".to_vec(),
                }
            };
            let answer = s.answer_report(c.clone(), reply);
            let still = s.books.outstanding.contains(&c.ticket);
            rows.push(json!([
                "answer",
                c.ticket,
                c.owner,
                authorized,
                before,
                s.turns(),
                answer.verdict as u32,
                answer.refusal,
                still
            ]));
        }
    }
}
