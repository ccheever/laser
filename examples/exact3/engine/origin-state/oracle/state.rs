use exact_origin_state::*;
use exact_plan::{
    builder::PlanBuilder,
    collection::{Declaration, Operation, WriteSite, SERVED},
    *,
};

fn word(n: impl TryInto<u32>) -> u32 {
    n.try_into().ok().expect("bounded trace value")
}
fn head(seq: u64) -> Head {
    Head { seq, last_op: None }
}
fn row(k: &str, title: &str) -> Value {
    Value::record(vec![Value::str(k), Value::str(title)])
}
fn why() -> PortRefusal {
    PortRefusal {
        code: "busy",
        message: "later".into(),
        reason: "Busy".into(),
    }
}
fn value(v: &Value) -> u32 {
    match v {
        Value::Bool(x) => 1 + *x as u32,
        Value::Option(None) => 3,
        Value::Option(Some(_)) => 4,
        Value::List(items) => items.iter().fold(5, |h, r| {
            let Value::Record(f) = r else { panic!() };
            f.iter().fold(h, |h, v| {
                v.as_str()
                    .unwrap()
                    .bytes()
                    .fold(h, |n, b| n.wrapping_mul(31).wrapping_add(b as u32))
            })
        }),
        _ => panic!(),
    }
}
fn writes(ws: &[(SlotsId, Value)]) -> u32 {
    ws.iter().fold(0u32, |h, (s, v)| {
        h.wrapping_mul(37)
            .wrapping_add(s.0)
            .wrapping_mul(31)
            .wrapping_add(value(v))
    })
}
fn work(ws: Vec<OriginWork>) -> u32 {
    ws.into_iter().fold(0u32, |h, w| {
        h * 10000
            + match w {
                OriginWork::Open => 1,
                OriginWork::Edit {
                    op,
                    expected,
                    points,
                } => 2 + word(op.counter) * 100 + word(expected.seq) * 10 + word(points.len()),
                OriginWork::Read { read, limit } => 3 + word(read) * 100 + word(limit),
            }
    })
}
fn send(s: &mut OriginState, a: OriginAnswer) {
    s.fits(&a).unwrap();
    s.apply_answer_pure(a, true);
}

fn deep_row(d: usize, leaf: u32, list: bool) -> Value {
    let mut v = Value::Number(leaf as f64);
    for _ in 0..d {
        v = if list {
            Value::list(vec![Value::Number(1.), v])
        } else {
            Value::some(v)
        };
    }
    Value::record(vec![Value::str("k"), v])
}

