fn queries() -> Vec<serde_json::Value> {
    use exact_plan::{BindingKind, BindingsRow};
    use serde_json::json;
    let source="component App\n  state x = 1\n  state y = [1,2]\n  action pressIt\n    x = x + 1\n  view\n    button press=pressIt\n      text `${x}`\n";
    let mut compiled = contract::compile(source).unwrap();
    let mut results = vec![];
    plan_inputs(&mut results, &compiled);
    let plan = Plan::new(&compiled);
    let live = plan.slots.iter().position(|s| s.owner.is_none()).unwrap() as u32;
    let expr = plan
        .bindings
        .iter()
        .map(|b| b.expr)
        .find(|&c| crate::active::depends(&plan, c))
        .unwrap();
    for id in (0..=300).chain([65535]) {
        let b = BindingsRow {
            kind: BindingKind::Style,
            id,
            expr,
            written: true,
        };
        let flags = length(&b) as u32
            + 2 * styles::numeric(&b).is_some() as u32
            + 4 * styles::live_choice(&plan, &b) as u32;
        results.push(json!([0, id, [], [], flags]));
    }
    for n in 0..=255u8 {
        let answer = exact_plan::Stdlib::from_wire(n).is_some_and(constants::probe_pure);
        results.push(json!([1, n, [], [], answer as u32]));
    }
    let mut programs = vec![
        vec![3, 30, 11, 0, 0, 0, 29, 12, 0, 0, 0, 3, 40],
        vec![3, 3, 30, 13, 0, 0, 0, 3, 29, 8, 0, 0, 0, 3, 40],
        vec![10, 0, 0, 20, 10, 0, 0, 21, 40],
        vec![3, 30, 1, 0, 0, 0, 3, 29, 13, 0, 0, 0, 3, 40],
        vec![3, 30, 12, 0, 0, 0, 3, 29, 13, 0, 0, 0, 3, 40, 36, 36],
        vec![3, 3, 30, 13, 0, 0, 0, 3, 29, 7, 0, 0, 0, 3, 40],
        vec![3, 30, 13, 0, 0, 0, 3, 40, 29, 14, 0, 0, 0, 3, 40],
        vec![],
        vec![3; 32],
        vec![3; 33],
        vec![3; 31],
        vec![0],
        vec![255],
        vec![3, 30, 8, 0, 0, 0, 3, 29, 13, 0, 0, 0, 3, 40],
        vec![3, 31, 8, 0, 0, 0, 3, 29, 14, 0, 0, 0, 36, 3, 40],
        vec![3, 37, 38, 0, 0, 39, 40],
        vec![3, 37, 38, 1, 0],
        vec![3, 37, 39, 39],
        vec![3, 30, 6, 0, 0, 0, 29, 12, 0, 0, 0, 40],
        vec![3, 31, 6, 0, 0, 0, 29, 12, 0, 0, 0, 40],
        vec![
            3, 30, 7, 0, 0, 0, 3, 29, 18, 0, 0, 0, 10, 0, 0, 10, 0, 0, 21, 40,
        ],
    ];
    for op in exact_plan::Opcode::ALL {
        let size = op
            .operands()
            .iter()
            .map(|arg| match arg {
                exact_plan::Operand::U8 | exact_plan::Operand::Enum(_) => 1,
                exact_plan::Operand::U16 => 2,
                exact_plan::Operand::F64 => 8,
                _ => 4,
            })
            .sum::<usize>();
        for count in 0..=2 {
            let mut p = vec![3; count];
            p.push(op as u8);
            p.resize(p.len() + size, 0);
            p.push(40);
            programs.push(p);
        }
    }
    for n in 0..=64u8 {
        for count in 0..=2 {
            let mut p = vec![3; count];
            p.extend([33, n, 40]);
            programs.push(p);
        }
    }
    for index in [live, 1, 2, u32::MAX] {
        let mut p = vec![6];
        p.extend(index.to_le_bytes());
        p.push(40);
        programs.push(p.clone());
        p.pop();
        p.extend([10, 0, 0, 21, 40]);
        programs.push(p);
    }
    let mut seed = 1973u32;
    for len in 1..=64 {
        programs.push(
            (0..len)
                .map(|_| {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    ((seed >> 16) % 62) as u8
                })
                .collect(),
        );
    }
    for p in programs {
        let code = Code {
            offset: 0,
            len: p.len() as u32,
        };
        compiled.code = p.into();
        let plan = Plan::new(&compiled);
        let slots = plan
            .slots
            .iter()
            .map(|s| plan.type_(s.ty).kind as u8)
            .collect::<Vec<_>>();
        let answer = crate::binding_elide::is_proven_o1_scalar_leaf(&plan, code);
        let direct = stops::direct_read(&plan, code)
            .map_or(0, |(op, id)| ((op as u64 + 1) << 32) | id as u64);
        results.push(json!([2, 0, plan.code(code), slots, answer as u32, direct]));
    }
    let mut windows = vec![];
    for virtualized in [false, true] {
        let source = format!(
            include_str!("bindings_window.txt"),
            virtualized = virtualized
        );
        windows.push(source.clone());
        windows.push(
            source
                .replace("      list", "      if false\n        list")
                .replace("        for row", "          for row")
                .replace("          box width", "            box width"),
        );
    }
    for source in windows {
        let compiled = contract::compile(&source).unwrap();
        let plan = Plan::new(&compiled);
        plan_inputs(&mut results, &compiled);
        probe_selection(&mut results, &compiled);
        results.push(serde_json::json!([
            5,
            0,
            plan.nodes
                .iter()
                .map(|n| [
                    n.parent.map_or(0, |id| id.0 + 1),
                    n.arm.map_or(0, |id| id.0 + 1),
                    (n.node_type == exact_kernel_style::NodeType::Head as u8) as u32,
                    n.bindings
                        .iter()
                        .any(|id| live_length(&plan, &plan.binding(id))) as u32
                ])
                .collect::<Vec<_>>(),
            plan.arms
                .iter()
                .enumerate()
                .map(|(i, a)| {
                    let r = plan.region(a.region);
                    [
                        r.parent.map_or(0, |id| id.0 + 1),
                        r.arm.map_or(0, |id| id.0 + 1),
                        dead_length_arms(&plan).contains(&exact_plan::ArmsId(i as u32)) as u32,
                    ]
                })
                .collect::<Vec<_>>(),
            reachable_length(&plan) as u32
        ]));
    }
    for (_kind, source) in
        writers::fixtures().filter(|(kind, _)| matches!(*kind, "timer" | "continuation" | "result"))
    {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("app.contract");
        std::fs::write(&path, source).unwrap();
        for development in [false, true] {
            let (compiled, _) =
                contract::compile_path_mapped_with_omissions(&path, development).unwrap();
            plan_inputs(&mut results, &compiled);
            let plan = Plan::new(&compiled);
            let handlers = crate::active::writable(&plan).clone();
            plan.facts.changing_slots.set(handlers.clone()).unwrap();
            for (id, slot) in plan.slots.iter().enumerate() {
                let flags = slot.owner.is_some() as u32 + 2 * slot.persist as u32;
                results.push(json!([
                    4,
                    flags,
                    id,
                    [handlers, [], [], []],
                    fixed_slot(&plan, id as u32) as u32
                ]));
            }
        }
    }
    for source in [
        "component App\n  state x = 1\n  derive twice = x + x\n  view\n    text `${twice}`\n",
        "component App\n  view\n    text \"Hello\"\n",
    ] {
        probe_selection(&mut results, &contract::compile(source).unwrap());
    }
    let mut fixture=contract::compile(&format!(include_str!("bindings_window.txt"),virtualized=false)).unwrap();
    let end=fixture.code.len();
    for seed in [0,8,9,11,13,15,24,25,521,520,553,552,1032,1033,1037,1065] {
        members::observe_case(&mut fixture,end,seed,Some(&mut results));
    }
    let dir=tempfile::tempdir().unwrap();
    let app=dir.path().join("app.contract");
    std::fs::write(&app,include_str!("../tests/clock-tabs.contract")).unwrap();
    let (mut tabs,_)=contract::compile_path_mapped_with_omissions(&app,false).unwrap();
    let end=tabs.code.len();
    members::observe_case(&mut tabs,end,1039,Some(&mut results));
    probe_parts(&mut results);
    probe_styles(&mut results);
    probe_plan_rows(&mut results);
    probe_rows(&mut results);
    probe_constants(&mut results);
    probe_exclusions(&mut results);
    for i in 0..96 {
        member_case(i, u32::MAX - i as u32, "v0.π", Some(&mut results));
    }
    let names = ["b", "z", "α", "", "a", "z", "ab", "α", "b"];
    for i in 0..=names.len() {
        arm_case(&names[..i], 0x483, Some(&mut results));
    }
    probe_versions(&mut results);
    stops::symbol_cases(&mut results);
    stops::probe_proofs(&mut results);
    stops::probe_print(&mut results);
    stops::probe_refusals(&mut results);
    members::probe_visits(&mut results);
    results
}

