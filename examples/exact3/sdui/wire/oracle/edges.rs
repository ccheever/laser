use super::*;

pub fn deep() {
    use FormulaExpr::*;
    for (long, count) in [(true, 0), (false, 5), (false, 0)] {
        let mut expr = Lit(ScalarValue::Number(1.));
        for _ in 0..5000 {
            expr = Unary(UnaryOp::Neg, Box::new(expr));
        }
        let name = if long { "x".repeat(65) } else { "x".into() };
        let f = Frame::Skeleton {
            skeleton_id: 1,
            version: 1,
            cells: vec![CellDef {
                name,
                init: ScalarValue::Bool(false),
            }],
            tables: vec![],
            calcs: vec![CalcDef {
                name: "c".into(),
                expr,
            }],
            series: vec![
                SeriesDef {
                    name: "s".into(),
                    from: Cell(0),
                    to: Cell(0),
                    max_points: 1,
                    x_expr: LoopVar,
                    y_expr: LoopVar
                };
                count
            ],
            nodes: vec![],
            style_ir: vec![],
        };
        let mut t = Tape::default();
        t.frame(&f);
        for p in [Profile::Sandboxed, Profile::FirstParty] {
            let ans = r::try_encode_frame(p, &f);
            record(28, p as u64, &t.data, &t.words, status(&ans), &[], &[]);
        }
    }
}

pub fn names() {
    for s in CANONICAL_WIDGET_NODE_KIND_NAMES
        .iter()
        .chain(RESERVED_UNRENDERED_KIND_NAMES)
        .chain(CANONICAL_NUM_FMT_NAMES)
        .chain(CANONICAL_CHART_MARKS)
        .chain(&[
            "",
            "unknown",
            "usd",
            "pct",
            "sqrt",
            "abs",
            "mod",
            "button!",
            "preview-car",
        ])
    {
        record(
            29,
            0,
            s.as_bytes(),
            &[],
            0,
            &[],
            &[
                node_kind_from_rendered_name(s).map_or(255, |x| x as u64),
                is_reserved_unrendered_kind_name(s) as u64,
                is_wire_container_name(s) as u64,
                chart_mark_from_name(s).unwrap_or(255) as u64,
                MathFn::from_name(s).map_or(255, |x| x as u64),
                NumFmt::from_name(s).map_or(255, |x| x as u64),
            ],
        );
    }
    for i in 0..=u8::MAX {
        let k = NodeKind::from_tag(i);
        record(
            30,
            i.into(),
            &[],
            &[],
            0,
            &[],
            &[
                k.map_or(255, |x| x as u64),
                k.is_some_and(NodeKind::is_reserved_unrendered) as u64,
                k.is_some_and(NodeKind::is_first_party_only) as u64,
                k.is_some_and(is_wire_container) as u64,
                NumFmt::from_tag(i).map_or(255, |x| x as u64),
            ],
        );
    }
    for v in [
        -0.499999999999,
        -0.5,
        0.125,
        1.2,
        1.23,
        1.001,
        1000.,
        1000000.,
        -1234567.89,
        1e15,
        12345.6,
    ] {
        for tag in [0, 1, 2, 4, 6, 9] {
            tap::format_number(v, NumFmt::from_tag(tag).unwrap());
        }
    }
    for x in [
        0.,
        1.,
        -0.,
        0.1,
        0.12,
        0.01,
        1e-6,
        1e-7,
        1e21,
        1e18,
        1e17,
        1.125,
        1.2345678901234567,
        1.5,
        2.,
        f64::MIN_POSITIVE,
        f64::INFINITY,
        f64::NAN,
        f64::MAX,
        f64::from_bits(1),
        -12.5,
    ] {
        record(
            31,
            x.to_bits(),
            &[],
            &[],
            0,
            format_canonical_json_number(x).as_bytes(),
            &[],
        );
    }
    for b in [
        &b"zzzzz"[..],
        b"SPT1",
        b"SPT1\x01",
        b"SPT1\x00.",
        b"SPT1\x00",
        b"SPT1\x01\x03\x00\x00\x00",
    ] {
        let _ = tap::StylePresetTable::decode(b);
    }
}

