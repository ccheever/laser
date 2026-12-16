use exact_core_plan as api;
use exact_plan::*;
use tables::Tables;

fn sid(p: &Plan, s: &str) -> u64 {
    p.strings.iter().position(|x| x == s).unwrap() as u64
}
fn pack(p: &Plan, v: Value) -> [u64; 2] {
    match v {
        Value::Bool(b) => [0, b as u64],
        Value::Number(n) => [1, n.to_bits()],
        Value::Option(None) => [3, 0],
        v => [2, sid(p, v.as_str().unwrap())],
    }
}
fn hex(bytes: &[u8]) {
    for b in bytes {
        print!("{b:02x}");
    }
}
fn start(t: &Tables, p: &Plan) {
    print!("plan ");
    hex(&t.p.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>());
    print!(" ");
    hex(&t.text);
    print!(" ");
    if p.code.is_empty() {
        print!("-");
    } else {
        hex(&p.code);
    }
    println!();
}
fn result(op: u32, flags: u32, arg: u32, ok: bool, values: &[u64]) {
    print!("expect {op} {flags} {arg} {}", u8::from(!ok));
    for v in values {
        print!(" {v}");
    }
    println!();
}
fn predicate(op: u32, ok: bool) {
    result(op, 0, 0, ok, &[])
}
fn plan(p: &Plan) {
    let mut t = Tables::new(p);
    let mut codes = Vec::new();
    p.each_code(&mut |c| codes.push(c));
    t.codes(codes.iter().copied());
    start(&t, p);
    result(
        0,
        0,
        0,
        true,
        &api::native_action_entries(p)
            .map(|x| u64::from(x.0))
            .collect::<Vec<_>>(),
    );
    predicate(3, api::clipboard_writer_required(p));
    let order = code::derive_order::<true, PAGINATED>(p, true);
    let mut words = vec![];
    if let Ok((sorted, joins)) = &order {
        words.push(sorted.len() as u64);
        words.extend(joins.iter().chain(sorted).map(|i| *i as u64));
    }
    result(5, PAGINATED | 3, 0, order.is_ok(), &words);
    for (op, order) in [
        (6, api::derive_evaluation_order(p)),
        (7, api::resource_evaluation_order(p)),
    ] {
        result(
            op,
            0,
            0,
            order.is_ok(),
            &order
                .unwrap_or_default()
                .into_iter()
                .map(|i| i as u64)
                .collect::<Vec<_>>(),
        );
    }
    result(8, 0, 0, true, &[api::optional_displays(p) as u64]);
    result(9, 0, 0, true, &[api::display_toggles(p) as u64]);
    for (i, ok) in [
        api::root_font_command_required(p),
        api::dialog_commands_required(p),
        api::haptic_commands_required(p),
        api::list_seek_required(p),
    ]
    .into_iter()
    .enumerate()
    {
        result(23, i as u32 + 1, 0, ok, &[]);
    }
    predicate(24, api::needs_dialogs(p));
    predicate(25, api::back_guards_required(p));
    let sources = api::app_sources(p);
    assert!(api::app_source_names(p).eq(sources.iter().map(String::as_str)));
    result(
        26,
        0,
        0,
        true,
        &sources.iter().map(|s| sid(p, s)).collect::<Vec<_>>(),
    );
    result(26, 0, 1, api::has_app_sources(p), &[]);
    predicate(27, api::never_wakes(p));
    result(
        28,
        0,
        0,
        true,
        &api::surface_resource_reads(p, codes.iter().copied())
            .iter()
            .map(|s| sid(p, s))
            .collect::<Vec<_>>(),
    );
    for (i, _) in p.slots.iter().enumerate() {
        result(
            22,
            0,
            i as u32,
            code::external_slot(p, SlotsId(i as u32)),
            &[],
        );
    }
    for n in p.nodes.iter().take(1) {
        t.node(&n);
        start(&t, p);
        predicate(16, api::has_press_action(p, &n));
    }
}
fn binding(p: &Plan, b: &BindingsRow) {
    let mut t = Tables::new(p);
    t.binding(b);
    start(&t, p);
    let lit = api::binding_literal_value(p, b);
    result(
        10,
        0,
        0,
        lit.is_some(),
        &lit.into_iter().flat_map(|v| pack(p, v)).collect::<Vec<_>>(),
    );
    for (op, flags) in [
        (11, 0),
        (12, 0),
        (12, GUARD_CALLS | OPTIONAL_DISPLAY | DISPLAY_TOGGLE),
    ] {
        let mut values = vec![];
        let mut add = |v| {
            values.extend(pack(p, v));
            Some(())
        };
        let ok = if op == 11 {
            api::binding_closed_values(p, b, &mut add)
        } else if flags == 0 {
            api::closed_values(p, b, &mut add)
        } else {
            code::guarded_values::<{ GUARD_CALLS | OPTIONAL_DISPLAY | DISPLAY_TOGGLE }>(
                p, b, &mut add,
            )
        };
        result(op, flags, 0, ok.is_some(), &values)
    }
    let nums = api::literal_numbers(p, b);
    result(
        13,
        0,
        0,
        nums.is_some(),
        &nums
            .unwrap_or_default()
            .into_iter()
            .map(f64::to_bits)
            .collect::<Vec<_>>(),
    );
    for policy in 0..3 {
        let mut words = vec![];
        let mut add = |s: &str| words.push(sid(p, s));
        let ok = match policy {
            0 => api::closed_words(p, b, &mut add),
            1 => code::word_domain::<true>(p, b, |s| {
                add(s);
                true
            }),
            _ => api::closed_string_words(p, b, add),
        };
        result(14, 0, policy, ok, &words);
    }
    predicate(15, api::active_press_cue(p, b));
    for opt in [false, true] {
        let ok = if opt {
            code::local_display_guard::<true>(p, b)
        } else {
            code::local_display_guard::<false>(p, b)
        };
        result(17, 0, opt as u32, ok, &[]);
    }
    let expr = code::value_expr(p, b);
    result(
        18,
        0,
        0,
        expr.is_some(),
        &expr
            .into_iter()
            .flat_map(|c| [c.offset as u64, c.len as u64])
            .collect::<Vec<_>>(),
    );
    choice_outcomes(p, b);
}
include!("choices.rs");
include!("branches.rs");
fn choice_outcomes(p: &Plan, b: &BindingsRow) {
    for terminal in [false, true] {
        let values = std::cell::RefCell::new(vec![]);
        let ok = code::offset_values(p, b, terminal, |v| {
            values.borrow_mut().extend(pack(p, v.clone()));
            Some(())
        });
        result(19, 0, terminal as u32, ok, &values.into_inner());
    }
    let pair = code::string_choice(p, b);
    result(
        20,
        0,
        0,
        pair.is_some(),
        &pair
            .into_iter()
            .flatten()
            .flat_map(|(off, s)| [off as u64, sid(p, s)])
            .collect::<Vec<_>>(),
    );
}
fn body(p: &mut Plan, bytes: &[u8]) -> Code {
    let c = Code {
        offset: p.code.len() as u32,
        len: bytes.len() as u32,
    };
    p.code.to_mut().extend(bytes);
    c
}
fn action(p: &mut Plan, bytes: &[u8]) {
    let code = body(p, bytes);
    p.actions.push(ActionsRow {
        name: StrId(0),
        params: ParamsRange { start: 0, len: 0 },
        writes: WritesRange { start: 0, len: 0 },
        body: code,
    });
}
fn clipboard(p: &Plan, name: &str) {
    let mut t = Tables::new(p);
    t.name(name);
    let m = p.modules.first();
    if let Some(row) = m {
        t.module(row);
    }
    start(&t, p);
    if let Some(row) = m {
        predicate(1, api::clipboard_module(p, row));
    }
    predicate(2, api::clipboard_command(p, name));
    for flags in 0..8 {
        for cache in 0..3 {
            let mut needed = match cache {
                0 => None,
                1 => Some(false),
                _ => Some(true),
            };
            let site = if flags & 4 != 0 {
                api::ClipboardSite::Command(name)
            } else if let Some(row) = m {
                api::ClipboardSite::Module(row)
            } else {
                continue;
            };
            let ok = if flags & 1 != 0 {
                api::admit_clipboard::<true>(p, site, flags & 2 != 0, &mut needed)
            } else {
                api::admit_clipboard::<false>(p, site, flags & 2 != 0, &mut needed)
            };
            result(4, flags, cache, ok, &[needed.map_or(0, |v| 1 + v as u64)]);
        }
    }
}
fn commands() {
    let mut p = Plan::default();
    p.strings.extend(
        [
            "copyText",
            "setRootFontSize",
            "close",
            "showModal",
            "scrollIntoView",
            "haptic",
            "requestMIDIAccess",
            "sendMIDI",
            "exactAccount",
            "startActivity",
            "alias",
            "clipboard",
            "@exact/clipboard",
            "writeText",
            "schema:core:v1",
            "text",
        ]
        .into_iter()
        .map(String::from),
    );
    plan(&p);
    clipboard(&p, "copyText");
    for (id, n) in [
        (2, 0),
        (2, 1),
        (3, 0),
        (4, 6),
        (4, 7),
        (1, 1),
        (5, 1),
        (6, 0),
        (7, 1),
        (0, 1),
    ] {
        let mut q = p.clone();
        action(&mut q, &[35, id, 0, 0, 0, n, 0, 40]);
        plan(&q);
        let mut calls = vec![1];
        assert!(api::any_command(&q, |name, argc| {
            calls.extend([sid(&q, name), argc]);
            true
        }));
        result(23, 0, 0, true, &calls);
    }
    action(&mut p, &[35, 0, 0, 0, 0, 1, 0, 35, 2, 0, 0, 0, 0, 0, 40]);
    action(&mut p, &[35, 4, 0, 0, 0, 7, 0, 40]);
    let mut calls = vec![1];
    assert!(api::any_command(&p, |name, argc| {
        calls.extend([sid(&p, name), argc]);
        true
    }));
    start(&Tables::new(&p), &p);
    result(23, 0, 0, true, &calls);
    for id in [1, 0, 1] {
        p.handlers.push(HandlersRow {
            action: ActionsId(id),
            event: EventKind::Press,
            args: ArgsRange { start: 0, len: 0 },
        });
    }
    plan(&p);
    clipboard(&p, "copyText");
    clipboard(&p, "other");
    for (i, kind) in [TypeKind::Unit, TypeKind::Record, TypeKind::String]
        .into_iter()
        .enumerate()
    {
        p.types.push(TypesRow {
            kind,
            name: StrId(0),
            elem: None,
            fields: FieldsRange {
                start: 0,
                len: u32::from(i == 1),
            },
        });
    }
    p.fields.push(FieldsRow {
        name: StrId(15),
        ty: TypesId(2),
    });
    p.source_params.push(SourceParamsRow { ty: TypesId(1) });
    for id in [10, 8, 9, 1] {
        p.sources.push(SourcesRow {
            name: StrId(id),
            ty: TypesId(0),
            params: SourceParamsRange { start: 0, len: 1 },
        });
    }
    p.modules.push(ModulesRow {
        source: SourcesId(0),
        extension: StrId(11),
        package: StrId(12),
        declared: StrId(13),
        send: true,
        live: false,
        request: StrId(14),
        sync: StrId(0),
        substitute: StrId(0),
    });
    p.code.to_mut()[1] = 10;
    plan(&p);
    clipboard(&p, "alias");
    // Equal lengths, different first or final byte. Neither is the module alias.
    clipboard(&p, "Alias");
    clipboard(&p, "aliat");
    clipboard_variants(&p);
    clipboard(&p, "alia");
    clipboard(&p, "alias!");
    p.modules[0].live = true;
    plan(&p);
    clipboard(&p, "alias");
}
// The optional guard is queried for an arbitrary binding, including
// one sharing an expression with an arm binding of another kind or id.
fn arm_identity(source: &str) {
    let wrapped = source
        .replace(
            "      view display=",
            "      if true:\n        view display=",
        )
        .replace("        text \"Panel", "          text \"Panel");
    let mut p = Plan::decode(&contract::compile(&wrapped).unwrap().encode()).unwrap();
    assert_eq!(p.regions.len(), 1);
    let index = p
        .bindings
        .iter()
        .position(|b| b.kind == BindingKind::Style && b.id == 31)
        .unwrap();
    let display = p.bindings.get(index).unwrap();
    let prop = BindingsRow {
        kind: BindingKind::Prop,
        id: 0,
        ..display
    };
    for arm in [display, prop] {
        p.bindings.to_mut()[index] = arm;
        for b in [
            display,
            prop,
            BindingsRow { id: 30, ..display },
            BindingsRow {
                written: !arm.written,
                ..arm
            },
        ] {
            let mut t = Tables::new(&p);
            t.binding(&b);
            start(&t, &p);
            result(17, 0, 1, code::local_display_guard::<true>(&p, &b), &[]);
        }
    }
}

