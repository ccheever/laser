fn choice_result(p: &Plan, b: &BindingsRow) {
    let mut projection = Tables::new(p);
    projection.binding(b);
    start(&projection, p);
    result(17, 0, 0, code::local_display_guard::<false>(p, b), &[]);
    result(17, 0, 1, code::local_display_guard::<true>(p, b), &[]);
    choice_outcomes(p, b);
}

fn choices() {
    let mut p = Plan::default();
    p.strings.extend(
        ["left", "right", "state", "theme"]
            .into_iter()
            .map(String::from),
    );
    for kind in [TypeKind::Bool, TypeKind::String, TypeKind::Number] {
        p.types.push(TypesRow {
            kind,
            name: StrId(2),
            elem: None,
            fields: FieldsRange::default(),
        });
    }
    let init = body(&mut p, &[1, 1, 40]);
    p.slots.push(SlotsRow {
        name: StrId(2),
        ty: TypesId(0),
        init,
        owner: None,
        late: false,
        persist: false,
    });
    let slot = [6, 0, 0, 0, 0];
    let literal = [2, 0, 0, 0, 0];
    let mut b = BindingsRow {
        kind: BindingKind::Style,
        id: 31,
        expr: init,
        written: false,
    };
    let mut bytes = vec![
        6, 0, 0, 0, 0, 30, 20, 0, 0, 0, 2, 0, 0, 0, 0, 29, 25, 0, 0, 0, 2, 1, 0, 0, 0, 40,
    ];
    let direct = body(&mut p, &bytes);
    b.expr = direct;
    choice_result(&p, &b);
    for i in 0..3 {
        let mut q = p.clone();
        match i {
            0 => q.slots[0].late = true,
            1 => q.slots[0].owner = Some(ArmsId(0)),
            _ => q.slots[0].ty = TypesId(2),
        }
        choice_result(&q, &b);
    }
    for (index, byte) in [
        (0, 2),
        (5, 31),
        (6, 19),
        (6, 21),
        (15, 30),
        (16, 24),
        (16, 26),
        (20, 7),
        (25, 36),
    ] {
        let before = bytes[index];
        bytes[index] = byte;
        b.expr = body(&mut p, &bytes);
        choice_result(&p, &b);
        bytes[index] = before;
    }
    // Aligned byte offsets alone resemble a numeric choice. The actual
    // decision is later, with None in the first arm and a number in the second.
    let mut mixed = vec![
        6, 0, 0, 0, 0, 9, 0, 0, 2, 0, 0, 0, 0, 30, 24, 0, 0, 0, 3, 29, 33, 0, 0, 0, 0,
    ];
    mixed.extend(1f64.to_le_bytes());
    mixed.push(40);
    b.expr = body(&mut p, &mixed);
    choice_result(&p, &b);
    let mut long = bytes.clone();
    long.insert(5, 27);
    long[7] = 21;
    long[17] = 26;
    b.expr = body(&mut p, &long);
    choice_result(&p, &b);
    let mut q = p.clone();
    b.expr = direct;
    q.theme.push(ThemeRow {
        name: StrId(1),
        role: StrId(3),
        value: StrId(0),
        kind: 0,
        slices: ThemeSlicesRange::default(),
    });
    choice_result(&q, &b);
    q.theme[0].name = StrId(3);
    choice_result(&q, &b);
    q.theme[0].name = StrId(0);
    choice_result(&q, &b);
    // Numeric zero and theme name zero share payload bits. Only the
    // string value refers to the token.
    q.slots[0].ty = TypesId(2);
    q.slots[0].init = body(&mut q, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 40]);
    b.expr = body(&mut q, &[6, 0, 0, 0, 0, 40]);
    choice_result(&q, &b);
    let mut q = p.clone();
    q.derives.push(DerivesRow {
        name: StrId(2),
        body: direct,
        ty: TypesId(1),
        owner: None,
        unsettled: false,
    });
    b.expr = body(&mut q, &[7, 0, 0, 0, 0, 40]);
    choice_result(&q, &b);
    for i in 0..6 {
        let mut r = q.clone();
        match i {
            0 => r.derives[0].unsettled = true,
            1 => r.derives[0].owner = Some(ArmsId(0)),
            2 => r.slots[0].late = true,
            3 => r.slots[0].owner = Some(ArmsId(0)),
            4 => r.derives[0].ty = TypesId(2),
            _ => r.slots[0].init = body(&mut r, &[1, 1, 39]),
        }
        choice_result(&r, &b);
    }
    for name in [0, 1] {
        q.fields.push(FieldsRow {
            name: StrId(name),
            ty: TypesId(1),
        });
        q.types[1].fields.len += 1;
        choice_result(&q, &b);
    }
    p.slots[0].ty = TypesId(1);
    p.slots[0].init = body(&mut p, &[2, 0, 0, 0, 0, 40]);
    b.expr = body(&mut p, &[6, 0, 0, 0, 0, 40]);
    choice_result(&p, &b);
    for (first, second) in [(slot, literal), (literal, slot)] {
        for op in [21, 22, 20] {
            let mut expr = first.to_vec();
            expr.extend(second);
            expr.push(op);
            expr.extend([
                30, 26, 0, 0, 0, 2, 0, 0, 0, 0, 29, 31, 0, 0, 0, 2, 1, 0, 0, 0, 40,
            ]);
            b.expr = body(&mut p, &expr);
            choice_result(&p, &b);
        }
    }
}
