use exact_plan::{Opcode, Stdlib, asm::Asm, builder::PlanBuilder};

pub fn action(emit: impl FnOnce(&mut Asm, &mut PlanBuilder)) -> exact_plan::Plan {
    let mut builder = PlanBuilder::new(0, 1);
    let mut a = Asm::new();
    emit(&mut a, &mut builder);
    a.simple(Opcode::Return);
    let body = builder.code(a);
    builder.action("act", &[], &[], body);
    builder.finish().unwrap()
}

pub fn cases(mut add: impl FnMut(&str, exact_plan::Plan)) {
    for n in [0, 1, 0x7fff_ffff, 0x8000_0000, 0xe733_bb74, u32::MAX] {
        add(&format!("native_{n}"), action(|a, _| { a.native_props(n); }));
    }
    for n in 1..=2 {
        add(&format!("pairs_{n}"), action(|a, _| {
            for _ in 0..n { a.number(1.0); }
            a.native_props(1);
        }));
    }
    for (name, op) in [("map", Opcode::Map), ("filter", Opcode::Filter)] {
        add(name, action(|a, _| {
            let end = a.label();
            a.each_item(op, end).simple(Opcode::Pop).place(end);
        }));
        add(&format!("{name}_add"), action(|a, _| {
            let end = a.label();
            a.each_item(op, end).place(end).simple(Opcode::Add);
        }));
    }
    for depth in [64, 65] {
        add(&format!("empty_{depth}"), action(|a, _| {
            a.list(0);
            let end = a.label();
            for _ in 0..depth { a.each_item(Opcode::Map, end); }
            a.place(end);
        }));
    }
}
