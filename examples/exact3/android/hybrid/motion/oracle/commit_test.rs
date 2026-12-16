#[test]
fn ah_commit_release_order() {
    use exact_motion::gesture::{GestureCommitKind::*, ReorderDropCommit};
    let mut s = HybridGestureSession::new(1.0);
    let mut kinds = vec![
        SwipeRight,
        SwipeLeft,
        DetentRelease {
            target: 1.0,
            velocity: -0.5,
        },
        HeightRelease {
            height: 42.0,
            velocity: 2.0,
        },
        TransformRelease {
            x: 0.1,
            y: -1.0,
            scale: 1.25,
            vx: 4.0,
            vy: 9.0,
            vscale: -2.0,
        },
        DoubleTap,
        LongPress,
        PanRelease { vx: 1.0, vy: -2.0 },
    ];
    for before_key in [None, Some(String::new()), Some("β".to_owned())] {
        kinds.push(ReorderDrop(Box::new(ReorderDropCommit {
            item_key: "a🧭".into(),
            before_key,
            from_list_id: "source".into(),
            to_list_id: "dst".into(),
        })));
    }
    let want: Vec<_> = kinds
        .into_iter()
        .enumerate()
        .map(|(i, kind)| GestureCommit {
            node: i as u64 + 1,
            kind,
        })
        .collect();
    let mut input = want.clone();
    input.insert(
        9,
        GestureCommit {
            node: 42,
            kind: want[10].kind.clone(),
        },
    );
    s.record_events(input.into_iter().map(GestureProgramEvent::Commit).collect());
    s.detach_node(42);
    assert_eq!(s.take_commits(), want);
    assert!(s.take_commits().is_empty());
}
