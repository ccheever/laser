// The same driver is compiled twice. Vary one field at a time so that
// rejection of a width cannot hide a change to the clock or scale.
fn generated() {
    use draw_records::{DrawRecords, SurfaceInputs};
    use exact_engine_api::{DrawBox, DrawEnvironment, DrawFailure, DrawList, Reply};
    use exact_plan::Value;
    let plan = fixture();
    let resources = draw_resources::Resources::new(&plan, &["chart"]);
    let inc = DrawSession::new(1).advance();
    let mut seed = 0xcafe_babe_1122_3344_u64;
    let special = [
        -0.0,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::from_bits(0x7ff8_0000_1234_5678),
        f64::from_bits(1),
        0.0,
        0.5,
        1.0,
    ];
    for field in 0..9 {
        for i in 0..64 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let d = special.get(i).copied().unwrap_or(f64::from_bits(seed));
            let f = match i {
                3 => f32::from_bits(0x7fc0_1337),
                4 => f32::from_bits(1),
                0..=7 => d as f32,
                _ => f32::from_bits(seed as u32),
            };
            let mut dims = [2.0f32; 4];
            let mut clocks = [1.0f64; 5];
            if field < 4 {
                dims[field] = f
            } else {
                clocks[field - 4] = d
            }
            let [scale, time, mounted, publish, value] = clocks;
            let [x, y, width, height] = dims;
            let mut r = DrawRecords::default();
            let pair = (37, 2);
            let inputs = SurfaceInputs {
                node: 37,
                name: "chart".into(),
                names: vec!["".into(), "π".into(), seed.to_string()],
                values: vec![Value::Number(value), Value::from("π"), Value::Number(10.)],
            };
            r.observe(vec![(pair, inputs.clone())], mounted);
            r.observe(vec![(pair, inputs.clone())], mounted);
            let layout = Some((
                DrawBox {
                    x,
                    y,
                    width,
                    height,
                },
                DrawEnvironment::default(),
            ));
            let changed = r.check_layout(pair, layout);
            let repeated = r.check_layout(pair, layout);
            let req = r.take(1, inc.stamp(), scale, time, &resources).unwrap();
            print!(
                "{field} {i} {changed:?} {repeated:?} {} {}",
                req.len(),
                r.mounting()
            );
            for q in req {
                let b = q.content;
                print!(
                    " {:?} {:?} {:?} {:?} {} {}",
                    q.surface,
                    q.names,
                    q.args,
                    [
                        b.x.to_bits(),
                        b.y.to_bits(),
                        b.width.to_bits(),
                        b.height.to_bits()
                    ],
                    q.identity.version,
                    q.recorder
                );
                print!(
                    " {:?}",
                    [
                        q.scale.to_bits(),
                        q.time_ms.to_bits(),
                        q.mounted_ms.to_bits()
                    ]
                );
                let bytes = b"EC2D\x01\x00\x00\x00".to_vec();
                let lists = if i % 3 == 0 {
                    vec![vec![0]]
                } else {
                    vec![bytes.clone(), bytes]
                };
                let result = r.deliver_checked(
                    pair,
                    Reply::Drawn(Ok(DrawList {
                        lists,
                        wants_frame: i % 2 == 0,
                    })),
                );
                print!(" {result:?} {:?}", r.failure_by_node(37));
                for out in r.publish(1, inc.stamp(), publish, 4) {
                    print!(
                        " {} {:?} {}",
                        out.scale.to_bits(),
                        out.list.lists,
                        out.list.wants_frame
                    );
                }
                // Exercise the private checked-delivery entry twice to test
                // persistent gradients and consumption of the previous lists.
                if i == 2 {
                    for (code, count) in [(30u32, 5u32), (11, 1)] {
                        let mut bytes = b"EC2D\x01\x00\x00\x00".to_vec();
                        bytes.extend(code.to_le_bytes());
                        bytes.extend(count.to_le_bytes());
                        for _ in 0..count {
                            bytes.extend(1.0f64.to_le_bytes())
                        }
                        let reply = Reply::Drawn(Ok(DrawList {
                            lists: vec![bytes],
                            wants_frame: false,
                        }));
                        let v = r.deliver_checked(pair, reply);
                        print!(" {v:?} {:?}", r.failure_by_node(37));
                        for item in r.publish(1, inc.stamp(), publish, 5) {
                            print!(" {:?}", item.list.lists)
                        }
                    }
                }
            }
            if i == 7 {
                r.seed_scan = true;
                r.laid_out(false, |_| layout);
                r.laid_out(true, |_| layout);
                r.repaint();
                let retired = r.retirements();
                print!(" {:?} {:?} {:?}", r.counts, r.visits, retired);
            }
            // Equal inputs preserve the current recorder, including its failure.
            r.observe(vec![(pair, inputs)], mounted);
            print!(" {:?}", r.failure_by_node(37));
            print!(" {:?}", r.retirements());
            if i == 3 {
                for reply in [
                    Reply::Drawn(Err(DrawFailure::UnknownSurface("é".into()))),
                    Reply::Drawn(Err(DrawFailure::Drawer("a\0b".into()))),
                    Reply::Drawn(Err(DrawFailure::Full)),
                    Reply::Drawn(Err(DrawFailure::Unavailable(String::new()))),
                    Reply::Called(Ok(vec![])),
                ] {
                    let v = r.deliver_checked(pair, reply);
                    let _ = r.publish(1, inc.stamp(), publish, 6);
                    print!(
                        " {v:?} {:?} {:?}",
                        r.failure_by_node(37),
                        r.failure_by_node(37)
                    );
                }
            }
            println!();
        }
    }
}