fn plan_inputs(out: &mut Vec<serde_json::Value>, compiled: &exact_plan::Plan) {
    let plan = Plan::new(compiled);
    let slots = plan
        .slots
        .iter()
        .map(|s| plan.type_(s.ty).kind as u8)
        .collect::<Vec<_>>();
    let owned = plan
        .slots
        .iter()
        .map(|s| s.owner.is_some() as u8)
        .collect::<Vec<_>>();
    for b in plan.bindings.iter() {
        let c = b.expr;
        let scalar = crate::binding_elide::is_proven_o1_scalar_leaf(&plan, c);
        let direct =
            stops::direct_read(&plan, c).map_or(0, |(op, id)| ((op as u64 + 1) << 32) | id as u64);
        out.push(serde_json::json!([
            2,
            0,
            plan.code(c),
            slots,
            scalar as u32,
            direct
        ]));
        out.push(serde_json::json!([
            3,
            0,
            plan.code(c),
            owned,
            members::probe_guard(&plan, c) as u32
        ]));
    }
    for (id, s) in plan.slots.iter().enumerate() {
        let mut writers = vec![];
        for action in plan
            .timers
            .iter()
            .map(|t| t.action)
            .chain(plan.mutations.iter().filter_map(|m| m.then))
        {
            for w in plan.action(action).writes.iter() {
                writers.push(plan.write(w).slot.0);
            }
        }
        let delivered = plan.mutations.iter().map(|m| m.slot.0).collect::<Vec<_>>();
        let special = [plan.router, plan.locale, plan.format]
            .into_iter()
            .flatten()
            .map(|s| s.0)
            .collect::<Vec<_>>();
        if id == 0 {
            let handlers = crate::active::writable(&plan);
            let expected = changing_slots(&plan);
            out.push(serde_json::json!([
                9,
                plan.slots.len(),
                [handlers, writers, delivered, special],
                expected,
                expected.len()
            ]));
        }
        let flags = s.owner.is_some() as u32 + 2 * s.persist as u32;
        out.push(serde_json::json!([
            4,
            flags,
            id,
            [
                crate::active::writable(&plan)
                    .iter()
                    .copied()
                    .collect::<Vec<_>>(),
                writers,
                delivered,
                special
            ],
            fixed_slot(&plan, id as u32) as u32
        ]));
    }
}