fn audit_edges() {
    // Direct application is public too. A missing key never reuses a row.
    for key in [Value::Bool(true), Value::Unit, Value::some(Value::str("k"))] {
        fixture(0, |_, _, mut s| {
            send(&mut s, OriginAnswer::Opened(Ok(head(0))));
            for read in 1..=2 {
                if read == 2 {
                    s.force_demand_read();
                }
                let row = Value::record(vec![key.clone(), Value::Number(1.)]);
                let answer = OriginAnswer::Window {
                    read,
                    rows: Ok((head(0), vec![row])),
                };
                assert!(s.fits(&answer).is_err());
                s.apply_answer_pure(answer, true);
            }
            let c = s.counts();
            assert_eq!((c.entering, c.changed, c.leaving), (2, 0, 0));
        });
    }
    fixture(0, |_, _, mut s| {
        assert_eq!(s.window_slot(), SlotsId(0));
        s.owe(vec![]);
        s.owe(vec![
            (SlotsId(8), Value::Number(10.)),
            (SlotsId(8), Value::Number(11.)),
        ]);
        let owed = s.begin_publish();
        assert!(matches!(
            owed.as_slice(),
            [(SlotsId(8), Value::Number(11.))]
        ));
        assert!(s.projection_reads_ref::<String>().is_none());
        s.set_projection_reads(Some(Box::new(4u32)));
        assert_eq!(s.projection_reads_ref::<u32>(), Some(&4));
        assert_eq!(s.take_projection_reads::<u32>().as_deref(), Some(&4));
        assert!(s.take_projection_reads::<u32>().is_none());
        s.set_projection_reads(Some(Box::new(5u32)));
        assert!(s.take_projection_reads::<u64>().is_none());
        assert!(s.projection_reads_ref::<u32>().is_none());
        s.set_reply_status(Some(Box::new(6u32)));
        assert_eq!(s.reply_status_ref::<u32>(), Some(&6));
        assert!(s.reply_status_ref::<u64>().is_none());
        s.set_reply_status::<u32>(None);
        assert!(s.reply_status_ref::<u32>().is_none());
    });
    for d in [1, 254, 255, 256, 257, 400] {
        for page in [false, true] {
            for leaf in [42, 43] {
                for list in [true, false] {
                    check_depth(d, page, leaf, list);
                }
            }
        }
    }
    for (height, limit) in [(6095.999, 255), (6096., 255), (6096.001, 256), (6144., 256)] {
        fixture(0, |_, _, mut s| {
            s.set_viewport(height);
            assert_eq!(s.limit(), limit);
            send(&mut s, OriginAnswer::Opened(Ok(head(0))));
            assert!(
                matches!(s.take_work().last(),Some(OriginWork::Read{read:1,limit:l}) if *l==limit)
            );
        });
    }
    for base in [u32::MAX as u64, u64::MAX - 1, u64::MAX] {
        fixture(0, |plan, action, mut s| {
            let op = Op {
                epoch: 1,
                counter: 1,
            };
            let start = Head {
                seq: base,
                last_op: Some(Op {
                    epoch: 2,
                    counter: 7,
                }),
            };
            send(&mut s, OriginAnswer::Opened(Ok(start)));
            send(
                &mut s,
                OriginAnswer::Window {
                    read: 1,
                    rows: Ok((start, vec![row("k", "A")])),
                },
            );
            let w = s.begin_publish();
            s.conclude_publish(w, true, true);
            s.capture_with::<false, _>(
                plan,
                action,
                10,
                &vec![Value::Bool(false); 6],
                |_, hook| {
                    hook(0, &[], true, &mut |_, _, _| {
                        Ok(Value::record(vec![Value::str("a")]))
                    })?;
                    Ok(())
                },
                |_, fix| fix,
            )
            .unwrap();
            s.concluded(false);
            s.turn_ended_pure(plan, true, true, &mut vec![]);
            let a = OriginAnswer::Committed {
                op,
                head: Head {
                    seq: base.wrapping_add(1),
                    last_op: Some(op),
                },
            };
            if base == u64::MAX {
                assert_eq!(
                    s.fits(&a),
                    Err("the committed head does not follow the settled head")
                );
                assert_eq!(s.head().unwrap().seq, base);
            } else {
                send(&mut s, a);
                assert_eq!(s.head().unwrap().seq, base + 1);
            }
        });
    }
}
fn fixture(mode: u32, run: impl FnOnce(&Plan, ActionsId, OriginState)) {
    let mut b = PlanBuilder::new(0, 0);
    let text = b.primitive(TypeKind::String);
    let shape = b.record("Note", &[("id", text), ("title", text)]);
    let argument = b.constant(&Value::Unit);
    let action = b.action("add", &[], &[], argument);
    let plan = b.plan();
    let served = mode == 1 || mode == 2;
    let decl = Declaration {
        name: "notes".into(),
        shape,
        key: FieldsId(0),
        authority: if served { SERVED } else { 0 },
        order: if mode == 2 { vec![1] } else { vec![] },
        region: RegionsId(0),
        pitch: 48.,
        pending: SlotsId(1),
        current: SlotsId(2),
        failure: SlotsId(3),
        entities: vec![],
        served: None,
        sites: vec![WriteSite {
            action,
            statement_offset: 7,
            operation: Operation::Add,
            argument,
            pending: Some(SlotsId(4)),
            result: Some(SlotsId(5)),
        }],
    };
    let draws = Draws::Replay(
        (1..=12)
            .map(|turn| RecordedDraw {
                turn,
                site: if mode == 4 { 2 } else { 0 },
                bytes: vec![turn as u8; if mode == 5 { 15 } else { 16 }],
            })
            .collect(),
    );
    let mut s = OriginState::new(decl, SlotsId(0), 0, Default::default(), 384., 1, draws);
    if served {
        s.set_page_links(Some(&PageLinks::PAGED));
    }
    if mode == 2 {
        s.set_window_links(Some(&WindowLinks::EXTENDED));
    }
    s.set_limit(2);
    run(plan, action, s);
}
fn trace(mode: u32, events: &[u32]) {
    fixture(mode, |plan, action, mut s| {
        println!("start {mode}");
        let mut offered = vec![];
        for &event in events {
            let mut status = 0;
            let mut payload = 0;
            let mut journal = vec![];
            let op = Op {
                epoch: 1,
                counter: 1,
            };
            let answer = match event {
                1 => Some(OriginAnswer::Opened(Ok(head(0)))),
                2 => Some(OriginAnswer::Window {
                    read: 1,
                    rows: Ok((head(0), vec![row("b", "B")])),
                }),
                3 => Some(OriginAnswer::Window {
                    read: 1,
                    rows: Ok((head(0), vec![row("b", "B"), row("b", "B")])),
                }),
                4 => Some(OriginAnswer::Sourced),
                5 | 6 | 7 | 8 => Some(OriginAnswer::Paged {
                    head: head(match event {
                        5 => 1,
                        6 => 2,
                        7 => 2,
                        _ => 5,
                    }),
                    more: event != 8,
                    rows: match event {
                        5 => vec![row("a", "A"), row("b", "X")],
                        6 => vec![row("z", "Z")],
                        _ => vec![row("b", "B")],
                    },
                }),
                9 => Some(OriginAnswer::Window {
                    read: 2,
                    rows: Err(why()),
                }),
                10 => Some(OriginAnswer::Window {
                    read: 3,
                    rows: Ok((head(5), vec![row("a", "A")])),
                }),
                11 => Some(OriginAnswer::Refused { op, why: why() }),
                12 => Some(OriginAnswer::Reconcile { op }),
                13 => Some(OriginAnswer::Committed {
                    op,
                    head: Head {
                        seq: 1,
                        last_op: Some(op),
                    },
                }),
                14 => Some(OriginAnswer::Window {
                    read: 2,
                    rows: Ok((head(0), vec![])),
                }),
                15 => Some(OriginAnswer::Served(Err(why()))),
                16 => Some(OriginAnswer::Served(Ok(head(1)))),
                _ => None,
            };
            if let Some(answer) = answer {
                match s.fits(&answer) {
                    Ok(()) => {
                        let (due, line, what) = s.apply_answer_pure(answer, true);
                        status = due as u32;
                        payload = word(what.len()) + line.map_or(0, |x| word(x.len()))
                    }
                    Err(e) => status = 100 + word(e.len()),
                }
            } else {
                match event {
                    20 => {
                        offered = s.begin_publish();
                        payload = writes(&offered);
                    }
                    21 | 22 => {
                        payload = writes(&s.conclude_publish(
                            std::mem::take(&mut offered),
                            event == 21,
                            true,
                        ));
                    }
                    23 => status = s.take_owed_read() as u32,
                    24 => s.force_demand_read(),
                    25 => status = s.clear_refused_publication() as u32,
                    26 => status = s.set_viewport(385.) as u32,
                    30 => {
                        let slots = vec![Value::Bool(false); 6];
                        let result = s.capture_with::<false, _>(
                            plan,
                            action,
                            10,
                            &slots,
                            |_, hook| {
                                hook(0, &[], true, &mut |_, _, _| {
                                    Ok(Value::record(vec![Value::str("a")]))
                                })?;
                                Ok(())
                            },
                            |_, fix| fix,
                        );
                        match result {
                            Ok(ws) => payload = writes(&ws),
                            Err(e) => status = 100 + word(e.len()),
                        }
                    }
                    31 | 32 => s.concluded(event == 32),
                    33 | 34 => {
                        status = s.turn_ended_pure(plan, event == 33, true, &mut journal) as u32
                    }
                    35 => {
                        status = s
                            .finish_replay()
                            .err()
                            .map_or(0, |x| word(x.capability().len()))
                    }
                    _ => panic!(),
                }
            }
            let c = s.counts();
            let state = [
                event,
                status,
                payload,
                work(s.take_work()),
                s.head().map_or(999, |h| word(h.seq)),
                word(s.waiting()),
                word(s.rollbacks_owed()),
                word(s.unconfirmed()),
                word(s.unshown_refusals()),
                s.has_owed() as u32,
                s.ask_is_out() as u32,
                word(s.limit()),
                s.live_read().map_or(0, |r| word(r.0)),
                word(s.draws().len()),
            ];
            let count = [
                c.edits,
                c.head_uses,
                c.reads,
                c.read_rows,
                c.entering,
                c.changed,
                c.leaving,
                c.captures,
                c.add_result_values,
                c.stamp_floor_reads,
                c.stamped_points,
                c.probes,
                c.shifts,
                c.diffed,
                c.copied,
                c.validated,
                c.updates,
                c.publications,
            ];
            println!(
                "{}",
                state
                    .iter()
                    .copied()
                    .chain(count.map(|n| word(n)))
                    .map(|n| n.to_string())
                    .collect::<Vec<_>>()
                    .join(" ")
            );
        }
    });
}
fn check_panic(want: &str, f: impl FnOnce()) {
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let err = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
    std::panic::set_hook(prev);
    let err = err.expect_err("the invalid input must panic");
    let msg = err
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| err.downcast_ref::<&str>().copied())
        .unwrap();
    assert!(msg.contains(want), "{msg}");
}
fn stamped_capture(floor: f64) {
    let mut b = PlanBuilder::new(0, 0);
    let text = b.primitive(TypeKind::String);
    let num = b.primitive(TypeKind::Number);
    let shape = b.record("Note", &[("id", text), ("updatedAt", num)]);
    let argument = b.constant(&Value::Unit);
    let action = b.action("put", &[], &[], argument);
    let plan = b.plan();
    let decl = Declaration {
        name: "notes".into(),
        shape,
        key: FieldsId(0),
        authority: 0,
        order: vec![1, 0, 0, 0, 1],
        region: RegionsId(0),
        pitch: 48.,
        pending: SlotsId(1),
        current: SlotsId(2),
        failure: SlotsId(3),
        entities: vec![],
        served: None,
        sites: vec![WriteSite {
            action,
            statement_offset: 7,
            operation: Operation::Put,
            argument,
            pending: Some(SlotsId(4)),
            result: Some(SlotsId(5)),
        }],
    };
    let mut s = OriginState::new(
        decl,
        SlotsId(0),
        0,
        Default::default(),
        384.,
        1,
        Draws::Replay(Default::default()),
    )
    .with_projected_order(Some((1, true, &ProjectedOrderLinks::PROJECTED)));
    let op = Op {
        epoch: 1,
        counter: 1,
    };
    for a in [
        OriginAnswer::Committed { op, head: head(1) },
        OriginAnswer::Refused { op, why: why() },
        OriginAnswer::Paged {
            head: head(0),
            more: false,
            rows: vec![],
        },
    ] {
        check_panic("fits", || {
            s.apply_answer_pure(a, true);
        });
    }
    assert_eq!(s.declaration().name, "notes");
    assert_eq!(s.markers(action).unwrap(), &[7]);
    assert!(s.markers(ActionsId(999)).is_none());
    let note = |id: &str, n: f64| Value::record(vec![Value::str(id), Value::Number(n)]);
    for at in [0, 1, usize::MAX] {
        check_panic("index out of bounds", || {
            let _ = s.capture_with::<true, _>(
                plan,
                action,
                10,
                &[],
                |_, hook| {
                    hook(at, &[], false, &mut |_, _, _| Ok(note("a", 0.)))?;
                    Ok(())
                },
                |_, fix| fix,
            );
        });
    }
    let bad = s.capture_with::<true, _>(
        plan,
        action,
        10,
        &[],
        |_, hook| {
            hook(0, &[], false, &mut |_, _, _| Ok(Value::Unit))?;
            Ok(())
        },
        |_, fix| fix,
    );
    assert!(bad.is_err());
    for a in [
        OriginAnswer::Opened(Ok(head(0))),
        OriginAnswer::Window {
            read: 1,
            rows: Ok((head(0), vec![note("a", floor)])),
        },
    ] {
        s.fits(&a).unwrap();
        s.apply_answer_pure(a, true);
    }
    let writes = s.begin_publish();
    s.conclude_publish(writes, true, true);
    for (i, key) in ["b", "c", "d"].into_iter().enumerate() {
        let w = s
            .capture_with::<true, _>(
                plan,
                action,
                10,
                &vec![Value::Bool(false); 6],
                |_, hook| {
                    hook(0, &[], false, &mut |_, _, _| Ok(note(key, 0.)))?;
                    Ok(())
                },
                |_, fix| fix,
            )
            .unwrap();
        let Value::List(items) = &w.iter().find(|x| x.0 == SlotsId(0)).unwrap().1 else {
            panic!()
        };
        let Value::Record(first) = &items[0] else {
            panic!()
        };
        let Value::Number(stamp) = first[1] else {
            panic!()
        };
        assert_eq!(stamp.to_bits(), floor.abs().to_bits() + 1 + i as u64);
        if i == 0 {
            s.concluded(false);
        }
    }
    assert_eq!(s.counts().stamp_floor_reads, 3);
    assert_eq!(s.counts().stamped_points, 3);
}
pub fn all() {
    audit_edges();
    for floor in [1., 0., -0.] {
        stamped_capture(floor);
    }
    trace(
        0,
        &[
            35, 1, 1, 3, 2, 20, 22, 25, 20, 21, 30, 32, 33, 30, 31, 34, 20, 21, 30, 31, 33, 30, 31,
            33, 11, 20, 22, 25, 20, 21, 26,
        ],
    );
    trace(0, &[1, 2, 20, 21, 30, 31, 33, 12, 13, 20, 21]);
    trace(0, &[1, 2, 20, 21, 30, 31, 33, 13, 14, 24, 24, 23]);
    for mode in [1, 2] {
        trace(
            mode,
            &[
                1, 3, 2, 20, 21, 4, 5, 20, 21, 4, 6, 4, 7, 4, 8, 20, 21, 9, 20, 22, 23, 23, 10, 20,
                21,
            ],
        );
        trace(mode, &[1, 2, 20, 21, 4, 15, 20, 22, 25, 20, 21]);
        trace(mode, &[1, 2, 20, 21, 4, 16, 20, 21]);
    }
    for mode in [4, 5] {
        trace(mode, &[35, 30, 30, 35]);
    }
    trace(0, &[30, 31, 33, 30, 31, 34, 20, 21]);
}
fn growth(n: usize) {
    fixture(0, |_, _, mut s| {
        s.set_limit(256);
        send(&mut s, OriginAnswer::Opened(Ok(head(0))));
        for round in 1..=n {
            if round != 1 {
                s.force_demand_read();
            }
            let read = u64::try_from(round).unwrap();
            assert!(
                matches!(s.take_work().last(),Some(OriginWork::Read{read:r,limit:256}) if *r==read)
            );
            let title = format!("{round:01000}");
            let rows = (0..256).map(|i| row(&format!("{i:03}"), &title)).collect();
            send(
                &mut s,
                OriginAnswer::Window {
                    read,
                    rows: Ok((head(0), rows)),
                },
            );
            let w = s.begin_publish();
            let Value::List(items) = &w.iter().find(|x| x.0 == SlotsId(0)).unwrap().1 else {
                panic!()
            };
            assert_eq!(items.len(), 256);
            let Value::Record(r) = &items[255] else {
                panic!()
            };
            assert_eq!(r[1].as_str(), Some(title.as_str()));
            s.conclude_publish(w, true, true);
            let counts = s.counts();
            assert_eq!(counts.changed, 256 * (round - 1));
            if [10, 100, 400].contains(&round) {
                println!(
                    "{round} {} {} {} {}",
                    counts.reads, counts.changed, counts.diffed, counts.copied
                );
            }
        }
    })
}
fn check_depth(d: usize, page: bool, leaf: u32, list: bool) {
    fixture(u32::from(page), |_, _, mut s| {
        send(&mut s, OriginAnswer::Opened(Ok(head(0))));
        send(
            &mut s,
            OriginAnswer::Window {
                read: 1,
                rows: Ok((head(0), vec![deep_row(d, 42, list)])),
            },
        );
        let w = s.begin_publish();
        s.conclude_publish(w, true, true);
        let rows = vec![deep_row(d, leaf, list)];
        if page {
            send(&mut s, OriginAnswer::Sourced);
            send(
                &mut s,
                OriginAnswer::Paged {
                    head: head(1),
                    more: false,
                    rows,
                },
            );
        } else {
            s.force_demand_read();
            send(
                &mut s,
                OriginAnswer::Window {
                    read: 2,
                    rows: Ok((head(0), rows)),
                },
            );
        }
        assert_eq!(
            s.counts().changed,
            usize::from(leaf != 42),
            "{d} {leaf} {page} {list}"
        );
        assert_eq!(s.counts().diffed, if page { 2 } else { 3 });
    });
}
// Reconstruct the second review's input families. Both sides execute this
// driver independently. Send valid open heads as well as rollover attempts.
fn edge_answer(s: &mut OriginState, a: OriginAnswer) {
    match s.fits(&a) {
        Err(why) => println!("refused {why}"),
        Ok(()) => {
            let result = s.apply_answer_pure(a, true);
            let c = s.counts();
            println!(
                "accepted {result:?} {:?} {} {} {} {} {} {} {}",
                s.head().map(|h| h.seq),
                c.entering,
                c.leaving,
                c.changed,
                c.diffed,
                c.copied,
                c.validated,
                c.probes
            );
        }
    }
}

