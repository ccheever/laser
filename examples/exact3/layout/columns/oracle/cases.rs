// Additional inputs for the observer, compiled next to the stock helpers.
#[test]
fn edit_then_reuse() {
    let (tree, root, kids) = sequential(6);
    let mut job = LayoutReleases::default().into_job(1, 1, tree, registry());
    run(&mut job, root).0.unwrap();
    for at in [0, 3, 5] {
        let node = kids[at];
        job.write(move |t| {
            let mut s = t.style(node).clone();
            s.size[0] = LengthValue::Px(4.);
            t.set_style(node, s);
        });
        run(&mut job, root).0.unwrap();
    }
}

#[test]
fn varied_breaks() {
    let mut seed = 0x5c19_u32;
    for sample in 0..24 {
        let mut tree = SimpleTree::default();
        let mut s = container(1 + sample % 4, Some(40.), ColumnFill::Auto);
        if sample % 2 == 0 {
            s.writing.direction = Direction::Rtl;
        }
        let root = tree.insert(None, s);
        for at in 0..5 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let mut leaf = block(Some(((seed >> 16) % 41) as f32));
            if at == 2 {
                leaf.column_style_mut().breaks[0] = ColumnBreak::Force;
            }
            if at == 1 && sample % 3 == 0 {
                leaf.column_style_mut().breaks[0] = ColumnBreak::Avoid;
            }
            tree.insert(Some(root), leaf);
        }
        let mut job = LayoutReleases::default().into_job(1, 1, tree, registry());
        run(&mut job, root).0.unwrap();
    }
}

#[test]
fn relative_inset_refusal() {
    let mut tree = SimpleTree::default();
    let root = tree.insert(None, container(2, Some(20.), ColumnFill::Auto));
    let mut leaf = block(Some(40.));
    leaf.position = Position::Relative;
    leaf.inset[0] = LengthValue::Px(1.);
    tree.insert(Some(root), leaf);
    let mut job = LayoutReleases::default().into_job(1, 1, tree, registry());
    assert!(run(&mut job, root).0.is_err());
}

#[test]
fn exhausted_leading_track() {
    for margin in [19.0, 20.0, 21.0, 100.0] {
        let mut tree = SimpleTree::default();
        let root = tree.insert(None, container(3, Some(20.), ColumnFill::Auto));
        let mut leaf = block(Some(5.));
        leaf.margin[0] = LengthValue::Px(margin);
        tree.insert(Some(root), leaf);
        let mut job = LayoutReleases::default().into_job(1, 1, tree, registry());
        run(&mut job, root).0.unwrap();
    }
}

#[test]
fn a_spanner_between_rows() {
    let mut tree = SimpleTree::default();
    let root = tree.insert(None, container(2, Some(80.), ColumnFill::Auto));
    for i in 0..5 {
        let mut leaf = block(Some(8.));
        leaf.column_style_mut().spans_all = i == 2;
        tree.insert(Some(root), leaf);
    }
    let mut job = LayoutReleases::default().into_job(1, 1, tree, registry());
    run(&mut job, root).0.unwrap();
}

#[test]
fn cut_paragraph() {
    let mut tree = SimpleTree::default();
    let mut s = container(2, Some(45.), ColumnFill::Auto);
    s.size[0] = LengthValue::Px(180.);
    let root = tree.insert(None, s);
    let child = tree.insert(Some(root), block(None));
    tree.set_text(
        child,
        "A long paragraph fits on several lines inside this column. More text for the last column."
            .into(),
    );
    let mut job = LayoutReleases::default().into_job(1, 1, tree, registry());
    job.start(
        root,
        ConstraintSpace::root([Available::MaxContent; 2], EnvRevision(0)),
        Solver::Block,
    )
    .unwrap();
    loop {
        match job.step(&mut Budget::new(8)) {
            Poll::Yielded => (),
            Poll::NeedsShaping(batch) => {
                for (ticket, input) in batch.requests {
                    let shaped = DeterministicShaper::default().shape(&input.request());
                    job.deliver_shaping(ticket, Ok(shaped)).unwrap();
                }
            }
            Poll::Done(_) => break,
            other => panic!("{other:?}"),
        }
    }
}

#[test]
fn an_unchanged_positioned_child_survives_reuse() {
    let mut tree = SimpleTree::default();
    let root = tree.insert(None, container(4, Some(20.), ColumnFill::Auto));
    let mut relative = block(Some(20.));
    relative.position = Position::Relative;
    let parent = tree.insert(Some(root), relative);
    let mut abs = block(Some(4.));
    abs.position = Position::Absolute;
    abs.inset[0] = LengthValue::Px(2.);
    abs.inset[3] = LengthValue::Px(3.);
    abs.size[0] = LengthValue::Px(5.);
    tree.insert(Some(parent), abs);
    tree.insert(Some(root), block(Some(20.)));
    tree.insert(Some(root), block(Some(20.)));
    let last = tree.insert(Some(root), block(Some(20.)));
    let mut job = LayoutReleases::default().into_job(1, 1, tree, registry());
    run(&mut job, root).0.unwrap();
    job.write(move |t| {
        let mut s = t.style(last).clone();
        s.size[0] = LengthValue::Px(3.);
        t.set_style(last, s);
    });
    run(&mut job, root).0.unwrap();
}

#[test]
fn a_cut_at_the_depth_boundary() {
    for depth in [62, 63, 64, 65] {
        let mut tree = SimpleTree::default();
        let root = tree.insert(None, container(2, Some(100.), ColumnFill::Auto));
        let mut parent = root;
        for _ in 0..depth {
            parent = tree.insert(Some(parent), block(None));
        }
        tree.insert(Some(parent), block(Some(10.)));
        let mut job = LayoutReleases::default().into_job(1, 1, tree, registry());
        let _ = run(&mut job, root);
    }
}