fn plans() {
    choices();
    branch_boundaries();
    branch_decisions();
    commands();
    boundaries();
    let fixtures = std::path::Path::new(env!("RUST_TREE")).join("engine/core-plan/tests/fixtures");
    let mut paths = std::fs::read_dir(&fixtures)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|s| s == "contract"))
        .collect::<Vec<_>>();
    paths.sort();
    for path in paths {
        let source = std::fs::read_to_string(&path).unwrap();
        let p = Plan::decode(&contract::compile(&source).unwrap().encode()).unwrap();
        plan(&p);
        for b in p
            .bindings
            .iter()
            .filter(|b| b.kind == BindingKind::Style && b.id == 31)
            .take(2)
        {
            binding(&p, &b);
        }
        if path.ends_with("optional-display.contract") {
            display_refusals(&p, true);
            arm_identity(&source);
        }
        if path.ends_with("display-toggle.contract") {
            display_refusals(&p, false);
        }
        if path.ends_with("declared-source.contract") {
            let mut q = p.clone();
            let c = body(&mut q, &[8, 0, 0, 0, 0, 8, 1, 0, 0, 0, 40]);
            q.derives.push(DerivesRow {
                name: StrId(0),
                body: c,
                ty: TypesId(0),
                owner: None,
                unsettled: false,
            });
            let d = body(&mut q, &[7, 0, 0, 0, 0, 53, 1, 0, 0, 0, 40]);
            let mut t = Tables::new(&q);
            t.codes([d].into_iter());
            start(&t, &q);
            result(
                28,
                0,
                0,
                true,
                &api::surface_resource_reads(&q, [d].into_iter())
                    .iter()
                    .map(|s| sid(&q, s))
                    .collect::<Vec<_>>(),
            );
            plan(&q);
        }
    }
    let mut p =
        contract::compile("component App:\n  derive label = \"a\"\n  view:\n    text label\n")
            .unwrap();
    binding(&p, &p.bindings.get(0).unwrap());
    for id in [2, 0, 1] {
        let c = body(&mut p, &[7, id, 0, 0, 0, 40]);
        p.derives.push(DerivesRow {
            name: StrId(0),
            body: c,
            ty: TypesId(0),
            owner: None,
            unsettled: false,
        });
    }
    plan(&p);
    p.derives[0].body = p.derives[3].body;
    plan(&p);
    let mut p = contract::compile(
        "component App:\n  state on = true\n  view:\n    text (on ? \"yes\" : \"no\")\n",
    )
    .unwrap();
    binding(&p, &p.bindings.get(0).unwrap());
    let mut b = p.bindings.get(0).unwrap();
    for bytes in [
        &[0, 0, 0, 0, 0, 0, 0, 0, 0, 20, 40][..],
        &[1, 0, 40],
        &[3, 40],
        &[6, 0, 0, 0, 0, 40],
        &[7, 2, 0, 0, 0, 40],
    ] {
        b.expr = body(&mut p, bytes);
        binding(&p, &b);
    }
    for id in [45, 46, 69, 238, 77, 272, 274, 275, 21, 33, 52] {
        b.id = id;
        b.kind = BindingKind::Prop;
        p.bindings.to_mut()[0] = b;
        p.router = Some(SlotsId(0));
        plan(&p);
    }
    for bytes in [
        &[40][..],
        &[],
        &[31, 6, 0, 0, 0, 40],
        &[33, 62, 40],
        &[33, 63, 40],
        &[33, 64, 40],
        &[33, 128, 40],
        &[33, 255, 40],
        &[48, 9, 0, 0, 0, 38, 1, 0, 36, 40],
        &[48, 9, 0, 0, 0, 38, 2, 0, 36, 40],
        &[49, 9, 0, 0, 0, 38, 1, 0, 36, 40],
        &[49, 9, 0, 0, 0, 38, 2, 0, 36, 40],
        &[37, 38, 0, 0, 39, 40],
        &[39, 40],
        &[38, 0, 0, 40],
        &[48, 6, 0, 0, 0, 36, 40],
        &[49, 6, 0, 0, 0, 40, 40],
        &[49, 5, 0, 0, 0, 40],
        &[48, 6, 0, 0, 0, 39, 40],
        &[48, 7, 0, 0, 0, 39, 37, 40],
        &[49, 7, 0, 0, 0, 39, 37, 40],
        &[29, 6, 0, 0, 0, 40],
        &[30, 6, 0, 0, 0, 37, 40],
        // Join after BindLocal. Both paths must supply local zero. The second
        // case binds before the jump, the third reaches pc 15 twice at zero.
        &[0, 0, 0, 0, 0, 0, 0, 0, 0, 30, 15, 0, 0, 0, 37, 38, 0, 0, 40],
        &[37, 0, 0, 0, 0, 0, 0, 0, 0, 0, 30, 16, 0, 0, 0, 37, 38, 0, 0, 40],
        &[0, 0, 0, 0, 0, 0, 0, 0, 0, 30, 15, 0, 0, 0, 36, 38, 0, 0, 40],
        &[17, 31, 12, 0, 0, 0, 30, 6, 0, 0, 0, 37, 39, 40],
        &[37, 40, 39],
        &[37, 38, 1, 0, 39, 40],
        &[37, 37, 38, 1, 0, 39, 39, 40],
        &[37, 37, 38, 2, 0, 39, 39, 40],
        &[37, 39, 40],
        &[29, 6, 0, 0, 0, 39, 40],
        &[31, 6, 0, 0, 0, 39, 40],
        &[48, 7, 0, 0, 0, 37, 39, 40],
        &[48, 6, 0, 0, 0, 37, 40],
        &[49, 6, 0, 0, 0, 36, 40],
        &[48, 12, 0, 0, 0, 30, 11, 0, 0, 0, 37, 36, 40],
        &[48, 12, 0, 0, 0, 30, 11, 0, 0, 0, 36, 36, 40],
        &[48, 12, 0, 0, 0, 49, 11, 0, 0, 0, 36, 36, 40],
    ] {
        dump("flow", bytes, &[code::valid_guard_flow(bytes) as u64]);
    }
    for (kind, op, f) in [
        (BindingKind::Prop, Opcode::Call, 22),
        (BindingKind::Style, Opcode::Return, 22),
        (BindingKind::Style, Opcode::Call, 0),
        (BindingKind::Style, Opcode::Call, 22),
        (BindingKind::Style, Opcode::Call, 127),
        (BindingKind::Style, Opcode::Call, 128),
        (BindingKind::Style, Opcode::Call, 150),
        (BindingKind::Style, Opcode::Call, 406),
        (BindingKind::Style, Opcode::Call, 255),
        (BindingKind::Style, Opcode::Call, 256),
        (BindingKind::Style, Opcode::Call, 278),
        (BindingKind::Style, Opcode::Call, 0x1_0000_0016),
        (BindingKind::Style, Opcode::Call, u64::MAX - 233),
        (BindingKind::Style, Opcode::Call, u64::MAX),
    ] {
        b.id = 31;
        b.kind = kind;
        dump(
            "guard",
            &[],
            &[
                kind as u64,
                31,
                op as u64,
                f,
                code::guard_call(&b, op, f) as u64,
            ],
        );
    }
    for &(style, f) in support::GUARD_CALLS {
        b.kind = BindingKind::Style;
        for id in [style - 1, style, style + 1] {
            b.id = id;
            dump(
                "guard",
                &[],
                &[
                    1,
                    id as u64,
                    33,
                    f as u64,
                    code::guard_call(&b, Opcode::Call, f as u64) as u64,
                ],
            );
        }
    }
}

