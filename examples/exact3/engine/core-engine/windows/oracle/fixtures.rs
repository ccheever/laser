// These are the real source strings and host from multi_window_1212.
// The complete event sequences run in the unchanged integration binary.
fn fixtures() {
    use exact_core_engine::CoreEngine;
    use exact_engine_api::{Engine, Verdict};
    let mut plans = Vec::new();
    for source in SOURCES {
        let plan = contract::compile(source).unwrap();
        digest(&plan);
        plans.push(plan);
    }
    let split = ExactApp::new(plans[2].clone());
    for width in [390., 560., 600., 720., 832., 1024., 1032.] {
        let mut e = CoreEngine::new(split.plan(), 10, host(width)).unwrap();
        e.attach_app(split.clone(), true, || {});
        e.open("/").unwrap();
        for (dual, x, w) in [
            (true, 400, 32),
            (true, 0, 0),
            (true, 0, 32),
            (true, 1, 0),
            (true, 1, 1),
            (true, width as u32 - 2, 1),
            (true, width as u32 - 1, 1),
            (true, width as u32, 1),
            (true, u32::MAX, u32::MAX),
            (false, 1, 2),
        ] {
            e.set_fold_geometry(dual, x, w);
            let f = e.viewport_fold();
            let mut row = vec![
                f.posture as u32,
                f.cols as u32,
                f.rows as u32,
                f.separating as u32,
                f.hinge_x.to_bits(),
                f.hinge_w.to_bits(),
                f.hinge_y.to_bits(),
                f.hinge_h.to_bits(),
                f.segment_count as u32,
            ];
            for r in f.segments {
                row.extend([r.x, r.y, r.width, r.height].map(f32::to_bits));
            }
            println!(
                "fold\t{}\t{}\t{dual}\t{x}\t{w}\t{row:?}",
                width.to_bits(),
                800f32.to_bits()
            );
        }
    }
    let mut empty = CoreEngine::new(split.plan(), 11, host(900.)).unwrap();
    for group in [0, 1] {
        for w in [
            -0.,
            0.,
            f32::from_bits(0x3bffffff),
            0.0078125,
            1.,
            33554430.,
            33554432.,
            -1.,
            f32::INFINITY,
            f32::NAN,
        ] {
            for h in [0., 1., -1.] {
                let result = empty.set_modal_container_bounds(group, w, h);
                assert!(matches!(result, Verdict::Idle | Verdict::AppRefused));
                println!(
                    "modal\t{group}\t{}\t{}\t{result:?}",
                    w.to_bits(),
                    h.to_bits()
                );
            }
        }
    }
    let app = ExactApp::new(plans[3].clone());
    let mut e = CoreEngine::new(app.plan(), 20, host(900.)).unwrap();
    e.attach_app(app.clone(), false, || {});
    e.open("/secret").unwrap();
    let old = e.export_nav_snapshot().unwrap();
    let nav = NavSnapshot::decode(&old).unwrap();
    snapshot(&nav);
    app.broadcast_fence(10, "/login".into());
    for _ in 0..2 {
        let before = e.seen_auth_epoch();
        let applied = e.sync_auth_fence();
        let intents = e.take_window_intents();
        println!(
            "sync\t{before}\t{}\t{applied}\t{}",
            e.seen_auth_epoch(),
            intents.len()
        );
    }
    let fresh = NavSnapshot::decode(&e.export_nav_snapshot().unwrap()).unwrap();
    snapshot(&fresh);
    for (schema, digest, epoch) in [
        (0, 0, 0),
        (1, 0, 0),
        (1, nav.plan_route_digest, 0),
        (1, nav.plan_route_digest, 1),
    ] {
        let mut candidate = fresh.clone();
        candidate.schema_version = schema;
        candidate.plan_route_digest = digest;
        candidate.auth_epoch = epoch;
        let result = e
            .restore_nav_snapshot(&candidate.encode().unwrap())
            .err()
            .unwrap_or("accepted".into());
        println!(
            "restore\t{schema}\t{digest}\t{epoch}\t{}\t{result}",
            nav.plan_route_digest
        );
    }
}