fn edge_refresh(page: bool, start: u64, next: u64, rows: Vec<Value>) {
    fixture(1, |_, _, mut s| {
        s.set_limit(256);
        send(&mut s, OriginAnswer::Opened(Ok(head(start))));
        let answer = if page {
            send(
                &mut s,
                OriginAnswer::Window {
                    read: 1,
                    rows: Ok((head(start), vec![])),
                },
            );
            let w = s.begin_publish();
            s.conclude_publish(w, true, true);
            send(&mut s, OriginAnswer::Sourced);
            OriginAnswer::Paged {
                head: head(next),
                more: false,
                rows,
            }
        } else {
            OriginAnswer::Window {
                read: 1,
                rows: Ok((head(next), rows)),
            }
        };
        edge_answer(&mut s, answer);
    });
}

fn edge_session(rounds: u64, nested: bool) {
    fixture(0, |plan, action, mut s| {
        let start = Head {
            seq: u64::MAX - 1,
            last_op: Some(Op {
                epoch: 2,
                counter: 7,
            }),
        };
        s.set_limit(256);
        send(&mut s, OriginAnswer::Opened(Ok(start)));
        for read in 1..=rounds {
            if read > 1 {
                s.force_demand_read();
            }
            let _ = s.take_work();
            let rows = if nested {
                vec![deep_row(40, read as u32, true)]
            } else {
                (0..256)
                    .map(|i| row(&format!("{i:03}"), &read.to_string()))
                    .collect()
            };
            send(
                &mut s,
                OriginAnswer::Window {
                    read,
                    rows: Ok((start, rows)),
                },
            );
            let writes = s.begin_publish();
            s.conclude_publish(writes, true, true);
        }
        let c = s.counts();
        print!("{rounds} {} {} {} ", c.changed, c.diffed, c.copied);
        for counter in 1..=2 {
            s.capture_with::<false, _>(
                plan,
                action,
                10,
                &vec![Value::Bool(false); 6],
                |_, hook| {
                    hook(0, &[], true, &mut |_, _, _| {
                        Ok(Value::record(vec![Value::str(if counter == 1 {
                            "x"
                        } else {
                            "y"
                        })]))
                    })?;
                    Ok(())
                },
                |_, fix| fix,
            )
            .unwrap();
            s.concluded(false);
            s.turn_ended_pure(plan, true, true, &mut vec![]);
            let op = Op { epoch: 1, counter };
            let a = OriginAnswer::Committed {
                op,
                head: Head {
                    seq: if counter == 1 { u64::MAX } else { 0 },
                    last_op: Some(op),
                },
            };
            if counter == 1 {
                send(&mut s, a);
            } else {
                assert_eq!(
                    s.fits(&a),
                    Err("the committed head does not follow the settled head")
                );
                assert_eq!(s.head().unwrap().seq, u64::MAX);
                edge_answer(&mut s, a);
            }
        }
    });
}

