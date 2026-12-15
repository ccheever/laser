fn record_preorder<const SELECT:u32>(trace: &str, s: &Session<true, SELECT>, roots: &[SlotId]) {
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
        canvas_decisions(trace, &p, &s, &roots, &drawers, &observed);
        assert_eq!(observed.iter().map(|e| e.0).collect::<Vec<_>>(), answer);
        for (slot, name, _, values) in observed {
            assert_eq!(name, "world");
            assert_eq!(values, [Value::Number(if slot == first { 7. } else { 8. })]);
        }
    }
}

fn canvas_decisions<const SELECT:u32>(
    trace: &str, plan: &Plan, session: &Session<true, SELECT>, roots: &[SlotId],
    drawers: &std::collections::BTreeSet<String>,
    observed: &[(SlotId, String, Vec<String>, Vec<Value>)],
) {
    let reader = session.reader();
    let mut stack = roots.iter().copied().rev().collect::<Vec<_>>();
    let mut answers = observed.iter().peekable();
    while let Some(slot) = stack.pop() {
        let children = reader.child_order(slot);
        stack.extend((0..children.len()).rev().filter_map(|i| children.get(i)));
        let id = session.node_site(slot).unwrap();
        let row = plan.node(id);
        let surface = row.surface.map(|i| plan.surface(i));
        let name = surface.as_ref().map_or("", |v| plan.str(v.name));
        let mut text = name.to_string();
        let ends = drawers.iter().map(|d| { text.push_str(d); text.len() as u64 }).collect::<Vec<_>>();
        let count = surface.as_ref().map_or(0, |v| v.args.len as u64);
        let state = session.open_modals().is_some() as u64;
        let result = answers.next_if(|item| item.0 == slot);
        let mode = if result.is_none() { 0 } else if count == 0 { 3 } else { 1 + state };
        record(trace, 71, &text, &ends, &[name.len() as u64, row.node_type as u64, surface.is_some() as u64,
            count, state, 0, 0, id.0 as u64 + 1], 0, &[mode, 0]);
        if let Some((_, actual, names, values)) = result {
            assert_eq!(actual, name);
            assert_eq!(values.len(), count as usize);
            let surface = surface.unwrap();
            for (i, arg) in surface.args.iter().enumerate() {
                let arg = plan.surface_arg(arg);
                assert_eq!(names[i], plan.str(arg.name));
                if state == 0 || trace == "canvas_booleans" {
                    let code = plan.code(arg.expr);
                    let (tag, bits) = if let Some(n) = values[i].as_number() { (1, n.to_bits()) }
                        else if let Some(s) = values[i].as_str() {
                            let id = u32::from_le_bytes(code[1..5].try_into().unwrap());
                            assert_eq!(s, plan.str(exact_plan::StrId(id)));
                            (2, id as u64)
                        } else { (0, (values[i] == Value::Bool(true)) as u64) };
                    record_bytes(trace, 72, code, &[], &[state], 0, &[2, tag, bits]);
                }
                let next = i as u64 + 1;
                record(trace, 71, "", &[], &[0, 0, 0, count, state, 1, i as u64], 0,
                    &[if next == count {3} else {1 + state}, next]);
            }
        }
    }
    assert!(answers.next().is_none());
}

fn canvas_constants() {
    let plan = contract::compile(r#"component App:
  view:
    column:
      canvas surface=world(1, "label") width=36 height=36
      canvas surface=other() width=24 height=24
"#).unwrap();
    let trace = "canvas_constants";
    const SELECT: u32 = !exact_core_plan::STATEFUL;
    let links = exact_core_link::dynamic(StyleColumn::Web);
    let used = exact_core_link::admit(&plan).unwrap().used;
    let needs = exact_core_plan::needs_session(&plan, &used, links.opcodes);
    let s = exact_core_plan::boot_linked::<true, SELECT>(&plan, 1, Default::default(), "/", 0., links).unwrap();
    assert!(s.open_modals().is_none());
    record(trace, 0, "", &[], &[0, 1, needs as u64, SELECT as u64], 0, &[s.now().to_bits(), 0]);
    let root = s.reader().node_at(0).unwrap().id;
    let drawers = ["world", "other", "worlds", "🗺"].map(str::to_owned).into_iter().collect();
    record_preorder(trace, &s, &[root]);
    let observed = s.evaluate_canvas_surfaces(&[root], &drawers);
    // A stateless layout with no property declarations exposes no sites.
    assert!(observed.is_empty());
    let reader = s.reader();
    let children = reader.child_order(root);
    for slot in [root, children.get(0).unwrap(), children.get(1).unwrap()] {
        assert!(s.node_site(slot).is_none());
        record(trace, 54, "", &[], &[0, 0, 0, 0], 0, &[0]);
    }
}

fn canvas_booleans() {
    let plan = contract::compile(r#"component App:
  view:
    column:
      canvas surface=world(1, true, "label") width=36 height=36
      canvas surface=other() width=24 height=24
"#).unwrap();
    let trace = "canvas_booleans";
    let s = launch(trace, &plan, 0., true).unwrap();
    assert!(s.open_modals().is_some());
    let root = s.reader().node_at(0).unwrap().id;
    let drawers = ["world", "other", "worlds", "🗺"].map(str::to_owned).into_iter().collect();
    record_preorder(trace, &s, &[root]);
    let observed = s.evaluate_canvas_surfaces(&[root], &drawers);
    assert_eq!(observed.len(), 2);
    assert_eq!(observed[0].3, [Value::Number(1.), Value::Bool(true), Value::str("label")]);
    assert!(observed[1].3.is_empty());
    canvas_decisions(trace, &plan, &s, &[root], &drawers, &observed);
}
