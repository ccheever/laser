fn scope_vectors() {
    use exact_plan::{asm::Asm, Opcode};
    let mut b = PlanBuilder::new(0, 0);
    let ty = b.primitive(TypeKind::Number);
    let mut init = Asm::new();
    init.number(3.).simple(Opcode::Return);
    let c = b.code(init);
    let a = b.slot("a", ty, c);
    let z = b.slot("z", ty, c);
    let mut derive = Asm::new();
    derive.load_slot(z).simple(Opcode::Return);
    let d = b.code(derive);
    let d = b.derive("other", ty, d);
    let mut sum = Asm::new();
    sum.load_slot(a)
        .load_derive(d)
        .simple(Opcode::Add)
        .load_slot(a)
        .simple(Opcode::Add)
        .simple(Opcode::Return);
    let code = b.code(sum);
    b.axis("palette", &["bright", "dark"]);
    b.axis("size", &["small", "", "large"]);
    let p = b.plan();
    for edits in [
        vec![],
        vec![
            ("a", Value::Number(4.)),
            ("a", Value::Number(5.)),
            ("missing", Value::Number(8.)),
        ],
    ] {
        let snap = exact_core_engine::project_static_snapshot(p, &edits).unwrap();
        let slots: Vec<_> = p
            .slots
            .iter()
            .flat_map(|s| {
                let Some(Value::Number(value)) = snap.eval_root(s.init).ok() else {
                    panic!()
                };
                [s.name.0, u32::from(s.owner.is_some()), value as u32]
            })
            .collect();
        let overrides: Vec<_> = edits
            .iter()
            .flat_map(|(name, v)| {
                let Value::Number(value) = v else { panic!() };
                [
                    p.slots
                        .iter()
                        .find(|s| p.str(s.name) == *name)
                        .map_or(u32::MAX, |s| s.name.0),
                    *value as u32,
                ]
            })
            .collect();
        let values: Vec<_> = p
            .slots
            .iter()
            .map(|s| {
                let Some(Value::Number(value)) = snap.slot(p.str(s.name)) else {
                    panic!()
                };
                *value as u32
            })
            .collect();
        let answer = snap.eval_root_tracking(code).unwrap();
        let mut loads = vec![];
        for step in exact_plan::bytecode::instructions(p.code(code)).map(Result::unwrap) {
            loads.extend([step.op as u32, step.args[0] as u32, 0]);
            if step.op == Opcode::LoadDerive {
                let body = p.derives[step.args[0] as usize].body;
                for sub in exact_plan::bytecode::instructions(p.code(body)).map(Result::unwrap) {
                    loads.extend([sub.op as u32, sub.args[0] as u32, 1]);
                }
            }
        }
        let reads: Vec<_> = answer
            .reads
            .iter()
            .flat_map(|&(op, id)| [op as u32, id as u32])
            .collect();
        println!(
            "{}",
            json!(["slots", slots, overrides, values, loads, reads])
        );
    }
    for tuple in [0, 1, 2, 3, 5, 6, u32::MAX] {
        let modes = observe::inspect_modes(p, tuple);
        let mut counts = vec![];
        let mut picks = vec![];
        for (a, (name, value)) in p.axes.iter().zip(modes) {
            assert_eq!(p.str(a.name), name);
            let choices: Vec<_> = p.str(a.values).split('|').collect();
            counts.push(choices.len());
            picks.push(choices.iter().position(|v| *v == value).unwrap());
        }
        println!("{}", json!(["modes", tuple, counts, picks]));
    }
}