fn review_edges() {
    for d in [600, 1500] {
        for page in [false, true] {
            for leaf in [42, 43] {
                for list in [true, false] {
                    check_depth(d, page, leaf, list);
                    println!("depth {d} {page} {leaf} {list}");
                }
            }
        }
    }
    let keys = |s: &[&str]| s.iter().map(|k| row(k, "T")).collect::<Vec<_>>();
    let many = |n| {
        (0..n)
            .map(|i| row(&format!("{i:03}"), "T"))
            .collect::<Vec<_>>()
    };
    for rows in [
        vec![],
        keys(&["a", "a"]),
        keys(&["b", "a"]),
        keys(&["", "\0"]),
        keys(&["\0", ""]),
        keys(&["\u{7f}", "\u{80}", "\u{ffff}", "\u{10000}"]),
        keys(&["\u{ffff}", "\u{10000}", "\u{e000}"]),
        keys(&["a", "aa", "aaa"]),
        many(256),
        many(257),
        vec![Value::record(vec![Value::Number(1.), Value::str("T")])],
        vec![Value::record(vec![Value::str("a")])],
        vec![Value::record(vec![])],
        vec![Value::Unit],
        vec![row(&"k".repeat(70000), "T")],
        vec![Value::record(vec![
            Value::str("a"),
            Value::Number(f64::NAN),
        ])],
        vec![Value::record(vec![
            Value::str("a"),
            Value::str("T"),
            Value::Unit,
        ])],
    ] {
        edge_refresh(false, 0, 0, rows.clone());
        edge_refresh(true, 0, 1, rows);
    }
    let m = u64::MAX;
    let u = 1u64 << 32;
    for (a, b) in [
        (m, 0),
        (m - 1, m),
        (m, m),
        (0, 2),
        (5, 4),
        (u, u + 1),
        (u - 1, u),
        (0, m),
    ] {
        for page in [false, true] {
            edge_refresh(page, a, b, keys(&["k"]));
        }
    }
    for height in [
        f64::NAN,
        0.,
        -0.,
        f64::INFINITY,
        f64::NEG_INFINITY,
        -1.,
        1e308,
        5e-324,
        47.999,
        48.,
        6143.999,
        6144.,
        12288.,
        f64::MAX,
    ] {
        fixture(0, |_, _, mut s| {
            println!("viewport {} {}", s.set_viewport(height), s.limit())
        });
    }
    edge_session(150, false);
    edge_session(60, true);
}

fn main() {
    if let Some(n) = std::env::args().nth(1) {
        if n == "edges" {
            return review_edges();
        }
        growth(n.parse().unwrap());
        return;
    }
    all()
}
