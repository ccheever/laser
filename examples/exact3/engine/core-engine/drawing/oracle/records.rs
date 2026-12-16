// The private registry module is compiled verbatim. It needs only the
// draw variant of the parent module to package outgoing requests.
mod drawing {
    pub(super) struct DrawingCapability(pub(super) Door);
    pub(super) enum Door {
        Draw(exact_engine_api::DrawIdentity),
    }
}

fn record_cases() {
    use draw_records::{DrawRecords, SurfaceInputs};
    use exact_engine_api::{DrawBox, DrawEnvironment, DrawFailure, DrawList, Reply, Verdict};
    let plan = fixture();
    for tag in 0..=7 {
        let mut r = DrawRecords::default();
        let mut resources = draw_resources::Resources::new(&plan, &["chart"]);
        let inc = DrawSession::new(1).advance();
        let pair = (37, 2);
        let inputs = SurfaceInputs {
            node: 37,
            name: "chart".into(),
            names: vec![],
            values: vec![],
        };
        r.observe(vec![(pair, inputs.clone())], 1.);
        let width = if tag == 5 { 0.49999997 } else { 0.5 };
        let b = DrawBox {
            x: 0.,
            y: 0.,
            width,
            height: 1.,
        };
        let layout = Some((b, DrawEnvironment::default()));
        let changed = r.check_layout(pair, layout).unwrap_err();
        let same = r
            .check_layout(pair, layout)
            .err()
            .unwrap_or(Verdict::Accepted);
        if tag == 6 {
            resources.issued(1, "r");
            assert!(r
                .take(1, inc.stamp(), 1., 1., &resources)
                .unwrap()
                .is_empty());
            resources.settled(1);
            r.wake(std::mem::take(&mut resources.ready));
        }
        let req = r.take(1, inc.stamp(), 1., 2., &resources).unwrap();
        println!(
            "begin {tag} {} {} {} {} {}",
            width.to_bits(),
            changed as u32,
            same as u32,
            req.len(),
            r.mounting()
        );
        if req.is_empty() {
            continue;
        }
        let request = &req[0];
        let version = request.identity.version;
        println!(
            "issued {version} {} {} {}",
            request.recorder,
            request.cause as u32,
            request.mounted_ms.to_bits()
        );
        if tag == 7 {
            resources.issued(99, "r");
            println!(
                "stale {}",
                r.check_resources(pair, &resources).unwrap_err() as u32
            );
        } else {
            let reply = match tag {
                1 => Reply::Drawn(Err(DrawFailure::Full)),
                2 => Reply::Drawn(Err(DrawFailure::Drawer("failed".into()))),
                3 => Reply::Drawn(Ok(DrawList {
                    lists: vec![vec![0]],
                    wants_frame: false,
                })),
                4 => Reply::Called(Ok(vec![])),
                _ => Reply::Drawn(Ok(DrawList {
                    lists: vec![],
                    wants_frame: false,
                })),
            };
            assert!(r.check(pair, version).is_ok());
            let v = r.deliver_checked(pair, reply);
            println!(
                "reply {} {} {}",
                tag.min(4) * (tag < 5) as usize,
                v as u32,
                r.mounting()
            );
        }
        let duplicate = r.check(pair, version).unwrap_err();
        let wrong = r.check(pair, version + 1).unwrap_err();
        let gone = r.check((37, 3), version).unwrap_err();
        println!(
            "check {} {} {} {}",
            duplicate as u32,
            wrong as u32,
            gone as u32,
            r.ready()
        );
        let published = r.publish(1, inc.stamp(), 1., 3);
        println!(
            "publish {} {}",
            published.len(),
            published.first().is_some_and(|d| d.reset)
        );
        if tag == 1 {
            assert!(r
                .take(1, inc.stamp(), 1., 2., &resources)
                .unwrap()
                .is_empty());
            r.queue_room(1);
            let retry = r.take(1, inc.stamp(), 1., 2., &resources).unwrap();
            println!("retry {} {}", retry[0].identity.version, retry[0].recorder);
        }
        let moved = DrawBox { x: 1., ..b };
        let v = r
            .check_layout(pair, Some((moved, DrawEnvironment::default())))
            .unwrap_err();
        let clears = r.publish(1, inc.stamp(), 1., 4);
        println!("move {} {} {}", v as u32, clears.len(), clears[0].reset);
        let retired = r.retirements();
        println!(
            "retired {} {}",
            retired.len(),
            retired.first().copied().unwrap_or(0)
        );
        r.observe(vec![], 3.);
        println!("removed {}", r.check(pair, version).unwrap_err() as u32);
    }
}
