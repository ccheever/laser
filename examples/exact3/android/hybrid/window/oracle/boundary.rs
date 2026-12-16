#[test]
fn ah_window_boundary() {
    let plan = contract::compile("component App\n  view\n    text \"window\"\n")
        .unwrap()
        .encode();
    let app = AndroidApp::from_bytes(&plan).unwrap();
    let v = Viewport {
        width: 391.,
        height: 845.,
        font: 16.,
    };
    let bars = SafeAreaInsets {
        top: 3.,
        right: 2.,
        bottom: 5.,
        left: 7.,
    };
    let mut session = Session::new_in_app(
        &app,
        1,
        true,
        false,
        "",
        Some(b"bad"),
        v,
        bars,
        crate::FixedMeasure,
        || {},
    )
    .unwrap();
    assert_eq!(session.engine().viewport_sample().safe_area, bars);
    assert!(!session.sync_auth_fence());
    session.error.clear();
    assert!(!session.restore_nav_snapshot(b"bad"));
    assert!(!session.error.is_empty());
    assert!(session.open_url("/"));
    for (bar, keyboard) in [(-0f32, 0f32), (0., -0.)] {
        let edges = SafeAreaInsets {
            bottom: bar,
            ..bars
        };
        let pad = session.resize_window(v, edges, keyboard, false, 6).unwrap();
        assert_eq!(pad.to_bits(), bar.max(keyboard).to_bits());
    }
    for safe in [false, true] {
        assert_eq!(session.resize_window(v, bars, 23., safe, 7), Some(23.));
        assert_eq!(
            session.resize_window(Viewport { width: 0., ..v }, bars, 23., safe, 8),
            None
        );
    }
    for (dual, horizontal, start, size) in [
        (false, true, 0, 0),
        (true, true, 10, 5),
        (true, true, 845, 0),
        (true, false, 380, 11),
        (true, false, 380, 10),
        (true, false, u32::MAX, u32::MAX),
    ] {
        session.set_viewport_fold(dual, horizontal, start, size, start, size);
    }
}

#[test]
fn ah_window_decode() {
    for bytes in [&b""[..], b"not a plan", &[0xff; 63]] {
        let expected = exact_plan::Plan::decode(bytes).err().unwrap().to_string();
        assert_eq!(AndroidApp::from_bytes(bytes).err().unwrap(), expected);
    }
}

#[test]
fn ah_window_registration_lifetime() {
    let plan = contract::compile("component App\n  view\n    text \"window\"\n").unwrap().encode();
    let app = AndroidApp::from_bytes(&plan).unwrap();
    let v = Viewport { width: 400., height: 800., font: 16. };
    let bars = SafeAreaInsets::default();
    let lease = Arc::new(());
    for (primary, rooted) in [(true, false), (true, true), (false, false), (false, true)] {
        let witness = lease.clone();
        let mut session = Session::new_in_app_with_kept(
            &app, 12, primary, rooted, "", Some(b"bad"), Some(b"bad"), v, bars,
            crate::FixedMeasure, move || { let _ = &witness; },
        ).unwrap();
        assert_eq!(app.auth_epoch(), 0);
        assert_eq!(app.find_window_by_target("missing"), None);
        assert_eq!(app.app.window_count(), 1);
        assert_eq!(Arc::strong_count(&lease), 2);
        assert!(session.take_window_intents().is_empty());
        assert_eq!(session.column_rects().len(), 1);
        assert!(session.export_nav_snapshot().is_none());
        session.set_fold_geometry(true, 199, 2);
        assert_eq!(session.engine().viewport_sample().fold.hinge_x, 199.);
        drop(session);
        assert_eq!(Arc::strong_count(&lease), 1);
        assert_eq!(app.app.window_count(), 0);
    }
    for (url, ibc) in [("private:query", None), ("/", Some(Vec::new()))] {
        let witness = lease.clone();
        let error = Session::new_in_app_with_kept_and_ibc(
            &app, 13, true, false, url, Some(b"bad"), None, ibc, v, bars,
            crate::FixedMeasure, move || { let _ = &witness; },
        ).err().unwrap();
        assert!(!error.contains("query"));
        assert_eq!(app.app.window_count(), 0);
        assert_eq!(Arc::strong_count(&lease), 1);
    }
}
