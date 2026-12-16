use exact_plan::{Opcode, Stdlib, asm::Asm, builder::PlanBuilder};

pub fn action(emit: impl FnOnce(&mut Asm, &mut PlanBuilder)) -> exact_plan::Plan {
    let mut builder = PlanBuilder::new(0, 1);
    let mut a = Asm::new();
    emit(&mut a, &mut builder);
    // Asm::finish appends the final Return.
    let body = builder.code(a);
    builder.action("act", &[], &[], body);
    builder.finish().unwrap()
}

pub fn cases(mut add: impl FnMut(&str, exact_plan::Plan)) {
    for n in [0, 1, 0x7fff_ffff, 0x8000_0000, 0xe733_bb74, u32::MAX] {
        add(
            &format!("native_{n}"),
            action(|a, _| {
                a.native_props(n);
            }),
        );
    }
    for n in 1..=2 {
        add(
            &format!("pairs_{n}"),
            action(|a, _| {
                for _ in 0..n {
                    a.number(1.0);
                }
                a.native_props(1);
            }),
        );
    }
    for (name, op) in [("map", Opcode::Map), ("filter", Opcode::Filter)] {
        add(
            name,
            action(|a, _| {
                let end = a.label();
                a.each_item(op, end).simple(Opcode::Pop).place(end);
            }),
        );
        add(
            &format!("{name}_add"),
            action(|a, _| {
                let end = a.label();
                a.each_item(op, end).place(end).simple(Opcode::Add);
            }),
        );
    }
    for depth in [64, 65] {
        add(
            &format!("empty_{depth}"),
            action(|a, _| {
                a.list(0);
                let end = a.label();
                for _ in 0..depth {
                    a.each_item(Opcode::Map, end);
                }
                a.place(end);
            }),
        );
    }

    add(
        "filter_audit",
        action(|a, _| {
            let end = a.label();
            a.each_item(Opcode::Filter, end)
                .call(Stdlib::Min)
                .place(end)
                .call(Stdlib::Ceil)
                .simple(Opcode::Unwrap)
                .drop_local()
                .simple(Opcode::Return);
        }),
    );
    // The builder rejects invalid targets. To test the interpreter's
    // defensive check, perturb the final target after building the Plan.
    for depth in [1, 64] {
        let mut plan = action(|a, _| {
            let outer = a.label();
            for _ in 0..=depth {
                a.list(0).each_item(Opcode::Map, outer);
            }
            a.number(1.0).place(outer).simple(Opcode::Pop);
        });
        add(&format!("callback_{depth}"), plan.clone());
        let body = plan.actions[0].body;
        let at = body.offset as usize + depth * 10 + 6;
        let past = u32::try_from(body.len).unwrap();
        plan.code.to_mut()[at..at + 4].copy_from_slice(&past.to_le_bytes());
        add(&format!("past_{depth}"), plan);
    }
    // Return on the fall-through path before joining, so the merge
    // cannot impose a second, larger snapshot on the same edge.
    for n in [255, 256, 257] {
        for peek in [false, true] {
            add(
                &format!("snapshot_{n}_{peek}"),
                action(|a, _| {
                    for _ in 0..n {
                        a.number(0.0);
                    }
                    let end = a.label();
                    if peek {
                        a.jump_if_none(end);
                    } else {
                        a.bool(true).jump_if_false(end);
                    }
                    a.simple(Opcode::Return).place(end);
                }),
            );
        }
    }
    for (label, f) in [("min", Stdlib::Min), ("max", Stdlib::Max)] {
        add(
            label,
            action(|a, _| {
                a.number(3.0).number(7.0).call(f).call(Stdlib::Range);
            }),
        );
    }
    add(
        "subtract",
        action(|a, _| {
            a.number(9.0)
                .number(4.0)
                .simple(Opcode::Sub)
                .call(Stdlib::Range);
        }),
    );
    add(
        "join_scalar",
        action(|a, b| {
            let empty = b.str("");
            a.number(1.0)
                .list(1)
                .str(empty)
                .call(Stdlib::Join)
                .str(empty)
                .call(Stdlib::Split);
        }),
    );
    add(
        "split_utf16",
        action(|a, b| {
            a.str(b.str("é中🦀")).str(b.str("")).call(Stdlib::Split);
        }),
    );
    for (label, f) in [
        ("ceil", Stdlib::Ceil),
        ("round", Stdlib::Round),
        ("floor", Stdlib::Floor),
    ] {
        add(
            label,
            action(|a, _| {
                a.number(4503599627370495.5).call(f).call(Stdlib::Range);
            }),
        );
    }
    for n in [63, 64, 65] {
        add(
            &format!("shapes_{n}"),
            action(|a, b| {
                for x in ["a", "b"] {
                    a.str(b.str(x));
                    for _ in 0..n {
                        a.list(1);
                    }
                }
                a.list(2);
            }),
        );
    }
    // Two lists whose items are an empty list and a list of one literal.
    // The join keeps the literal, which decides Range and Split inside
    // the nested callbacks.
    for (name, literal) in [("join_empty_range", 0), ("join_empty_split", 1)] {
        for first in [true, false] {
            add(
                &format!("{name}_{first}"),
                action(|a, b| {
                    let text = b.str("a,b");
                    let comma = b.str(",");
                    let push = |a: &mut Asm| {
                        if literal == 0 {
                            a.number(-1.0);
                        } else {
                            a.str(text);
                        }
                        a.list(1);
                    };
                    if first {
                        a.list(0);
                        push(a);
                    } else {
                        push(a);
                        a.list(0);
                    }
                    a.list(2);
                    let outer = a.label();
                    let inner = a.label();
                    a.each_item(Opcode::Map, outer)
                        .load_local(0)
                        .each_item(Opcode::Map, inner)
                        .load_local(2);
                    if literal == 0 {
                        a.call(Stdlib::Range);
                    } else {
                        a.str(comma).call(Stdlib::Split);
                    }
                    a.place(inner).place(outer);
                }),
            );
        }
    }
    // A branch joins a computed number with a typed number slot. Rust's
    // join keeps the Number form through kind(), and Includes then treats
    // the subject as a number rather than an unknown that may be a list.
    for (name, call) in [("kind_includes", Stdlib::Includes), ("kind_index", Stdlib::IndexOf)] {
        add(
            name,
            action(|a, b| {
                use exact_plan::generated::TypeKind;
                let number = b.primitive(TypeKind::Number);
                let mut init = Asm::new();
                init.number(2.0);
                let code = b.code(init);
                let slot = b.slot("d", number, code);
                let needle = b.str("x");
                let other = a.label();
                let end = a.label();
                a.bool(true)
                    .jump_if_false(other)
                    .load_slot(slot)
                    .call(Stdlib::Floor)
                    .jump(end)
                    .place(other)
                    .load_slot(slot)
                    .place(end)
                    .str(needle)
                    .call(call);
            }),
        );
    }
    // Slice ignores a start that is not finite. 1/0 is +inf.
    for (name, num) in [("slice_inf_start", 1.0), ("slice_nan_start", 0.0), ("slice_neg_inf_start", -1.0)] {
        add(
            name,
            action(|a, _| {
                a.number(5.0)
                    .call(Stdlib::Range)
                    .number(num)
                    .number(0.0)
                    .simple(Opcode::Div)
                    .number(3.0)
                    .call(Stdlib::Slice);
            }),
        );
    }
    // Min and Max of a computed NaN give NaN, so Range counts its input.
    for (name, f) in [("min_nan", Stdlib::Min), ("max_nan", Stdlib::Max)] {
        for (side, first) in [("left", true), ("right", false)] {
            add(
                &format!("{name}_{side}"),
                action(|a, _| {
                    if !first {
                        a.number(3.0);
                    }
                    a.number(0.0).number(0.0).simple(Opcode::Div);
                    if first {
                        a.number(3.0);
                    }
                    a.call(f).call(Stdlib::Range);
                }),
            );
        }
    }
    // Only Add and Mul keep two unknown nonnegative numbers nonnegative.
    for (name, op) in [
        ("nonneg_add", Opcode::Add),
        ("nonneg_sub", Opcode::Sub),
        ("nonneg_mul", Opcode::Mul),
        ("nonneg_div", Opcode::Div),
        ("nonneg_rem", Opcode::Rem),
    ] {
        add(
            name,
            action(|a, b| {
                use exact_plan::generated::TypeKind;
                let number = b.primitive(TypeKind::Number);
                // A bounded list: Add and Mul give a numeric sum or
                // product, the others a projection that names the slot.
                let numbers = b.list_with_maximum(number, std::num::NonZeroU32::new(10));
                let mut init = Asm::new();
                init.list(0);
                let code = b.code(init);
                let slot = b.slot("a", numbers, code);
                a.load_slot(slot)
                    .call(Stdlib::Length)
                    .load_slot(slot)
                    .call(Stdlib::Length)
                    .simple(op)
                    .call(Stdlib::Range);
            }),
        );
    }
    // A Map whose callback leaves nothing on its stack yields the empty
    // value (Other) as its item. A second Map joins that item with a
    // number at a branch: Other and a number have no common kind, so the
    // joined value is Unknown and Includes counts it as a list.
    add(
        "map_empty_body_item",
        action(|a, b| {
            use exact_plan::generated::TypeKind;
            b.primitive(TypeKind::Number);
            let needle = b.str("x");
            let first = a.label();
            let second = a.label();
            let other = a.label();
            let end = a.label();
            a.number(3.0)
                .call(Stdlib::Range)
                .each_item(Opcode::Map, first)
                .place(first)
                .each_item(Opcode::Map, second)
                .bool(true)
                .jump_if_false(other)
                .load_local(0)
                .jump(end)
                .place(other)
                .number(5.0)
                .place(end)
                .str(needle)
                .call(Stdlib::Includes)
                .place(second);
        }),
    );
    // Warnings name the host locale and format slots, and count a late
    // slot as state when they offer a bounded list type.
    for (name, kind) in [("locale_range", 0), ("format_range", 1), ("late_range", 2)] {
        add(
            name,
            action(|a, b| {
                use exact_plan::generated::TypeKind;
                let string = b.primitive(TypeKind::String);
                let mut init = Asm::new();
                init.str(b.str("en"));
                let code = b.code(init);
                let slot = b.slot("lang", string, code);
                match kind {
                    0 => {
                        b.locale("en", false, "", &[]);
                        b.set_locale(slot);
                    }
                    1 => {
                        b.locale("en", false, "en", &[]);
                        let code = b.code(Asm::new());
                        let locale = b.slot("locale", string, code);
                        b.set_locale(locale);
                        b.set_format(slot);
                    }
                    _ => {
                        // A late list read by Includes: the list remedy
                        // offers a bounded type on the state slot.
                        let strings = b.list(string);
                        let mut init = Asm::new();
                        init.list(0);
                        let code = b.code(init);
                        let late = b.slot("seen", strings, code);
                        b.set_slot_late(late);
                        let needle = b.str("x");
                        a.load_slot(late).str(needle).call(Stdlib::Includes);
                        return;
                    }
                }
                a.load_slot(slot).call(Stdlib::Length).call(Stdlib::Range);
            }),
        );
    }
}