// The hello tests corrupt each control-flow word independently.
fn display_refusals(p: &Plan, optional: bool) {
    let b = p
        .bindings
        .iter()
        .find(|b| b.kind == BindingKind::Style && b.id == 31)
        .unwrap();
    let span = if optional { b.expr } else { p.actions[0].body };
    let mut reader = exact_plan::bytes::Reader::new(p.code(span));
    let mut pcs = vec![];
    while !reader.is_empty() {
        let at = reader.position();
        let (op, _) = exact_core_eval::instruction(&mut reader).unwrap();
        pcs.push((at, op));
    }
    for &(at, op) in &pcs {
        let mut q = p.clone();
        let offset = span.offset as usize + at;
        match op {
            Opcode::JumpIfFalse | Opcode::JumpIfNone | Opcode::Jump => {
                let target = if optional {
                    pcs.iter().rev().find(|x| x.1 == Opcode::Str).unwrap().0 as u32
                } else {
                    span.len - 1
                };
                q.code.to_mut()[offset + 1..offset + 5].copy_from_slice(&target.to_le_bytes());
            }
            Opcode::Pop => q.code.to_mut()[offset] = Opcode::DropLocal as u8,
            Opcode::BindLocal | Opcode::DropLocal => q.code.to_mut()[offset] = Opcode::Pop as u8,
            _ => continue,
        }
        binding(&q, &b);
    }
    let mut q = p.clone();
    if optional {
        q.slots[0].late = true;
    } else {
        q.slots[0].persist = true;
    }
    binding(&q, &b);
    if optional {
        q.slots[0].late = false;
        q.slots[0].ty = q.type_(q.slots[0].ty).elem.unwrap();
    } else {
        q.slots[0].persist = false;
        q.surface = "terminal".into();
    }
    binding(&q, &b);
}