pub fn events() {
    let v = ScalarValue::Number(1.);
    let _ = tap::encode_widget_event_json(&[("a", &v), ("a", &v)]);
    let _ = tap::encode_widget_event_json(&[(
        "\"\\\x08\t\n\x0c\r\x01",
        &ScalarValue::Str("\x00\x1f".into()),
    )]);
    for n in [4089, 4090, 4091] {
        let _ = tap::encode_widget_event_json(&[(&"x".repeat(n), &v)]);
    }
    for (a, n) in [("", 0), ("foo", 0), ("a", 4096)] {
        let b = tap::encode_length_prefixed_event(a, &"x".repeat(n)).unwrap();
        let _ = tap::decode_length_prefixed_event(&b);
        for i in [0, 1, 2, 3, 4, 5, 6, b.len() - 1] {
            let _ = tap::decode_length_prefixed_event(&b[..i]);
        }
    }
}
fn read(p: Profile, raw: &[u8]) {
    let sandbox = p == Profile::Sandboxed;
    let mut q = if sandbox {
        DecodeBudget::sandboxed_widget()
    } else {
        DecodeBudget::first_party_remote()
    }
    .track();
    let _ = decode(raw, &mut q, sandbox, false);
}
fn check(f: Frame) {
    for p in [Profile::Sandboxed, Profile::FirstParty] {
        let _ = encode(p, &f, true);
        read(p, &r::encode_frame(p, &f));
    }
}
fn node() -> WireNode {
    WireNode {
        parent: u16::MAX,
        kind: NodeKind::Text,
        template_id: 0,
        style_rule: 0,
        attrs: vec![],
        action: NodeAction::None,
    }
}
fn tree(nodes: Vec<WireNode>, tables: Vec<StaticTable>, expr: Vec<FormulaExpr>) -> Frame {
    Frame::Skeleton {
        skeleton_id: 0,
        version: 0,
        cells: vec![CellDef {
            name: "c".into(),
            init: ScalarValue::Bool(true),
        }],
        tables,
        calcs: expr
            .into_iter()
            .enumerate()
            .map(|(i, expr)| CalcDef {
                name: i.to_string(),
                expr,
            })
            .collect(),
        series: vec![],
        nodes,
        style_ir: vec![],
    }
}
pub fn frames() {
    check(tree(
        vec![
            WireNode {
                style_rule: 1,
                ..node()
            },
            node(),
        ],
        vec![],
        vec![],
    ));
    for (count, idx) in [(4, 0), (5, 0), (1, 1)] {
        let mut f = tree(vec![], vec![], vec![]);

        if let Frame::Skeleton { series, .. } = &mut f {
            *series = vec![
                SeriesDef {
                    name: "s".into(),
                    from: FormulaExpr::Cell(idx),
                    to: FormulaExpr::Cell(0),
                    max_points: 1,
                    x_expr: FormulaExpr::LoopVar,
                    y_expr: FormulaExpr::LoopVar
                };
                count
            ]
        }
        if idx == 1 {
            let b = r::encode_frame(Profile::Sandboxed, &f);
            read(Profile::Sandboxed, &b[..b.len() - 7]);
        }
        check(f);
    }
    use FormulaExpr::*;
    use NodeAttr::*;
    for n in [16, 17, 18, 32, 33, 34] {
        check(tree(
            (0..n)
                .map(|i| WireNode {
                    parent: if i == 0 { u16::MAX } else { i - 1 },
                    ..node()
                })
                .collect(),
            vec![],
            vec![],
        ));
    }
    for parent in [0, 1, 65534] {
        check(tree(vec![WireNode { parent, ..node() }], vec![], vec![]));
    }
    let table = |cols, rows| StaticTable {
        name: "t".into(),
        cols: vec!["x".into(); cols],
        rows: vec![vec![ScalarValue::Bool(true); cols]; rows],
    };
    for (cols, rows) in [(0, 0), (1, 256), (1, 257), (8, 1), (9, 1)] {
        check(tree(vec![], vec![table(cols, rows)], vec![]));
    }
    for n in [4, 5] {
        check(tree(vec![], vec![table(1, 1); n], vec![]));
    }
    for n in [8, 9] {
        check(tree(
            vec![],
            vec![table(1, 1)],
            vec![
                TableCount {
                    table: 0,
                    col: 0,
                    op: BinaryOp::from_tag(11).unwrap(),
                    rhs: Box::new(Cell(0))
                };
                n
            ],
        ));
    }
    check(tree(
        vec![],
        vec![],
        vec![Interp(vec![
            InterpPart::Expr(Unary(UnaryOp::Neg, Box::new(Cell(0)))),
            InterpPart::Literal("!".into()),
        ])],
    ));
    check(tree(vec![], vec![], vec![Cell(0); 65]));
    for n in [32, 33] {
        check(tree(
            vec![],
            vec![],
            vec![Interp(vec![InterpPart::Literal(".".into()); n])],
        ))
    }
    for expr in [
        Calc(0),
        Calc(1),
        Cell(1),
        TableLookup {
            table: 0,
            col: 0,
            row_idx: Box::new(Cell(0)),
        },
        Math(MathFn::Abs, vec![]),
    ] {
        check(tree(vec![], vec![], vec![expr]));
    }
    for depth in [15, 16, 17, 18] {
        let mut x = Cell(0);
        for _ in 0..depth {
            x = Unary(UnaryOp::Neg, Box::new(x))
        }
        check(tree(vec![], vec![], vec![x]));
    }
    for attr in [
        NumericProp {
            prop: 1,
            value: f64::INFINITY,
        },
        NumericProp {
            prop: 1,
            value: -0.,
        },
        NumericProp {
            prop: 1,
            value: 1.5,
        },
        TextSink {
            sink: 5,
            expr: Cell(0),
        },
        TextSink {
            sink: 6,
            expr: Cell(0),
        },
        BindingCell(1),
        BindingCell(0),
        EachTable(0),
        VectorScene(vec![1]),
        DiagramSpec(vec![1]),
        MathAst(vec![1]),
    ] {
        let w = WireNode {
            attrs: vec![attr],
            ..node()
        };
        check(tree(vec![w.clone()], vec![], vec![]));
        check(Frame::AppendNode(w));
    }
    for kind in [
        NodeKind::ComponentIsland,
        NodeKind::Select,
        NodeKind::DeferredSlot,
    ] {
        check(Frame::AppendNode(WireNode { kind, ..node() }));
    }
    for keys in [vec!["x", "x"], vec!["x", "xy"], vec![""; 17]] {
        let action = NodeAction::Local {
            assignments: vec![],
            emit: Some((
                "e".into(),
                keys.into_iter().map(|x| (x.into(), Cell(0))).collect(),
            )),
        };
        check(tree(vec![WireNode { action, ..node() }], vec![], vec![]));
    }
    for targets in [vec![0], vec![1], vec![0, 0], vec![0; 5]] {
        let action = NodeAction::Local {
            assignments: targets
                .into_iter()
                .map(|target_cell| AssignOp {
                    target_cell,
                    expr: Cell(0),
                })
                .collect(),
            emit: None,
        };
        check(tree(vec![WireNode { action, ..node() }], vec![], vec![]));
    }
    for n in [16, 17] {
        check(Frame::AppendRow {
            table_idx: 0,
            values: vec![ScalarValue::Bool(true); n],
        });
        check(Frame::AppendNode(WireNode {
            attrs: vec![BindingCell(0); n],
            ..node()
        }));
    }
    for n in [256, 257] {
        check(Frame::Init {
            id: "i".into(),
            title: "x".repeat(n),
            envelope_digest: 0,
        });
    }
    for n in [1024, 1025, 4096, 4097] {
        check(Frame::WidgetEvent {
            action: "x".into(),
            payload_json: "y".repeat(n),
        });
    }
    for p in [Profile::Sandboxed, Profile::FirstParty] {
        let mut b = r::encode_frame(p, &Frame::Done { skeleton_id: 1 });
        b.push(3);
        read(p, &b);
        b[4] = 2;
        read(p, &b);
        let mut b = r::encode_frame(
            p,
            &Frame::AppendNode(WireNode {
                attrs: vec![BindingCell(0)],
                ..node()
            }),
        );
        for tag in [12, 255] {
            b[16] = tag;
            read(p, &b)
        }
        let mut b = r::encode_frame(
            p,
            &Frame::AppendRow {
                table_idx: 0,
                values: vec![ScalarValue::Bool(true)],
            },
        );
        *b.last_mut().unwrap() = 2;
        read(p, &b);
        let n = b.len();
        b[n - 2] = 3;
        read(p, &b);
        let cap = if p == Profile::Sandboxed {
            16384u32
        } else {
            65536
        };
        let mut f = tree(vec![], vec![], vec![]);
        if let Frame::Skeleton { style_ir, .. } = &mut f {
            *style_ir = vec![0; 1030]
        }
        for (frame, max, tail) in [
            (f, cap, 0),
            (
                Frame::AppendNode(WireNode {
                    attrs: vec![MathAst(vec![0; 1030])],
                    ..node()
                }),
                16384,
                1,
            ),
            (
                Frame::AppendNode(WireNode {
                    attrs: vec![VectorScene(vec![0; 1030])],
                    ..node()
                }),
                65536,
                1,
            ),
        ] {
            let mut raw = r::encode_frame(p, &frame);
            let pos = raw.len() - tail - 1034;
            for n in [max, max + 1, u32::MAX] {
                raw[pos..pos + 4].copy_from_slice(&n.to_le_bytes());
                read(p, &raw)
            }
        }
        let max = if p == Profile::Sandboxed {
            131072u32
        } else {
            1048576
        };
        for n in [max - 1, max, max + 1] {
            let mut d = tap::StreamDecoder::new(p);
            let _ = d.push(&n.to_le_bytes());
            let _ = d.finish();
        }
    }
    let frame = r::encode_frame(
        Profile::FirstParty,
        &Frame::WidgetEvent {
            action: "x".into(),
            payload_json: "y".repeat(1025),
        },
    );
    let mut stream = tap::StreamDecoder::new(Profile::FirstParty);
    let _ = stream.push(&(frame.len() as u32).to_le_bytes());
    let _ = stream.push(&frame);
    for cap in [3usize, 4] {
        let mut q = DecodeBudget::sandboxed_widget().track_with_strings(cap);
        let b = r::encode_frame(
            Profile::Sandboxed,
            &Frame::WidgetEvent {
                action: "ab".into(),
                payload_json: "{}".into(),
            },
        );
        let a = r::decode_x3wd(&b, &mut q);
        record(
            33,
            cap as u64,
            &b,
            &[],
            status(&a),
            &[],
            &[
                q.items_used() as u64,
                q.alloc_used() as u64,
                q.strings_used() as u64,
            ],
        );
    }
    let b = r::try_encode_frame(
        Profile::FirstParty,
        &Frame::AppendNode(WireNode {
            attrs: vec![VectorScene(vec![0; 65536])],
            ..node()
        }),
    )
    .unwrap();
    let mut q = DecodeBudget::first_party_remote().track();
    let f = r::decode_x3rs(&b, &mut q).unwrap();
    record(
        34,
        0,
        &b,
        &[],
        0,
        &r::encode_frame(Profile::FirstParty, &f),
        &[
            q.items_used() as u64,
            q.alloc_used() as u64,
            q.strings_used() as u64,
        ],
    );

    // Exercise both count words on successful and rejected checked encodes.
    for n in [2, 33] {
        let mut parts = vec![InterpPart::Literal("!".into()); n];
        parts[0] = InterpPart::Expr(Interp(vec![
            InterpPart::Literal("x".into()),
            InterpPart::Expr(Cell(0)),
        ]));
        let f = tree(vec![], vec![], vec![Interp(parts)]);
        assert_eq!(encode(Profile::Sandboxed, &f, true).is_ok(), n == 2);
    }
}

