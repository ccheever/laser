// Installed only after the unmodified Cargo suite. This test drives private
// calls which run off the libtest thread or outside the default targets.
#[cfg(test)]
mod probe {
    use super::*;
    use crate::api::Answer;

    #[test]
    fn history_binding_probe() {
        history_short_turns();
        history_release_pages();
        let temp = tempfile::tempdir().unwrap();
        let app = temp.path().join("app.contract");
        let open = |source: &str| {
            std::fs::write(&app, source).unwrap();
            let engine = exact_core_engine::CoreEngine::from_app(&app, 23).unwrap();
            let mut state = State::new(engine, Box::new(|| unreachable!()), None, "here".into());
            assert!(matches!(
                state.handle(Op::Open("/".into())).unwrap(),
                Answer::Opened(Ok(_))
            ));
            state
        };
        let mut state = open(include_str!("../tests/scroll/app.contract"));
        let entry = crate::state::Between::Call {
            op: Op::TakeRevision,
            edit: Some("".into()),
            source: None,
        };
        assert_eq!(entry.call(), Some(&Op::TakeRevision));
        assert_eq!(entry.edit(), Some(""));
        assert!(state
            .abandoned_requests(&state.books, 0, &[], "")
            .is_empty());
        assert_eq!(
            state
                .layout(&[("products".into(), "width".into())])
                .unwrap(),
            [640.]
        );
        assert_eq!(state.layout(&[]).unwrap(), Vec::<f64>::new());
        assert_eq!(
            state
                .layout(&[("products".into(), "other".into())])
                .unwrap_err(),
            "unknown layout measurement \"other\""
        );
        assert_eq!(
            state
                .layout(&[("missing".into(), "width".into())])
                .unwrap_err(),
            "no node has test ID \"missing\""
        );
        assert!(state.why("nothing-at-all").is_err());
        let source = include_str!("state_tests/reader_tests.rs")
            .split("r#\"")
            .nth(1)
            .unwrap()
            .split("\"#")
            .next()
            .unwrap();
        for invalid in [true, false] {
            let mut s = open(source);
            let Answer::Work(work) = s.handle(Op::TakeWork).unwrap() else {
                panic!()
            };
            let cap = &work[0].capability;
            use exact_engine_api::Engine;
            let mut wide = vec![s.record(&Range::Since(None)).unwrap()[0].clone(); PAGE + 1];
            wide[PAGE].writes.push(Written {
                path: "fixture".into(),
                new: "v".into(),
                old: Some("old".into()),
                at: None,
            });
            assert!(matches!(s.state(&wide,"fixture"),Ok(Why::State(x)) if x.written.is_some()));
            assert!(
                matches!(s.request(&wide,cap.ticket),Some(Why::Request(x)) if x.ticket==cap.ticket)
            );
            let suffix = s.engine.turns(0);
            let lost = s.abandoned_requests(&Books::new(), 0, &suffix, "base");
            assert!(lost
                .iter()
                .any(|row| row.capability.ticket == cap.ticket && row.why.issued.turn < s.turns()));
            assert!(matches!(
                s.why(&cap.ticket.to_string()),
                Ok(Why::Request(_))
            ));
            assert_eq!(s.abandoned_reference(&[], cap.ticket, cap.generation), None);
            if invalid {
                let report = s.answer_report(cap.clone(), Reply::Called(Ok(vec![])));
                assert_eq!(report.verdict, Verdict::ReplyRefused);
                assert!(report.refusal.is_some());
            } else {
                s.test_delivery(
                    cap.ticket,
                    Reply::Response {
                        status: 200,
                        headers: vec![],
                        body: b"42".to_vec(),
                    },
                )
                .unwrap();
            }
        }
    }
}