fn boundaries() {
    let fixtures = std::path::Path::new(env!("RUST_TREE")).join("engine/core-plan/tests/fixtures");
    let p = contract::compile_path(&fixtures.join("owner/app.contract")).unwrap();
    plan(&p);
    let hello = contract::compile_path(
        &std::path::Path::new(env!("RUST_TREE")).join("apps/hello/app.contract"),
    )
    .unwrap();
    for n in [8, 64] {
        let mut q = hello.clone();
        q.bindings
            .to_mut()
            .resize(n, hello.bindings.get(0).unwrap());
        q.nodes.to_mut()[0].bindings.len = n as u32;
        q.each_code(&mut |c| scan(q.code(c)));
        plan(&q);
    }
    let mut p = contract::compile(
        "component App:\n  state on = true\n  view:\n    text (on ? \"x\" : \"y\")\n",
    )
    .unwrap();
    let mut b = p.bindings.get(0).unwrap();
    let mut expr = vec![6, 0, 0, 0, 0, 30, 24, 0, 0, 0, 0];
    expr.extend(0u64.to_le_bytes());
    expr.extend([29, 33, 0, 0, 0, 0]);
    expr.extend((1u64 << 63).to_le_bytes());
    expr.push(40);
    b.expr = body(&mut p, &expr);
    binding(&p, &b);
    let id = p.strings.len() as u32;
    p.strings.extend(
        ["none", "dialog", "alertdialog", "", "yes"]
            .into_iter()
            .map(String::from),
    );
    for (k, id, delta) in [
        (BindingKind::Style, 166, 0),
        (BindingKind::Style, 166, 4),
        (BindingKind::Prop, 21, 2),
        (BindingKind::Prop, 33, 1),
        (BindingKind::Prop, 52, 3),
        (BindingKind::Prop, 52, 4),
    ] {
        b.kind = k;
        b.id = id;
        let name = p.strings.len() as u32 - 5 + delta;
        let mut code = vec![2];
        code.extend(name.to_le_bytes());
        code.push(40);
        b.expr = body(&mut p, &code);
        p.bindings.to_mut()[0] = b;
        p.router = Some(SlotsId(0));
        binding(&p, &b);
        plan(&p);
    }
    let mut alias = vec![2];
    alias.extend(id.to_le_bytes());
    alias.push(40);
    let mut body_id = body(&mut p, &alias);
    for i in 0..42u32 {
        p.derives.push(DerivesRow {
            name: StrId(0),
            body: body_id,
            ty: TypesId(0),
            owner: None,
            unsettled: false,
        });
        let mut code = vec![7];
        code.extend(i.to_le_bytes());
        code.push(40);
        body_id = body(&mut p, &code);
        if matches!(i, 7 | 8 | 30 | 31 | 38 | 39 | 40) {
            b.expr = body_id;
            binding(&p, &b);
        }
    }
    let mut q = contract::compile(
        &std::fs::read_to_string(fixtures.join("declared-source.contract")).unwrap(),
    )
    .unwrap();
    query_boundaries(&q);
    order_boundaries(&q);
    let read = body(&mut q, &[8, 0, 0, 0, 0, 40]);
    let empty = body(&mut q, &[40]);
    let start = q.args.len() as u32;
    q.args
        .extend([ArgsRow { expr: read }, ArgsRow { expr: empty }]);
    q.resources[1].each = ArgsRange { start, len: 2 };
    plan(&q);
    q.resource_pages.push(ResourcePagesRow {
        resource: ResourcesId(0),
        cursor_ty: TypesId(0),
        query_key_expr: empty,
        next_expr: empty,
        max_pages: 4,
    });
    let page = body(&mut q, &[53, 1, 0, 0, 0, 40]);
    q.resource_pages[0].query_key_expr = page;
    start_order_cases(&q);
    plan(&q);
}
// Perturb one declaration field at a time. Keep the action and its
// imported alias reachable, including at the exact schema prefix.
fn clipboard_variants(p: &Plan) {
    for i in 0..15 {
        let mut q = p.clone();
        match i {
            0 => q.modules[0].send = false,
            1 => q.modules[0].extension = StrId(13),
            2 => q.modules[0].package = StrId(1),
            3 => q.modules[0].declared = StrId(11),
            4 => q.strings.set(14, "schema:core"),
            5 => q.strings.set(14, "schema:core:"),
            6 => q.strings.set(14, "schema:Core:"),
            7 => q.sources[0].params.len = 0,
            8 => q.sources[0].ty = TypesId(2),
            9 => q.source_params[0].ty = TypesId(2),
            10 => q.types[1].fields.len = 0,
            11 => q.fields[0].name = StrId(9),
            12 => q.fields[0].ty = TypesId(0),
            13 => q.strings.set(0, "renamed!"),
            _ => q.handlers.clear(),
        }
        let mut t = Tables::new(&q);
        t.name("alias");
        t.module(&q.modules[0]);
        start(&t, &q);
        predicate(1, api::clipboard_module(&q, &q.modules[0]));
        predicate(2, api::clipboard_command(&q, "alias"));
        predicate(3, api::clipboard_writer_required(&q));
    }
}