pub fn numeric() {
    use FormulaExpr::*;
    let g = r::WidgetCellGraph::build(vec![], vec![], vec![], vec![]).unwrap();
    let run = |op: u8, x: f64, y: f64, z: f64| {
        let n = match op {
            1 | 2 | 7 | 11 => 2,
            3 => 3,
            _ => 1,
        };
        let args = [x, y, z]
            .into_iter()
            .take(n)
            .map(|a| Lit(ScalarValue::Number(a)))
            .collect();
        let value = g.eval(&Math(MathFn::from_tag(op).unwrap(), args)).unwrap();
        let ScalarValue::Number(v) = value else {
            panic!()
        };
        record(
            35,
            op.into(),
            &[],
            &[x.to_bits(), y.to_bits(), z.to_bits()],
            0,
            &[],
            &[v.to_bits()],
        );
    };
    for op in 0..12 {
        for x in [
            -2.5,
            -1.,
            0.,
            1.,
            3.,
            1.5,
            f64::NAN,
            f64::MIN_POSITIVE,
            f64::from_bits(1),
        ] {
            run(op, x, 1., 2.)
        }
    }
    for (x, y) in [
        (0., 0.),
        (0., 2.),
        (2., 0.),
        (-2., 3.),
        (-2., 4.),
        (-2., 1.25),
        (-1., 3.),
        (2., 1024.),
        (2., 1025.),
        (2., -1075.),
        (2., -1076.),
        (0.5, 1e12),
        (3., 1e12),
        (2., -1e20),
        (1.000000000001, 1e12),
        (1.5, 2.1),
        (1.67, 8.),
        (1.3, 1.3),
        (1.1, 1.2),
        (1.3, 0.5),
        (1.5, 1.),
        (f64::MIN_POSITIVE, 1.),
        (f64::from_bits(1), 0.25),
    ] {
        run(7, x, y, 0.);
        run(11, x, y, 0.);
    }
    run(10, f64::from_bits(0xbe300000dc73fddc), 0., 0.);
    run(10, f64::from_bits(0x3ff0a2b2b248578f), 0., 0.);
    run(7, 2., f64::from_bits(0x3fe00000356793f1), 0.);
    for x in [
        0x3e300000ffffffff,
        0x3ff0a2b200000000,
        0x3ff0a2b2ffffffff,
        0x3ff3988e00000000,
        0x3ff3988effffffff,
    ] {
        let v = f64::from_bits(x);
        run(10, v, 0., 0.);
        run(10, -v, 0., 0.);
        for y in [0.2, 1.25, 2.6, 100., 1000., -2.5] {
            run(7, v, y, 0.)
        }
    }
    for (y, z) in [(2., 1.), (f64::NAN, 1.), (1., f64::NAN)] {
        run(3, 2., y, z)
    }
}

