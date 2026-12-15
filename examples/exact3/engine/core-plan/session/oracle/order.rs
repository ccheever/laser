fn record_preorder(trace: &str, s: &Session, roots: &[SlotId]) {
    let reader = s.reader();
    let pack = |id: &SlotId| (id.generation as u64) << 32 | id.slot as u64;
    let ids = |slots: &[SlotId]| slots.iter().map(pack).collect::<Vec<_>>();
    let mut stack: Vec<_> = roots.iter().copied().rev().map(|id| (id, 0)).collect();
    record(trace, 61, "", &ids(roots), &[], 0,
        &[stack.len().min(1) as u64, roots.first().map_or(0, pack), 0]);
    while let Some((id, depth)) = stack.pop() {
        let order = reader.child_order(id);
        let children: Vec<_> = (0..order.len()).filter_map(|i| order.get(i)).collect();
        stack.extend(children.iter().rev().map(|&id| (id, depth + 1)));
        record(trace, 69, "", &ids(&children), &[pack(&id)], 0,
            &[stack.len().min(1) as u64, stack.last().map_or(0, |item| pack(&item.0)), depth]);
    }
}

// Use the design-guard test's two contracts, token changes, bounds,
// stable slot assertion and height observations.
fn design_walks() {
    use exact_core::layout_seam::Constraints;
    for (trace, source, token) in [
        ("design_text", include_str!(concat!(env!("RUST_TREE"), "/engine/core-plan/tests/fixtures/display-length.contract")), "flex"),
        ("design_row", include_str!(concat!(env!("RUST_TREE"), "/engine/core-plan/tests/fixtures/display-length-row.contract")), "accent"),
    ] {
        let p = Plan::decode(&contract::compile(source).unwrap().encode()).unwrap();
        let design = |colour| {
            let mut builder = exact_plan::builder::PlanBuilder::from_plan(p.clone());
            builder.theme_entry(token, "", colour);
            builder.finish().unwrap()
        };
        let space = Constraints::new(320 * 64, 640 * 64);
        let initial = design("#123456");
        let links = exact_core_link::dynamic(StyleColumn::Web);
        let usage = exact_core_link::admit(&initial).unwrap().used;
        let needs = exact_core_plan::needs_session(&initial, &usage, links.opcodes);
        let mut s = exact_core_plan::boot_selected(&initial, 1, space, "/", 0., links).unwrap();
        record(trace, 0, "", &[], &[0, 1, needs as u64, u32::MAX as u64], 0,
            &[s.now().to_bits(), s.open_modals().is_some() as u64]);
        let root = s.reader().node_at(0).unwrap().id;
        let panel = s.reader().child_order(root).get(0).unwrap();
        for (colour, height) in [("#abcdef", 0), ("#123456", 24 * 64)] {
            s.action(ActionsId(0), &[]).unwrap();
            record_preorder(trace, &s, &[root]);
            let next = exact_core_plan::PlanRef::new(design(colour));
            s.replace_design_plan(next, exact_core_link::dynamic(StyleColumn::Web), &[root]).unwrap();
            let scene = s.reader();
            assert_eq!(scene.child_order(root).get(0), Some(panel));
            assert_eq!(scene.get(panel).unwrap().layout.unwrap().rect.height, height);
            if token == "flex" {
                let label = scene.child_order(panel).get(0).unwrap();
                assert_eq!(scene.get(label).unwrap().text, "#123456");
            }
        }
    }
}

fn canvas_walks() {
    let source = r#"component App:
  state n = 7
  view:
    column:
      canvas surface=world(n) width=40 height=40
      column:
        canvas surface=other() width=24 height=24
        canvas surface=world(n + 1) width=36 height=36
"#;
    let p = contract::compile(source).unwrap();
    let trace = "canvas_order";
    let s = launch(trace, &p, 0., true).unwrap();
    let reader = s.reader();
    let root = reader.node_at(0).unwrap().id;
    let first = reader.child_order(root).get(0).unwrap();
    let branch = reader.child_order(root).get(1).unwrap();
    let nested = reader.child_order(branch).get(1).unwrap();
    let drawers = ["world".to_string()].into_iter().collect();
    for (roots, answer) in [
        (vec![root], vec![first, nested]),
        (vec![branch, root, first], vec![nested, first, nested, first]),
        (vec![], vec![]),
    ] {
        record_preorder(trace, &s, &roots);
        let observed = s.evaluate_canvas_surfaces(&roots, &drawers);
        assert_eq!(observed.iter().map(|e| e.0).collect::<Vec<_>>(), answer);
        for (slot, name, _, values) in observed {
            assert_eq!(name, "world");
            assert_eq!(values, [Value::Number(if slot == first { 7. } else { 8. })]);
        }
    }
}