fn wake_case(p: &Plan) {
    start(&Tables::new(p), p);
    predicate(27, api::never_wakes(p));
    let ids = api::app_source_names(p)
        .map(|s| sid(p, s))
        .collect::<Vec<_>>();
    result(26, 0, 0, true, &ids);
    result(26, 0, 1, api::has_app_sources(p), &[]);
}

// Observe K's ordered canonical IDs before the Rust adapter materializes a set.
// A final unpaired name sorts first, or repeats an earlier unselected name.
fn merge_boundaries(sample: &Plan) {
    for n in [1u32, 2, 3, 4, 5, 8, 9, 16, 17] {
        for duplicate in [false, true] {
            let mut p = Plan::default();
            let mut stream = Vec::new();
            for i in 0..n {
                let key = if duplicate && i + 1 == n { n } else { n - i };
                p.strings.push(format!("{key:02}"));
                let mut r = sample.resources[0].clone();
                r.source = StrId(0);
                r.name = StrId(i);
                r.args = ArgsRange::default();
                r.each = ArgsRange::default();
                r.gate = ArgsRange::default();
                p.resources.push(r);
                if !duplicate || i != 0 || n == 1 {
                    stream.push(8);
                    stream.extend(i.to_le_bytes());
                }
            }
            stream.push(40);
            let c = body(&mut p, &stream);
            let mut t = Tables::new(&p);
            t.codes([c].into_iter());
            start(&t, &p);
            let names = api::surface_resource_reads(&p, [c].into_iter());
            let ids: Vec<_> = names.iter().map(|name| sid(&p, name)).collect();
            result(28, 0, 0, true, &ids);
        }
    }
}

