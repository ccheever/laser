fn post_cases(plan: &Plan) {
    use exact_core_engine::CoreLifecycle;
    use exact_engine_api::{Calls, DrawList, Draws, Reply};
    let core = || {
        CoreEngine::<true, true, true>::new(
            plan.clone(),
            1,
            HostInputs {
                viewport: Viewport {
                    width: 200.,
                    height: 200.,
                    font: 16.,
                },
                platform: Box::new(Fixed),
                column: exact_core_plan::StyleColumn::Web,
            },
        )
        .unwrap()
    };
    assert!(!requires_draws(plan, &["unregistered"]));
    let mut stamp = DrawSession::new(1);
    let mut seed = 0x5eed_u64;
    for i in 0..64 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let bits = match i {
            0 => 0,
            1 => 1,
            2 => (-0f64).to_bits(),
            3 => f64::INFINITY.to_bits(),
            4 => f64::NEG_INFINITY.to_bits(),
            5 => f64::NAN.to_bits(),
            _ => seed,
        };
        let res = CoreDrawing::new(core(), stamp.advance(), &["chart"], f64::from_bits(bits));
        println!("scale {bits} {:?}", res.err());
    }
    let mut e = CoreDrawing::new(core(), stamp.advance(), &["chart"], 1.).unwrap();
    e.open("/").unwrap();
    for field in 0..3 {
        for v in [
            0.,
            -0.,
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::NAN,
            f32::from_bits(1),
            200.,
            211.,
        ] {
            let mut viewport = [200., 200., 16.];
            viewport[field] = v;
            let [width, height, font] = viewport;
            let verdict = e.apply_posted_viewport(Viewport {
                width,
                height,
                font,
            });
            println!(
                "posted {field} {} {verdict:?} {:?}",
                v.to_bits(),
                e.draw_counts()
            );
        }
    }
    let first = e.take_canvas_revision().unwrap().unwrap();
    println!("ack {:?}", e.acknowledge_canvas(&first.acknowledgement));
    let calls = e.take_calls();
    let reply = exact_plan::Value::record(vec![exact_plan::Value::Number(12.)]).to_bytes();
    println!(
        "deliver {:?}",
        e.deliver(&calls[0].capability, Reply::Called(Ok(reply)))
    );
    if let Some(scene) = e.take_canvas_revision().unwrap() {
        println!("next {:?}", e.acknowledge_canvas(&scene.acknowledgement));
    }
    let draws = e.take_draws().unwrap();
    let req = &draws[0];
    let mut reopened = CoreDrawing::new(core(), stamp.advance(), &["chart"], 1.).unwrap();
    reopened.open("/").unwrap();
    // Give the new incarnation the same live key and version. Otherwise
    // a stale version can mask a bypass of the incarnation check.
    let first = reopened.take_canvas_revision().unwrap().unwrap();
    reopened.acknowledge_canvas(&first.acknowledgement);
    let calls = reopened.take_calls();
    let value = exact_plan::Value::record(vec![exact_plan::Value::Number(12.)]).to_bytes();
    assert_eq!(
        reopened.deliver(&calls[0].capability, Reply::Called(Ok(value))),
        exact_engine_api::Verdict::Accepted
    );
    let live = reopened.take_draws().unwrap();
    let key =
        |id: &exact_engine_api::DrawIdentity| (id.session, id.node, id.generation, id.version);
    assert_eq!(key(&req.identity), key(&live[0].identity));
    assert_eq!(
        reopened.deliver(
            &req.capability,
            Reply::Drawn(Ok(DrawList {
                lists: vec![],
                wants_frame: false
            }))
        ),
        exact_engine_api::Verdict::StaleGeneration
    );
    println!(
        "draw {:?} {:?}",
        req.args,
        e.deliver(
            &req.capability,
            Reply::Drawn(Ok(DrawList {
                lists: vec![],
                wants_frame: true
            }))
        )
    );
    let out = e.take_canvas_revision().unwrap().unwrap();
    let h = out.scene.header;
    println!(
        "head {} {} {} {} {} {} {} {} {:?} {}",
        h.session,
        h.revision,
        h.base,
        h.tables,
        h.schema,
        h.generation,
        h.whole,
        h.roots,
        out.scene.children,
        e.drawing_only()
    );
    use exact_engine_api::{Answered, Event, Question};
    let Answered::Node(Some(node)) = e
        .sync(Question::Find {
            test_id: "bump".into(),
        })
        .unwrap()
    else {
        panic!("button")
    };
    println!("confirm {:?}", e.acknowledge_canvas(&out.acknowledgement));
    println!(
        "queued {:?}",
        e.post(Event::Shown {
            revision: h.revision,
            generation: h.generation,
            input: Box::new(Event::Press { node })
        })
    );
    println!("event {:?} {:?}", e.run(), e.draw_counts());
    println!(
        "live {:?} {:?}",
        e.post(Event::Shown {
            revision: h.revision,
            generation: 1,
            input: Box::new(Event::Press { node })
        }),
        e.run()
    );
}
fn main() {
    let plan = fixture();
    post_cases(&plan);
    publications(&plan);
}
