// Observe the byte reader and guard admission together. A valid opcode
// can still be disallowed in the guard of a statically closed choice.
fn branch_result(p: &Plan, b: &BindingsRow) {
    let mut t = Tables::new(p);
    t.binding(b);
    start(&t, p);
    let mut strict = Vec::new();
    let got = api::binding_closed_values(p, b, |v| {
        strict.extend(pack(p, v));
        Some(())
    });
    result(11, 0, 0, got.is_some(), &strict);
    for flags in [0, GUARD_CALLS] {
        let mut values = Vec::new();
        let mut add = |v| {
            values.extend(pack(p, v));
            Some(())
        };
        let got = if flags == 0 {
            api::closed_values(p, b, &mut add)
        } else {
            code::guarded_values::<GUARD_CALLS>(p, b, &mut add)
        };
        result(12, flags, 0, got.is_some(), &values);
    }
}

fn branch_boundaries() {
    let mut p = Plan::default();
    p.strings
        .extend(["yes", "no", "yes"].into_iter().map(String::from));
    let mut b = BindingsRow {
        kind: BindingKind::Style,
        id: 31,
        expr: body(&mut p, &[40]),
        written: false,
    };
    for id in [
        3u8, 4, 5, 28, 29, 30, 31, 32, 33, 34, 36, 39, 40, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51,
        52, 53, 54, 55, 56, 60,
    ] {
        let op = Opcode::from_wire(id).unwrap();
        let mut guard = vec![id];
        for arg in op.operands() {
            let n = match arg {
                Operand::U8 | Operand::Enum(_) => 1,
                Operand::U16 => 2,
                Operand::F64 => 8,
                _ => 4,
            };
            guard.resize(guard.len() + n, 0);
        }
        if id == 33 {
            guard[1] = 22;
        }
        if matches!(id, 29 | 30 | 31 | 48 | 49) {
            guard[1] = 5;
        }
        let n = guard.len() as u8;
        let mut bytes = guard;
        bytes.extend([
            30,
            n + 15,
            0,
            0,
            0,
            2,
            0,
            0,
            0,
            0,
            29,
            n + 20,
            0,
            0,
            0,
            2,
            1,
            0,
            0,
            0,
            40,
        ]);
        let mut q = p.clone();
        b.expr = body(&mut q, &bytes);
        branch_result(&q, &b);
        if matches!(id, 29 | 30 | 31 | 48 | 49) {
            for offset in [0, 4, 6, n + 15] {
                q.code.to_mut()[b.expr.offset as usize + 1] = offset;
                branch_result(&q, &b);
                let mut terminal = q.clone();
                terminal.surface = "terminal".into();
                branch_result(&terminal, &b);
            }
        }
    }
    for id in [0, 1, 2] {
        let mut q = p.clone();
        b.expr = body(
            &mut q,
            &[
                1, 1, 30, 17, 0, 0, 0, 2, 0, 0, 0, 0, 29, 22, 0, 0, 0, 2, id, 0, 0, 0, 40,
            ],
        );
        branch_result(&q, &b);
    }
}

fn branch_decisions() {
    let mut p = Plan::default();
    p.strings
        .extend(["yes", "no"].into_iter().map(String::from));
    for (target, end) in [(11, 22), (22, 22), (17, 21), (17, 23)] {
        let mut q = p.clone();
        let expr = body(
            &mut q,
            &[
                1, 1, 30, target, 0, 0, 0, 2, 0, 0, 0, 0, 29, end, 0, 0, 0, 2, 1, 0, 0, 0, 40,
            ],
        );
        branch_result(
            &q,
            &BindingsRow {
                kind: BindingKind::Style,
                id: 31,
                expr,
                written: false,
            },
        );
    }
    let expr = body(&mut p, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 27, 40]);
    branch_result(
        &p,
        &BindingsRow {
            kind: BindingKind::Style,
            id: 31,
            expr,
            written: false,
        },
    );
    for target in [7, 8, 9, 10, 24, 29] {
        let mut q = p.clone();
        let expr = body(
            &mut q,
            &[
                1, 1, 30, target, 0, 0, 0, 1, 0, 30, 24, 0, 0, 0, 2, 0, 0, 0, 0, 29, 29, 0, 0, 0,
                2, 1, 0, 0, 0, 40,
            ],
        );
        let b = BindingsRow {
            kind: BindingKind::Style,
            id: 31,
            expr,
            written: false,
        };
        branch_result(&q, &b);
    }
}