fn query_boundaries(sample: &Plan) {
    merge_boundaries(sample);
    let mut p = Plan::default();
    p.types.push(TypesRow {
        kind: TypeKind::Unit,
        name: StrId(0),
        elem: None,
        fields: FieldsRange::default(),
    });
    p.strings.extend(
        [
            "ordinary",
            "startActivity",
            "endActivity",
            "updateActivity",
            "updateActivitY",
            "exactTime",
            "exactMIDI",
            "exactAccount",
            "exactViewport",
        ]
        .into_iter()
        .map(String::from),
    );
    for i in 0..p.strings.len() {
        let mut q = p.clone();
        q.sources.push(SourcesRow {
            name: StrId(i as u32),
            ty: TypesId(0),
            params: SourceParamsRange::default(),
        });
        wake_case(&q);
        q.fetches.push(FetchesRow {
            source: SourcesId(0),
            method: StrId(0),
            url: StrId(0),
            origin: StrId(0),
            params: FetchPartsRange::default(),
            headers: FetchPartsRange::default(),
            body: StrId(0),
            document: StrId(0),
            pointer: StrId(0),
        });
        wake_case(&q);
        let mut q = p.clone();
        action(&mut q, &[41, 0, 0, 0, 0, i as u8, 0, 0, 0, 0, 0, 40]);
        wake_case(&q);
        let mut q = p.clone();
        let mut r = sample.resources[0].clone();
        r.name = StrId(0);
        r.source = StrId(i as u32);
        r.args = ArgsRange::default();
        r.each = ArgsRange::default();
        r.gate = ArgsRange::default();
        r.reader = false;
        q.resources.push(r);
        wake_case(&q);
        q.resources[0].reader = true;
        wake_case(&q);
    }
    for mode in [
        MutationMode::Newest,
        MutationMode::Parallel,
        MutationMode::Queue,
    ] {
        let mut q = p.clone();
        action(&mut q, &[40]);
        q.mutations.push(MutationsRow {
            name: StrId(0),
            slot: SlotsId(0),
            ty: TypesId(0),
            refreshes: MutationRefreshesRange::default(),
            then: None,
            mode,
        });
        wake_case(&q);
        q.mutations[0].then = Some(ActionsId(0));
        wake_case(&q);
    }
    for id in [75, 76, 77, 110, 111, 112] {
        let mut q = p.clone();
        let expr = body(&mut q, &[1, 0, 40]);
        q.bindings.to_mut().push(BindingsRow {
            kind: BindingKind::Style,
            id,
            expr,
            written: false,
        });
        wake_case(&q);
    }
    let mut q = sample.clone();
    q.resources[0].name = StrId(q.strings.len() as u32);
    q.strings.push(q.str(StrId(0)).to_owned());
    let read = body(&mut q, &[8, 0, 0, 0, 0, 40]);
    let mut t = Tables::new(&q);
    t.codes([read].into_iter());
    start(&t, &q);
    let reads = api::surface_resource_reads(&q, [read].into_iter());
    result(
        28,
        0,
        0,
        true,
        &reads.iter().map(|s| sid(&q, s)).collect::<Vec<_>>(),
    );
    for names in [["z", "a"], ["a", "z"], ["x", "x"], ["é", "a"]] {
        let mut q = sample.clone();
        for (i, name) in names.into_iter().enumerate() {
            q.resources[i].name = StrId(q.strings.len() as u32);
            q.strings.push(format!("audit-{name}!"));
        }
        let both = body(&mut q, &[8, 0, 0, 0, 0, 8, 1, 0, 0, 0, 40]);
        let pending = body(&mut q, &[43, 0, 0, 0, 0, 40]);
        let current = body(&mut q, &[53, 1, 0, 0, 0, 40]);
        for codes in [
            vec![both],
            vec![pending, both],
            vec![both, current],
            vec![both, both],
        ] {
            let mut t = Tables::new(&q);
            t.codes(codes.iter().copied());
            start(&t, &q);
            let reads = api::surface_resource_reads(&q, codes.into_iter());
            result(
                28,
                0,
                0,
                true,
                &reads.iter().map(|s| sid(&q, s)).collect::<Vec<_>>(),
            );
        }
    }
}

