// Exercise real block dispatch and a mixture of constrained and auto rows.
// A marker identifies trials that publish a patch before the slow fallback.
pub fn more() {
    for seed in 0..28 {
        let mut t = SimpleTree::default();
        let mut style = source(
            vec![length(100.); 4],
            if seed % 4 < 2 {
                vec![length(48.); 5]
            } else {
                vec![]
            },
        );
        style.gap = [LengthValue::Px(3.); 2];
        if seed % 2 == 1 {
            style.grid_container.auto_flow.packing = GridPacking::Dense;
        }
        let root = t.insert(None, style);
        let mut ids = vec![];
        for i in 0..20 {
            let mut s = BoxStyle {
                display: Display::Block,
                ..Default::default()
            };
            if i % 4 == 3 {
                s.size[1] = LengthValue::Px(24.);
            } else {
                s.padding[2] = LengthValue::Px(2.);
            }
            if seed % 3 == 1 {
                s.margin[3] = LengthValue::Px(1.);
            }
            if seed % 7 == 2 {
                s.grid_item.placement[0] = [GridLine::Auto, GridLine::Span(2)];
            }
            let id = t.insert(Some(root), s);
            ids.push(id);
            if seed % 5 == 1 {
                t.insert(
                    Some(id),
                    BoxStyle {
                        display: Display::Block,
                        ..Default::default()
                    },
                );
            }
        }
        let mut r = registry();
        exact_layout_block::register_block(&mut r);
        let mut job = LayoutReleases::default().into_job(1, 1, t, r);
        job.begin_txn();
        let base = revalidate_grid(&mut job, root, 409);
        let snapshot = layout_snapshot(&job, base);
        while !job.commit_txn(&mut Budget::new(64)) {}
        for step in 0..3 {
            job.begin_txn();
            let first = (seed * 3) % ids.len();
            for j in 0..=step {
                let id = ids[(first + j * 5) % ids.len()];
                let mut cs = job.tree().style(id).clone();
                cs.size[0] = LengthValue::Px(50.);
                if step == 0 {
                    cs.size[1] = LengthValue::Px(37.);
                }
                if step == 1 {
                    cs.margin[2] = LengthValue::Px(1.);
                }
                job.txn_set_style(id, cs);
            }
            let id = revalidate_grid(&mut job, root, 409);
            println!("snapshot {:?}", layout_snapshot(&job,id));
            assert_eq!(layout_snapshot(&job, id).3.len(), snapshot.3.len());
            while job.rollback_txn(&mut Budget::new(64)).is_none() {}
            assert_eq!(
                layout_snapshot(&job, job.accepted_fragment(root).unwrap()),
                snapshot
            );
        }
    }
}
