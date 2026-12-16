// Appended only to the installed probe's scratch library.
pub fn verify_scroll_journal() {
    use exact_session_host::ScrollMotion::*;
    let mut journal = Journal::default();
    for motion in [
        Start,
        End,
        By(-0.0),
        Offset(f64::from_bits(0x7ff8_0000_0000_0042)),
    ] {
        let i = journal.len();
        journal
            .try_push((
                Record::Scroll {
                    test_id: "β".into(),
                    motion,
                },
                None,
            ))
            .unwrap();
        let Some((
            Record::Scroll {
                test_id,
                motion: got,
            },
            None,
        )) = journal.get(i)
        else {
            panic!("missing scroll")
        };
        assert_eq!(test_id, "β");
        match (motion, got) {
            (Start, Start) | (End, End) => {}
            (By(a), By(b)) | (Offset(a), Offset(b)) => assert_eq!(a.to_bits(), b.to_bits()),
            _ => panic!("wrong scroll motion"),
        }
        assert!(journal.replies.slots.is_empty());
    }
    journal.clear();
    assert_eq!(journal.len(), 0);
    verify_reply_pool(&mut journal);
}

fn verify_reply_pool(journal: &mut Journal) {
    use exact_engine_api::{
        CallFailure, CallFailureKind, DurableCompletion, DurableFailure, DurableFailureKind,
        FailureKind, Kind, Recovery, Reply,
    };
    let mut expected = Vec::new();
    for kind in [
        Kind::OneShot,
        Kind::Subscription,
        Kind::Durable(Recovery::Idempotent),
        Kind::Durable(Recovery::Unknown),
    ] {
        let capability = CapabilityInfo {
            session: 99,
            generation: u64::MAX,
            kind,
            ticket: 0,
            owner: 7,
        };
        for reply in [
            Reply::Response {
                status: u16::MAX,
                headers: vec![("β".into(), "\0".into()), ("β".into(), "".into())],
                body: vec![0, 255, 1],
            },
            Reply::Failed {
                kind: FailureKind::Decode,
                message: "invalid β".into(),
            },
            Reply::Called(Ok(vec![255; 513])),
            Reply::Called(Err(CallFailure {
                kind: CallFailureKind::Unavailable,
                message: "bad".into(),
            })),
            Reply::Durable(DurableCompletion {
                operation: 0,
                attempt: u64::MAX,
                recovery: Recovery::Idempotent,
                outcome: Ok(vec![128, 255]),
            }),
            Reply::Durable(DurableCompletion {
                operation: u64::MAX,
                attempt: 7,
                recovery: Recovery::Unknown,
                outcome: Err(DurableFailure {
                    kind: DurableFailureKind::RecoveryRequired,
                    message: "β".into(),
                }),
            }),
        ] {
            let entry = (
                Record::Reply {
                    capability: capability.clone(),
                    reply,
                },
                Some(Verdict::ReplyRefused),
            );
            journal.try_push(entry.clone()).unwrap();
            expected.push(entry);
        }
    }
    for (i, want) in expected.into_iter().enumerate() {
        assert_eq!(journal.get(i), Some(want));
    }
    journal.clear();
    assert!(journal.get(0).is_none());
}

// Inspect the same live state used by send_journaled, candidate replay
// and reopening. The public Answer carries the two presentation counters.
pub fn verify_host_state(root: &Path) {
    let source = root.join("state");
    fs::create_dir_all(&source).unwrap();
    fs::write(
        source.join("app.contract"),
        "routes nav:\n  home \"/\"\ncomponent App:\n  view:\n    text \"state\" testId=\"shown\"\n",
    )
    .unwrap();
    let mut host = Interim::launch(&source, &root.join("live")).unwrap();
    assert_eq!(host.state[4], 0);
    let open = host.send(Record::Open("/".into()));
    assert!(matches!(open.result, Ok(Answered::Opened(Ok(_)))));
    assert_eq!(open.at.applied, open.at.presented);
    assert_eq!(host.state[0], host.journal.len() as u64);
    host.send(Record::SetStyle {
        test_id: "shown".into(),
        property: "opacity".into(),
        value: "0.5".into(),
    })
    .result
    .unwrap();
    assert_eq!(host.state[4], 1);
    host.reopen().unwrap();
    assert_eq!(host.at().applied, 0);
    host.send(Record::Close).result.unwrap();
}
