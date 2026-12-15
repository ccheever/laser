#[test]
fn session_aim_oracle() {
    for &verdict in Verdict::ALL {
        println!("AIM message 1 {} {}", verdict as u32, post_error(verdict));
    }
    struct Fixture;
    impl Platform for Fixture {
        fn measure(&self, text: &str, size: f32, width: f32) -> Metrics {
            Metrics {
                width: (text.len() as f32 * size).min(width),
                height: size,
                baseline: size,
            }
        }
    }
    let plan = contract::compile(include_str!("../tests/scroll/app.contract"))
        .unwrap()
        .encode();
    let make = || {
        exact_apple_session::core_engine(
            &plan,
            28,
            Box::new(Fixture),
            Viewport {
                width: 390.,
                height: 844.,
                font: 17.,
            },
        )
    };
    for open in [None, Some(true), Some(false)] {
        let r = ImageSession::build_with_open(28, || Err("fixture".into()), open);
        println!(
            "AIM create {} {} {}",
            open.is_some(),
            open.unwrap_or(false),
            r.is_ok()
        );
    }
    let mut s = ImageSession::build::<true>(28, make).unwrap();
    let revision = unsafe { Box::from_raw(s.take(false).cast::<Revision>()) };
    let h = revision.header;
    let shown = unsafe { *Box::from_raw(capture(&mut s)) };
    assert_eq!(
        s.images.acknowledge(
            &mut s.base.engine().unwrap().engine,
            Acknowledgement::new(h.session, h.revision, h.generation)
        ),
        Verdict::Accepted
    );
    let mut find = |name: &str| {
        let Answered::Node(Some(node)) = s
            .base
            .engine()
            .unwrap()
            .sync(Question::Find {
                test_id: name.into(),
            })
            .unwrap()
        else {
            panic!()
        };
        Target::new(
            h.revision,
            node,
            s.images
                .producer
                .snapshot()
                .item(node)
                .unwrap()
                .node
                .generation,
        )
    };
    let first = find("first");
    let remove = find("remove");
    for (id, offset, max) in [
        (29, 10., 10.),
        (28, f64::NAN, 10000.),
        (28, 20., f64::INFINITY),
        (28, 20., -1.),
        (28, -0., 0.),
        (28, 0., -0.),
        (28, -10., 10000.),
        (28, 115., 10000.),
    ] {
        let ok = unsafe {
            scroll_input::<0>(&mut s, Some(dispatch_shown), id, &first, offset, max, false)
        };
        println!(
            "AIM scroll {id} {} {} {ok}",
            offset.to_bits(),
            max.to_bits()
        );
    }
    let data = b"a\xc3\xa9";
    for (start, len) in [
        (0, 0),
        (0, 3),
        (1, 2),
        (1, 1),
        (2, 1),
        (3, 0),
        (3, 1),
        (4, 0),
        (u32::MAX, 1),
        (0, u32::MAX),
    ] {
        let row = scene::NaturalImageSize {
            session: 29,
            revision: 1,
            node: 1,
            generation: 1,
            width: 16.,
            height: 48.,
            source_offset: start,
            source_count: len,
        };
        assert!(!unsafe { sizes(&mut s, &row, 1, data.as_ptr(), data.len()) });
        let error = s.base.image_error();
        assert!(
            error.starts_with("image size WrongSession;")
                || error.starts_with("image size source is outside"),
            "{error}"
        );
        println!(
            "AIM size {start} {len} {}",
            error.starts_with("image size WrongSession;")
        );
    }
    for i in 0..18 {
        let event = Event::Press { node: remove.node };
        let mut queued = false;
        let ok = s.post_shown::<false>(shown, remove, event, &mut queued);
        println!("AIM queue {i} {ok} {queued} {}", s.pending.len());
        if !ok {
            break;
        }
    }
    for (id, node, gen, kind, phase) in [
        (28, 7, 4, 4, 0),
        (28, 7, 4, 4, 1),
        (28, 7, 4, 4, 2),
        (28, 7, 4, 4, 3),
        (28, 7, 4, 1, 1),
        (28, 7, 4, 1, 3),
        (29, 7, 4, 4, 3),
        (28, 6, 4, 4, 3),
        (28, 7, 3, 4, 3),
        (28, 7, 4, 8, 3),
    ] {
        let record = exact_core_scene::Observation::new(
            id,
            h.revision,
            h.generation,
            node,
            gen,
            1,
            kind,
            phase,
        );
        s.pending.push_back(Pending::Engine(Event::Observed {
            record,
            value: vec![],
        }));
        let seen = s.field_edit_queued(Target::new(0, 7, 4));
        s.pending.pop_back();
        println!("AIM edit {id} {node} {gen} {kind} {phase} {seen}");
    }
}