fn order_result(flags: u32, answer: Result<(Vec<usize>, Vec<usize>), &'static str>) {
    let mut words = Vec::new();
    if let Ok((sorted, joins)) = &answer {
        words.push(sorted.len() as u64);
        words.extend(joins.iter().chain(sorted).map(|i| *i as u64));
    }
    result(5, flags, 0, answer.is_ok(), &words);
}

fn order_boundaries(sample: &Plan) {
    for op in [8, 43, 45, 50, 53, 56, 57, 58, 59, 60] {
        let mut p = sample.clone();
        let read = body(&mut p, &[op, 1, 0, 0, 0, op, 1, 0, 0, 0, 40]);
        let start = p.args.len() as u32;
        p.args.push(ArgsRow { expr: read });
        let range = ArgsRange { start, len: 1 };
        if op == 8 {
            let mut only = p.clone();
            only.resources[0].gate = range;
            start_order_cases(&only);
            only.resources[0].gate = ArgsRange::default();
            only.resources[0].args = range;
            start_order_cases(&only);
            only.resources[0].args = ArgsRange::default();
            only.resources[0].each = range;
            start_order_cases(&only);
            for _ in 0..2 {
                only.derives.push(DerivesRow {
                    name: StrId(0),
                    body: read,
                    ty: TypesId(0),
                    owner: None,
                    unsettled: false,
                });
            }
            plan(&only);
            start_order_cases(&only);
        }
        p.resources[0].each = range;
        p.resources[0].args = range;
        p.resources[0].gate = range;
        start_order_cases(&p);
    }
}

fn start_order_cases(p: &Plan) {
    start(&Tables::new(p), p);
    order_result(0, code::derive_order::<false, 0>(p, false));
    order_result(1, code::derive_order::<true, 0>(p, false));
    order_result(3, code::derive_order::<true, 0>(p, true));
    order_result(
        PAGINATED | 3,
        code::derive_order::<true, PAGINATED>(p, true),
    );
}
