// Compiled inside a disposable copy of the native field fixture in each arm.
#[test]
fn audit_image_entries() {
    use exact_core_scene::{MeasureParagraph, MeasureRun, NativeEvent};
    unsafe extern "C" fn measure(_: *const u8, _: usize, size: f32, _: f32, out: *mut Metrics) {
        *out = Metrics::new(size, size, size);
    }
    unsafe extern "C" fn styled(
        _: *const MeasureRun,
        _: usize,
        _: *const MeasureParagraph,
        _: *const u8,
        _: usize,
        _: f32,
        out: *mut Metrics,
    ) {
        *out = Metrics::new(12., 12., 12.);
    }
    extern "C" {
        fn exact_images_clock_shown_acknowledge_dialogs(
            raw: *mut c_void,
            ack: *const Acknowledgement,
            context: *mut c_void,
            receive: extern "C" fn(*mut c_void, u32, bool),
        ) -> bool;
        fn exact_images_clock_shown_set_presented_dialogs(
            raw: *mut c_void,
            nodes: *const u32,
            count: usize,
        );
    }
    extern "C" fn received(context: *mut c_void, node: u32, modal: bool) {
        unsafe { (*context.cast::<Vec<(u32, bool)>>()).push((node, modal)) }
    }

    // Cross the private queue boundary under both the stock VecDeque
    // and the generated owner. Preserve payload bits in the transcript.
    {
        let (mut s, _, target, shown) = field(SOURCE);
        let mut events = vec![
            Event::Press { node: u32::MAX },
            Event::Back,
            Event::Text {
                node: 4,
                text: "needle😀\0".into(),
            },
            Event::DismissModal {
                modal_root_visit: u64::MAX,
            },
            Event::Clock { by_ms: None },
            Event::Submit { target },
            Event::Observed {
                record: Observation {
                    session: 12,
                    revision: 7,
                    generation: 9,
                    node: 8,
                    node_generation: 6,
                    interaction: 12,
                    kind: 3,
                    phase: 2,
                    value_offset: 1,
                    value_count: 2,
                },
                value: vec![0, 255, 19],
            },
            Event::Shown {
                revision: 9,
                generation: 18,
                input: Box::new(Event::Shown {
                    revision: 11,
                    generation: 16,
                    input: Box::new(Event::Text {
                        node: 3,
                        text: "inside".into(),
                    }),
                }),
            },
        ];
        for tag in 0..40 {
            events.push(Event::Native {
                target,
                kind: NativeEvent::of(tag).unwrap(),
                request: u64::MAX - u64::from(tag),
                value: format!("hello{tag}"),
            });
        }
        for bits in [
            0,
            1,
            0x8000000000000000,
            0x7ff0000000000000,
            0xfff0000000000000,
            0x7ff8000000000022,
        ] {
            let v = f64::from_bits(bits);
            events.push(Event::Clock { by_ms: Some(v) });
            for motion in [
                ScrollMotion::Start,
                ScrollMotion::End,
                ScrollMotion::By(v),
                ScrollMotion::Offset(v),
            ] {
                events.push(Event::Scroll {
                    node: 1,
                    motion,
                    position: Some(ScrollPosition {
                        offset: v,
                        maximum: v,
                    }),
                });
            }
        }
        fn bits(v: f64) -> u64 {
            if v.is_nan() {
                f64::NAN.to_bits()
            } else {
                v.to_bits()
            }
        }
        fn show(e: &Event) -> String {
            match e {
                Event::Clock { by_ms: Some(v) } => format!("clock {:x}", bits(*v)),
                Event::Scroll {
                    node,
                    motion,
                    position: Some(p),
                } => {
                    let m = match motion {
                        ScrollMotion::By(v) => format!("by {:x}", bits(*v)),
                        ScrollMotion::Offset(v) => format!("to {:x}", bits(*v)),
                        x => format!("{x:?}"),
                    };
                    format!("{node} {m} {:x} {:x}", bits(p.offset), bits(p.maximum))
                }
                x => format!("{x:?}"),
            }
        }
        fn describe(p: &Pending, issued: ShownIdentity, t: Target) -> String {
            match p {
                Pending::Engine(e) => format!("engine {}", show(e)),
                Pending::Shown(id, dest, e, secure) => format!(
                    "shown {} {} {secure} {}",
                    *id == issued,
                    *dest == t,
                    show(e)
                ),
            }
        }
        assert!(s.pending.is_empty());
        for (i, event) in events.into_iter().enumerate() {
            let v = if i % 2 == 0 {
                Pending::Engine(event)
            } else {
                Pending::Shown(shown, target, event, i % 3 == 0)
            };
            s.pending.push_back(v);
        }
        while !s.pending.is_empty() {
            let head = s.pending.front().unwrap();
            println!("OBS queued {}", describe(&head, shown, target));
            s.pending.pop_front();
        }
    }

    // Engine input pending before dispatch precedes anything the
    // callback posts. Observe the payload after the actual restoration.
    {
        fn dispatch(
            _: &ImageScene,
            engine: &mut CoreEngine,
            _: ShownIdentity,
            _: Target,
            _: Event,
            _: bool,
        ) -> Verdict {
            assert_eq!(engine.posted_len(), 0);
            engine.restore_posted_events(vec![Event::Back]);
            Verdict::Accepted
        }
        let (mut s, _, t, shown) = field(SOURCE);
        s.pending.push_back(Pending::Shown(
            shown,
            t,
            Event::Press { node: t.node },
            false,
        ));
        s.base.engine().unwrap().engine.restore_posted_events(vec![
            Event::Text {
                node: t.node,
                text: "needle-parked😀".into(),
            },
            Event::Press { node: t.node },
        ]);
        let turn = s.run_next::<0>(Some(dispatch));
        let events = s.base.engine().unwrap().engine.take_posted_events();
        println!("OBS parked {turn:?} {events:?}");
    }

    for actual in [None, Some(2), Some(3), Some(4), Some(5)] {
        println!("OBS live {actual:?} {}", audit_live(actual, 3));
    }
    for bytes in [&[255u8][..], &[0xf0, 0x90], b"a\xe2(", "a😀".as_bytes()] {
        let answer = unsafe { crate::read(bytes.as_ptr(), bytes.len()) };
        println!("OBS read {bytes:?} {answer:?}");
    }
    for len in [0, 1] {
        let answer = unsafe { crate::read(std::ptr::null(), len) };
        println!("OBS null {len} {answer:?}");
    }
    for (kind, value) in [
        (NativeEvent::Key, "x\nKeyX\nfalse\nfalse"),
        (NativeEvent::HoverEnter, ""),
    ] {
        let (mut s, _, t, shown) = field(SOURCE);
        let engine = &mut s.base.engine().unwrap().engine;
        engine.install_key_receiver();
        engine.install_hover_receiver();
        let mut queued = false;
        let raw = (&mut s as *mut FieldSession).cast();
        let ok = unsafe {
            selected::exact_images_native(
                raw,
                &t,
                &shown,
                kind as u32,
                0,
                value.as_ptr(),
                value.len(),
                &mut queued,
            )
        };
        println!(
            "OBS native {} {ok} {queued} {}",
            kind as u32,
            s.pending.len()
        );
    }
    for tag in 0..5 {
        let (mut s, _, mut t, shown) = field(SOURCE);
        let raw = (&mut s as *mut FieldSession).cast();
        let mut queued = true;
        if tag == 4 {
            t.generation += 1;
        }
        unsafe {
            let bytes: &[u8] = if tag == 3 { &[255] } else { b"hello" };
            let ok = if tag == 0 {
                exact_images_clock_shown_submit(raw, &t, &shown, &mut queued)
            } else {
                exact_images_clock_shown_text_with_capture(
                    raw,
                    &t,
                    &shown,
                    bytes.as_ptr(),
                    bytes.len(),
                    tag == 2,
                    &mut queued,
                )
            };
            if tag == 3 {
                println!("OBS field-error {:?}", s.base.image_error());
            }
            let pending = exact_images_clock_shown_field_edit_queued(raw, t.node, t.generation);
            let stale = exact_images_clock_shown_field_edit_queued(raw, t.node, t.generation + 1);
            let secure = matches!(s.pending.front(), Some(Pending::Shown(_, _, _, true)));
            println!(
                "OBS field {tag} {ok} {queued} {pending} {stale} {secure} {}",
                s.pending.len()
            );
        }
    }
    let plan = contract::compile(SOURCE).unwrap().encode();
    let mut n = 0;
    macro_rules! probe {
        ($factory:path,$cb:expr) => {{
            let links = exact_apple_session::links::Registry::core().into_raw();
            let raw = $factory(plan.as_ptr(), plan.len(), 7, 390., 844., 17., $cb, links);
            assert!(!raw.is_null());
            let rev = match n % 4 {
                0 => selected::exact_images_take(raw),
                1 => selected::exact_images_take_accessible(raw),
                2 => selected::exact_images_take_paired(raw),
                _ => selected::exact_images_take_accessible_paired(raw),
            };
            assert!(!rev.is_null());
            if n == 0 {
                // Compare within each process. The address of an empty
                // array is still part of the borrowed row contract.
                let frame = &*rev.cast::<Revision>();
                let header = std::ptr::eq(revision::exact_revision_header(rev), &frame.header);
                let mut matches = 0usize;
                let mut total = 0usize;
                for ordinal in (0..=Array::Replaces as u32 + 1).chain([u32::MAX]) {
                    let mut count = usize::MAX;
                    let rows = revision::exact_revision_rows(rev, ordinal, &mut count);
                    let want = Array::of(ordinal).map_or((ptr::null(), 0), |a| frame.array(a));
                    matches += usize::from((rows.cast::<u8>(), count) == want);
                    total += 1;
                }
                println!("OBS revision {header} {matches} {total}");
            }
            let h = (*rev.cast::<Revision>()).header;
            let ack = Acknowledgement::new(h.session, h.revision, h.generation);
            let consumer = snapshot::exact_snapshot_create();
            assert!(snapshot::exact_snapshot_apply(consumer, rev));
            let mut size = 0;
            let mut seen = Vec::new();
            for node in &(*rev.cast::<Revision>()).nodes {
                let data = exact_images_snapshot_source(consumer, node.node, &mut size);
                if size > 0 {
                    seen.push(slice::from_raw_parts(data, size).to_vec());
                }
            }
            snapshot::exact_snapshot_free(consumer);
            let mut delivered = Vec::<(u32, bool)>::new();
            let ok = if (4..8).contains(&n) {
                let ok = exact_images_clock_shown_acknowledge_dialogs(
                    raw,
                    &ack,
                    (&mut delivered as *mut Vec<_>).cast(),
                    received,
                );
                exact_images_clock_shown_set_presented_dialogs(raw, ptr::null(), 0);
                ok
            } else if n % 2 == 0 {
                selected::exact_images_refuse(raw, &ack)
            } else {
                selected::exact_images_acknowledge(raw, &ack)
            };
            println!("OBS create {n} {ok} {} {seen:?} {delivered:?}", h.revision);
            revision::exact_revision_release(rev);
            selected::exact_images_free(raw);
            n += 1;
        }};
    }
    unsafe {
        probe!(selected::exact_images_create, Some(measure));
        probe!(selected::exact_images_create_inputs, Some(measure));
        probe!(selected::exact_images_create_styled, styled);
        probe!(selected::exact_images_create_styled_inputs, styled);
        probe!(selected::create_dialogs, Some(measure));
        probe!(selected::create_inputs_dialogs, Some(measure));
        probe!(selected::create_styled_dialogs, styled);
        probe!(selected::create_styled_inputs_dialogs, styled);
        probe!(back_guards::create, Some(measure));
        probe!(back_guards::create_inputs, Some(measure));
        probe!(back_guards::create_styled, styled);
        probe!(back_guards::create_styled_inputs, styled);
    }
    assert_eq!(n, 12);

    for visible_change in [false, true] {
        let source = r#"component App
  state label = 0
  action ask
    showModal("dlg")
  view
    column width=390 height=400
      image "symbol:star"
      text `count ${label}`
      button "Open" press=ask testId="ask"
      dialog id="dlg" width=240 height=120 testId="modal"
        text "Modal"
"#;
        let program = if visible_change {
            source.replace("  action ask", "  action ask\n    label = label + 1")
        } else {
            source.to_owned()
        };
        let dialog = contract::compile(&program).unwrap().encode();
        unsafe {
            let links = exact_apple_session::links::Registry::core().into_raw();
            let raw = selected::create_inputs_dialogs(
                dialog.as_ptr(),
                dialog.len(),
                7,
                390.,
                844.,
                17.,
                Some(measure),
                links,
            );
            assert!(!raw.is_null());
            let mut delivered = Vec::<(u32, bool)>::new();
            let context = (&mut delivered as *mut Vec<_>).cast();
            let publish = || {
                let r = selected::exact_images_take(raw);
                if r.is_null() {
                    return None;
                }
                let h = (*r.cast::<Revision>()).header;
                let ack = Acknowledgement::new(h.session, h.revision, h.generation);
                assert!(exact_images_clock_shown_acknowledge_dialogs(
                    raw, &ack, context, received
                ));
                revision::exact_revision_release(r);
                Some(ack)
            };
            let first = publish().expect("initial dialog publication");
            assert!(delivered.is_empty());
            let shown = Box::from_raw(selected::exact_images_shown_identity(raw));
            let find = |name: &str| {
                let s = &mut *raw.cast::<FieldSession>();
                let answer = s
                    .base
                    .engine()
                    .unwrap()
                    .sync(Question::Find {
                        test_id: name.into(),
                    })
                    .unwrap();
                let Answered::Node(Some(node)) = answer else {
                    panic!("missing {name}")
                };
                Target::new(
                    first.revision,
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
            let button = find("ask");
            let mut queued = false;
            assert!(selected::exact_images_press(raw, &button, &*shown, &mut queued) && queued);
            assert!(selected::exact_images_run(raw));
            let Some(second) = publish() else {
                assert!(!visible_change, "visible change needs a publication");
                assert!(delivered.is_empty());
                println!("OBS modal {visible_change} no-publication");
                selected::exact_images_free(raw);
                continue;
            };
            assert_eq!(delivered, vec![(find("modal").node, true)]);
            let open = [delivered[0].0];
            exact_images_clock_shown_set_presented_dialogs(raw, open.as_ptr(), open.len());
            let repeated =
                exact_images_clock_shown_acknowledge_dialogs(raw, &second, context, received);
            println!("OBS modal {visible_change} {repeated} {delivered:?}");
            selected::exact_images_free(raw);
        }
    }

    // An invalid tail in a later window must not publish the legal prefix.
    for n in [0, 65_535, 65_536, 65_537] {
        for reject in [false, true] {
            let commands = (0..n)
                .map(|i| DialogCommand {
                    target: i,
                    action: if reject && i + 1 == n {
                        DialogAction::Show
                    } else if i % 2 == 0 {
                        DialogAction::ShowModal
                    } else {
                        DialogAction::Close
                    },
                })
                .collect();
            let mut delivered = Vec::<(u32, bool)>::new();
            let result = audit_deliver(commands, (&mut delivered as *mut Vec<_>).cast(), received);
            let ordered = delivered
                .iter()
                .enumerate()
                .all(|(i, v)| *v == (i as u32, i % 2 == 0));
            println!(
                "OBS dialogs {n} {reject} {result:?} {} {ordered}",
                delivered.len()
            );
        }
        let (mut s, _, t, _) = field(SOURCE);
        let sizes: Vec<_> = (0..n)
            .map(|i| ImageSize {
                session: if i + 1 == n { 8 } else { 7 },
                revision: t.revision,
                generation: t.generation,
                node: t.node,
                source: "a".into(),
                width: 1.,
                height: 1.,
            })
            .collect();
        let engine = &mut s.base.engine().unwrap().engine;
        let answer = s.images.sizes::<0>(engine, &sizes);
        println!(
            "OBS sizes {n} {answer:?} {:?}",
            s.images.applied_size(t.node)
        );
    }
}
