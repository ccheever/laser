fn publications(plan: &Plan) {
    use exact_engine_api::{Calls, DrawList, Draws, Reply, Verdict};
    let core = CoreEngine::new(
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
    .unwrap();
    let mut engine = CoreDrawing::new(core, DrawSession::new(1).advance(), &["chart"], 1.).unwrap();
    engine.open("/").unwrap();
    let first = engine.take_canvas_revision().unwrap().unwrap();
    assert!(engine.take_canvas_revision().unwrap().is_none());
    let ack = &first.acknowledgement;
    let a = engine.acknowledge_canvas(ack);
    let b = engine.acknowledge_canvas(ack);
    let c = engine.refuse_canvas(ack);
    let h = first.scene.header;
    println!(
        "clock {} {} {} {} {} {}",
        h.revision, h.generation, h.base, a as u32, b as u32, c as u32
    );
    let calls = engine.take_calls();
    assert!(engine.take_draws().unwrap().is_empty());
    let reply = exact_plan::Value::record(vec![exact_plan::Value::Number(42.)]).to_bytes();
    assert_eq!(
        engine.deliver(&calls[0].capability, Reply::Called(Ok(reply))),
        Verdict::Accepted
    );
    let requests = engine.take_draws().unwrap();
    let req = &requests[0];
    let ticket = CoreDrawing::<true, true, true>::info(&req.capability).ticket;
    let list = DrawList {
        lists: vec![],
        wants_frame: false,
    };
    assert_eq!(
        engine.deliver(&req.capability, Reply::Drawn(Ok(list))),
        Verdict::Accepted
    );
    let second = engine.take_canvas_revision().unwrap().unwrap();
    let only = engine.drawing_only();
    let refused = engine.refuse_canvas(&second.acknowledgement);
    let h = second.scene.header;
    println!(
        "flight {} {} {} {} {} {}",
        req.identity.version, ticket, h.revision, h.base, only, refused as u32
    );
    let third = engine.take_canvas_revision().unwrap().unwrap();
    let h = third.scene.header;
    println!(
        "whole {} {} {}",
        h.revision,
        h.whole,
        engine.acknowledge_canvas(&third.acknowledgement) as u32
    );
}
