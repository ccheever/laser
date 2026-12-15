#[test]
fn ao_samples_view() {
    use crate::hex;
    for raw in [
        b"".as_slice(),
        b"/",
        b"exact3:///",
        b"a:b",
        b"lab://links?from=sim",
        b"http:",
        b"hTtPs://x",
        b"httpX://x",
        b"htt://x",
        b"/a:b",
        b"a/b:c",
        b"exact3://abc/def",
        b"exact3:/a b",
        b":",
        b"\xff",
        b"a\xc2",
        b"a\xe0\xa0b",
        b"kept",
        "筆".as_bytes(),
    ] {
        let result = read(raw.as_ptr(), raw.len());
        let word = std::str::from_utf8(raw)
            .map(|_| raw.len() as u64)
            .unwrap_or_else(|e| e.valid_up_to() as u64 | (e.error_len().unwrap_or(0) as u64) << 32);
        println!("AO read {} {} {}", hex(raw), word, result.is_ok());
        if let Err(e) = result {
            println!("AO diagnostic 7 {word} - - {}", hex(e.as_bytes()));
        }
        if let Ok(s) = location(raw.as_ptr(), raw.len()) {
            println!(
                "AO scheme {} {} {}",
                hex(raw),
                matches!(s, std::borrow::Cow::Owned(_)),
                hex(s.as_bytes())
            );
        }
    }
    for (offset, maximum, done) in [(0., 0., false), (-1.5, 45.75, true), (13., 100., false)] {
        let (r, value) = scroll(5, 7, Target::new(4, 8, 10), offset, maximum, done);
        println!(
            "AO scroll {} {} {done} {} {} {}",
            offset.to_bits(),
            maximum.to_bits(),
            r.kind,
            r.phase,
            hex(&value)
        );
    }
}

// In this independent oracle module, drive the original presentation with
// timer.rs's fixture and read both host and session deadlines.
#[test]
fn ao_samples_deadline() {
    use crate::startup_tests::{clock_fixture, listing, product, Styled, CLOCK_FIXTURE};
    use exact_engine_api::DEFAULT_VIEWPORT;
    use exact_engine_origin::CollectionLinks;
    use exact_origin_start::Progress;
    use std::{sync::mpsc, time::Duration};
    let app=clock_fixture(&CLOCK_FIXTURE.replace("  view:\n",
        "  state fired = false\n  action tick\n    fired = true\n  task wait when !fired key=fired\n    after(250, tick)\n  view:\n"));
    let tmp = tempfile::tempdir().unwrap();
    let (tx, rx) = mpsc::channel();
    let mut pending = crate::collection::projected(
        CollectionLinks::for_admitted_plan(&app.plan),
        app.envelope.clone(),
        tmp.path().canonicalize().unwrap().join("timer"),
        1,
        Box::new(Styled),
        DEFAULT_VIEWPORT,
        Duration::from_secs(10),
        Box::new(move || {
            let _ = tx.send(());
        }),
        || product(&app.envelope, listing()),
    )
    .unwrap()
    .joining();
    let live = loop {
        match pending.pump() {
            Progress::Ready(s) => break s,
            Progress::Waiting(s) => pending = s,
            Progress::Refused(e) => panic!("{e}"),
        }
        rx.recv_timeout(Duration::from_secs(10)).unwrap();
    };
    extern "C" fn now() -> f64 {
        50_000.
    }
    unsafe {
        let raw = Presentation::new(live);
        assert!(exact_origin_view_live_clock(raw, now));
        assert!(exact_origin_view_open_clocked(raw, b"/".as_ptr(), 1));
        for offset in [0., 1000.] {
            let s = &mut *raw.cast::<Presentation>();
            assert!(s.opened(Some((now(), Some(offset)))));
            let (due, tol) = s.started.engine.0.timer_deadline().unwrap();
            for t in [50_000., 50_249., 50_250., 50_251.] {
                let (mut at, mut leeway) = (0., 0.);
                assert!(exact_origin_view_deadline(raw, t, &mut at, &mut leeway));
                println!(
                    "AO deadline {} {} {} {} {} {} {}",
                    now().to_bits(),
                    offset.to_bits(),
                    due.to_bits(),
                    tol.to_bits(),
                    t.to_bits(),
                    at.to_bits(),
                    leeway.to_bits()
                );
            }
        }
        let target = Target::new(11, 12, 13);
        for (tag, queued) in [(1, 1), (2, 2), (4, 3), (3, 4)] {
            match tag {
                1 => assert!(exact_origin_view_press(raw, &target)),
                2 => assert!(exact_origin_view_text(raw, &target, b"kept".as_ptr(), 4)),
                4 => assert!(exact_origin_view_wake(raw, 50_008.)),
                _ => assert!(exact_origin_view_scrolled(
                    raw, 1, 2, &target, 1., 12., false
                )),
            }
            let s = &*raw.cast::<Presentation>();
            assert_eq!(s.clock.waiting.len(), queued);
            println!(
                "AO route {tag} {} {}",
                queued > 1,
                s.clock.waiting.len() == queued
            );
        }
        #[cfg(all(exact_native, exact_canvas_images))]
        {
            let last_error = || {
                let mut n = 0;
                let p = exact_origin_view_error(raw, &mut n);
                std::str::from_utf8(std::slice::from_raw_parts(p, n)).unwrap().to_owned()
            };
            for kind in 0..=40 {
                let ok = exact_origin_view_native(raw, &target, kind, 9, b"a".as_ptr(), 1);
                assert_eq!(ok, exact_scene::NativeEvent::of(kind).is_some());
            }
            assert_eq!(last_error(), "unknown native event kind 40");
            assert_eq!(last_error(), "");
            assert!(!exact_origin_view_native(
                raw,
                &target,
                1,
                9,
                b"\xff".as_ptr(),
                1
            ));
            assert!(!exact_origin_view_native_decision(
                raw,
                std::ptr::null_mut()
            ));
            exact_origin_view_set_presented_dialogs(raw, std::ptr::null(), 1);
            let row = exact_scene::NaturalImageSize {
                session: 1,
                revision: 11,
                node: 12,
                generation: 13,
                width: 1.,
                height: 2.,
                source_offset: 0,
                source_count: 1,
            };
            assert!(exact_origin_view_image_sizes(
                raw,
                std::ptr::null(),
                0,
                std::ptr::null(),
                0
            ));
            assert!(!exact_origin_view_image_sizes(
                raw,
                std::ptr::null(),
                1,
                std::ptr::null(),
                0
            ));
            assert!(!exact_origin_view_image_sizes(
                raw,
                &row,
                1,
                std::ptr::null(),
                1
            ));
            assert!(!exact_origin_view_image_sizes(
                raw,
                &row,
                1,
                std::ptr::null(),
                0
            ));
            assert!(!exact_origin_view_image_sizes(
                raw,
                &row,
                1,
                b"\xff".as_ptr(),
                1
            ));
            let bad_source = "image size source is outside its UTF-8 arena; report the shown source";
            assert_eq!(last_error(), bad_source);
            let result = exact_origin_view_image_sizes(raw, &row, 1, b"a".as_ptr(), 1);
            assert_ne!(last_error(), bad_source);
            println!("AO optional {result}");
        }
        exact_origin_view_free(raw);
    }
}