pub fn turns() {
    let _ = tap::WidgetCellGraph::build(
        vec![],
        vec![],
        vec![
            CalcDef {
                name: "a".into(),
                expr: FormulaExpr::Lit(ScalarValue::Bool(true)),
            },
            CalcDef {
                name: "b".into(),
                expr: FormulaExpr::Calc(1),
            },
        ],
        vec![],
    );
    use FormulaExpr::*;
    let num = |n| Lit(ScalarValue::Number(n));
    let calc = |expr| CalcDef {
        name: "c".into(),
        expr,
    };
    let cell = |init| CellDef {
        name: "a".into(),
        init,
    };
    let text = |n| ScalarValue::Str("x".repeat(n));
    let table = StaticTable {
        name: "t".into(),
        cols: vec!["v".into()],
        rows: vec![vec![ScalarValue::Number(1.)]],
    };
    let _ = tap::WidgetCellGraph::build(
        vec![],
        vec![table.clone()],
        vec![calc(TableLookup {
            table: 0,
            col: 1,
            row_idx: Box::new(num(0.)),
        })],
        vec![],
    );
    let _ = tap::WidgetCellGraph::build(vec![], vec![], vec![calc(num(1.)); 64], vec![]);
    let _ = tap::WidgetCellGraph::build(vec![], vec![], vec![calc(num(1.)); 65], vec![]);
    let _ = tap::WidgetCellGraph::build(
        vec![],
        vec![],
        vec![],
        vec![
            SeriesDef {
                name: "s".into(),
                from: num(0.),
                to: num(2.),
                max_points: 81,
                x_expr: LoopVar,
                y_expr: LoopVar
            };
            3
        ],
    );
    let _ = tap::WidgetCellGraph::build(
        vec![],
        vec![],
        vec![calc(Binary(
            BinaryOp::from_tag(0).unwrap(),
            Box::new(Ternary(
                Box::new(num(1.)),
                Box::new(num(3.)),
                Box::new(num(5.)),
            )),
            Box::new(num(7.)),
        ))],
        vec![],
    );
    let _ = tap::WidgetCellGraph::build(vec![cell(text(1025))], vec![], vec![], vec![]);
    let _ = tap::WidgetCellGraph::build(
        vec![],
        vec![],
        vec![calc(Interp(vec![InterpPart::Literal("x".repeat(257))]))],
        vec![],
    );
    let mut g = tap::WidgetCellGraph::build(
        vec![cell(text(1))],
        vec![table],
        vec![
            calc(Unary(UnaryOp::Not, Box::new(Cell(0)))),
            calc(TableCount {
                table: 0,
                col: 0,
                op: BinaryOp::Eq,
                rhs: Box::new(num(1.)),
            }),
            calc(Binary(
                BinaryOp::from_tag(10).unwrap(),
                Box::new(num(0.)),
                Box::new(num(1.)),
            )),
            calc(Binary(
                BinaryOp::from_tag(11).unwrap(),
                Box::new(num(1.)),
                Box::new(num(0.)),
            )),
        ],
        vec![],
    )
    .unwrap();
    for (target_cell, expr) in [
        (1, num(0.)),
        (0, LoopVar),
        (
            0,
            TableCount {
                table: 0,
                col: 0,
                op: BinaryOp::Eq,
                rhs: Box::new(num(1.)),
            },
        ),
        (0, Lit(text(1025))),
        (0, Lit(text(2))),
    ] {
        let _ = g.apply_assignments(&[AssignOp { target_cell, expr }]);
    }
    for n in [1024, 1025, 0] {
        let _ = g.set_cell(0, text(n));
        let _ = g.migrate_from(&[("a".into(), ScalarValue::Str("y".repeat(n)))]);
    }
    let mut g = tap::WidgetCellGraph::build(
        vec![cell(ScalarValue::Number(1.))],
        vec![],
        vec![],
        vec![SeriesDef {
            name: "s".into(),
            from: num(0.),
            to: num(2.),
            max_points: 2,
            x_expr: LoopVar,
            y_expr: LoopVar,
        }],
    )
    .unwrap();
    let _ = g.set_cell(0, ScalarValue::Number(-0.));
}
