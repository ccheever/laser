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
