// The device witness also inspects the foreground Activity and live
// accessibility tree. Only the in-process actions are possible here.
#[test]
fn ah_history_sequences() {
    use crate::entries_delta::{extract_entries_with, predictive_back_enabled};
    let plan = contract::compile(HISTORY_PROBE_APP).unwrap().encode();
    let app = AndroidApp::from_bytes(&plan).unwrap();
    let v = Viewport { width: 390., height: 844., font: 16. };
    for injected in [false, true] {
        let mut session = Session::new_in_app(
            &app, 71, true, false, "/", None, v, SafeAreaInsets::default(),
            crate::FixedMeasure, || {},
        ).unwrap();
        let _ = session.take_and_acknowledge_delta();
        if injected {
            assert!(session.open_url_at("/step1", 1));
            let _ = session.take_and_acknowledge_delta();
            assert_eq!(session.engine().url(), "/step1");
            continue;
        }
        for (turn, route, depth) in [(0, "/", 1), (1, "/step1", 2), (2, "/step2", 2), (3, "/", 1)] {
            assert_eq!(session.engine().url(), route);
            let snap = session.snapshot();
            let entries = extract_entries_with(snap, &[], None, session.back_top_visit());
            assert_eq!(entries.len(), depth);
            assert_eq!(predictive_back_enabled(&entries), depth == 2);
            if turn == 3 {
                // The host would dispatch this press to Android. When
                // forced directly, stock accepts it but stays at root.
                assert!(session.back(40));
                let _ = session.take_and_acknowledge_delta();
                assert_eq!(session.engine().url(), "/");
                let after = extract_entries_with(session.snapshot(), &[], None, session.back_top_visit());
                assert_eq!(after.len(), 1);
                assert!(!predictive_back_enabled(&after));
                break;
            }
            if turn == 2 {
                assert!(session.back(30));
            } else {
                let name = if turn == 0 { "btn-push-step1" } else { "btn-replace-step2" };
                let (&id, _) = session.test_ids.iter().find(|(_, test)| test.as_str() == name).unwrap();
                let generation = snap.item(id).unwrap().node.generation;
                assert!(session.press(snap.header.revision, id, generation, 10 * (turn + 1)));
            }
            let _ = session.take_and_acknowledge_delta();
        }
    }
}
