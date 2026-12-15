// Included in the reference harvest module, never in the replacement.
struct ReaderCases {
    runs: [usize; 17],
    nonempty: [usize; 17],
    reply: Vec<u8>,
}
impl ReaderCases {
    fn compare(&mut self, op: usize, data: &[u8], diagnostics: &[LowerError], bytes: &[u8]) {
        let case = self.runs[op];
        let n = loop {
            let result =
                wl_ffi::cl_warnings_layout(data, u32::try_from(op).unwrap(), &mut self.reply);
            let n = result.unwrap_or_else(|e| panic!("op {op} case {case} {e:?} {}", hex(data)));
            if n != u32::MAX {
                break n as usize;
            }
            self.reply
                .resize(self.reply.len().checked_mul(2).unwrap(), 0);
        };
        assert!(
            n <= self.reply.len(),
            "op {op} case {case} refused {}",
            hex(data)
        );
        let mut rest = &self.reply[..n];
        for e in diagnostics {
            let size = 28 + e.message.len();
            let at = e.span;
            let word_at = |j| u32::from_le_bytes(rest[j..j + 4].try_into().unwrap());
            assert!(
                rest.len() >= size
                    && word_at(0) as usize == size
                    && IDS.get(word_at(4) as usize) == Some(&e.id)
                    && [word_at(8), word_at(12), word_at(16), word_at(20)]
                        == [at.line, at.col, at.end_col, at.source_id]
                    && data.get(48 * word_at(24) as usize + 20..48 * word_at(24) as usize + 36)
                        == Some(&rest[8..24])
                    && &rest[28..size] == e.message.as_bytes(),
                "op {op} case {case} input {} expected {e:?} got {}",
                hex(data),
                hex(rest)
            );
            rest = &rest[size..];
        }
        assert_eq!(rest, bytes, "op {op} case {case} input {}", hex(data));
        self.runs[op] += 1;
        self.nonempty[op] += usize::from(n != 0);
    }
}
fn draw(seed: &mut u64) -> usize {
    *seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    (*seed >> 32) as usize
}
fn pick<'a>(seed: &mut u64, values: &[&'a str]) -> &'a str {
    values[draw(seed) % values.len()]
}
fn drag_order(class: &[Attr], attrs: &[Attr]) -> Vec<Attr> {
    class
        .iter()
        .chain(attrs.iter().filter(|a| a.name != "class"))
        .cloned()
        .collect()
}
#[test]
fn generated_readers() {
    const SEED: u64 = 0x5eeda0d1;
    let mut seed = SEED;
    let mut cases = ReaderCases {
        runs: [0; 17],
        nonempty: [0; 17],
        reply: vec![0; 8192],
    };
    let mut out = Vec::new();
    let file=contract_syntax::parse("component App:\n  state items: number[] = [1]\n  action clear:\n    items = []\n  view:\n    text \"hi\"\n").unwrap();
    let mut c = contract_types::check(&file, crate::tags::style).unwrap();
    let lowered = TextStyles::new();
    let mut log = std::fs::File::create(std::env::var("WL_READERS").unwrap()).unwrap();
    writeln!(log, "seed {SEED}").unwrap();
    for count in [1_000, 4_000, 16_000, 160_000] {
        let border = "1px ".repeat(count - 1) + "solid";
        let view = [node(
            "column",
            &[("width", "100%"), ("border", &border)],
            vec![],
            1,
        )];
        let mut t = Tree::new();
        t.view(&view);
        let data = t.finish();
        out.clear();
        let start = std::time::Instant::now();
        width::width_padding(&view, &[], &mut out);
        let rust = start.elapsed().as_nanos();
        let start = std::time::Instant::now();
        cases.compare(2, &data, &out, &[]);
        writeln!(log, "border {count} {rust} {}", start.elapsed().as_nanos()).unwrap();
        assert!(!out.is_empty());
    }
    cases.runs.fill(0);
    cases.nonempty.fill(0);
    for i in 1..=1_000_000u32 {
        let at = Span::at(i, 1, 7, 3);
        let mut tokens = String::new();
        for j in 0..draw(&mut seed) % 8 {
            if j > 0 {
                tokens.push_str(pick(
                    &mut seed,
                    &[
                        " ", "\t", "\n", "\u{85}", "\u{a0}", "\u{2003}", "\u{200b}", "\u{3000}",
                    ],
                ));
            }
            tokens.push_str(pick(
                &mut seed,
                &[
                    "0", "1px", "0.1%", "+1", "-.2em", "1rem", "0px", "inf", "NaN", "1e400",
                    "1e-400", "solid", "hidden", "ridge", "none", "double", "red", "dotted", "px",
                    "0.1px", "١px", "\0",
                ],
            ));
        }
        let length = format!(
            "{}{}",
            draw(&mut seed) % 500,
            pick(
                &mut seed,
                &["", "px", "%", "rem", "em", "vh", "vw", " px", "ch", "\n", "e-1px"]
            )
        );
        let width = pick(
            &mut seed,
            &[
                "100%", "1e2%", "100%%", " 100 % ", "100.%", "+100%", &length,
            ],
        );
        let display = pick(
            &mut seed,
            &[
                "block",
                " FLEX ",
                "flex",
                "grid",
                "flow-root",
                "none",
                "unset",
                "inline-flex",
                "@x",
                "",
            ],
        );
        let direction = pick(
            &mut seed,
            &[
                "column",
                "column-reverse",
                "row",
                "row-reverse",
                "unset",
                "@x",
                " column ",
            ],
        );
        let prop = pick(
            &mut seed,
            &[
                "padding",
                "padding-left",
                "padding-inline",
                "padding-right",
                "border",
                "border-inline",
                "border-left",
            ],
        );
        let mut attrs = vec![
            attr("width", width),
            attr(prop, &tokens),
            attr("display", display),
            attr("flex-direction", direction),
        ];
        if i % 7 == 0 {
            attrs[1].written = false;
        }
        if i % 11 == 0 {
            attrs[1].value = Expr::Number(
                [0., -1., 1., f64::NAN, f64::INFINITY][draw(&mut seed) % 5],
                at,
            );
        }
        if i % 5 == 0 {
            attrs.push(attr(
                "padding",
                pick(&mut seed, &["#0", "#1", "@dynamic", &tokens]),
            ));
        }
        if i % 3 == 0 {
            attrs.push(attr(
                "class",
                pick(&mut seed, &["@Card", "@Missing", "unknown"]),
            ));
        }
        let tag = pick(
            &mut seed,
            &["column", "row", "box", "scroll", "list", "section"],
        );
        let view = [element(tag, attrs.clone(), vec![], i)];
        let mut t = Tree::new();
        t.view(&view);
        out.clear();
        width::width_padding(&view, &[], &mut out);
        cases.compare(2, &t.finish(), &out, &[]);

        let defaults = [
            (StyleId::Display, "flex"),
            (StyleId::FlexDirection, "column"),
        ];
        let answer = match width::horizontal_flex(&defaults, &attrs) {
            None => 0,
            Some(false) => 1,
            Some(true) => 2,
        };
        cases.compare(13, &Tree::axis(&defaults, &attrs).finish(), &[], &[answer]);
        let style = StyleDecl {
            name: "Card".into(),
            base: None,
            params: vec![],
            reduced_motion: vec![],
            span: at,
            attrs: vec![attr("width", &length)],
        };
        let styles = std::slice::from_ref(&style);
        attrs.push(attr(&format!("custom-{i}"), &length));
        let input: Vec<_> = attrs.iter().collect();
        let (tree, refs) = Tree::refs(&input, styles, "");
        let resolved = width::rows(&attrs, styles);
        let mut bytes = vec![u8::from(resolved.is_some())];
        for a in resolved.unwrap_or_default() {
            bytes.extend(
                u32::try_from(refs.iter().position(|v| std::ptr::eq(*v, a)).unwrap())
                    .unwrap()
                    .to_le_bytes(),
            );
        }
        cases.compare(14, &tree.finish(), &[], &bytes);
        let key = pick(
            &mut seed,
            &["width", prop, "display", "padding", "class", &tokens],
        );
        let (tree, _) = Tree::refs(&input, &[], key);
        let index = width::last(&input, key).map(|a| {
            u32::try_from(input.iter().rposition(|v| std::ptr::eq(*v, a)).unwrap())
                .unwrap()
                .to_le_bytes()
        });
        cases.compare(
            15,
            &tree.finish(),
            &[],
            index.as_ref().map_or(&[], |v| v.as_slice()),
        );
        // Distinct line numbers encode source ordinals. Ask the original
        // transform_drag::rows for the sequence, including class elision.
        let mut direct = attrs.clone();
        let mut inherited = style.clone();
        inherited.attrs = vec![attr("rotate", "#15"), attr("scale", "#1")];
        if i % 2 == 0 {
            inherited.attrs.truncate(1);
        }
        if i % 3 == 0 {
            for a in &mut direct {
                if a.name == "class" {
                    *a = attr("class", "@Card");
                }
            }
        } else {
            inherited.attrs.clear();
        }
        for (index, a) in direct
            .iter_mut()
            .chain(inherited.attrs.iter_mut())
            .enumerate()
        {
            a.span = Span::point(u32::try_from(index + 1).unwrap(), 1);
        }
        let answer = transform_drag::oracle_rows(&direct, std::slice::from_ref(&inherited));
        let ordinals = answer
            .iter()
            .flat_map(|a| (a.span.line - 1).to_le_bytes())
            .collect::<Vec<_>>();
        cases.compare(
            16,
            &Tree::drag_input(&inherited.attrs, &direct).finish(),
            &[],
            &ordinals,
        );

        let gap = pick(&mut seed, &["#1", "#0", "@x", "normal", &length]);
        let view = [node(
            tag,
            &[
                ("display", display),
                ("gap", gap),
                (
                    "justify-content",
                    pick(
                        &mut seed,
                        &["start", "end", "normal", "inherit", "unset", "center"],
                    ),
                ),
                ("column-width", pick(&mut seed, &["auto", "none", &length])),
            ],
            vec![],
            i,
        )];
        let mut t = Tree::new();
        t.view(&view);
        out.clear();
        container::flex_on_block(&view, &[], &mut out);
        cases.compare(3, &t.finish(), &out, &[]);

        let scroll = node(
            "scroll",
            &[
                (
                    "flex",
                    pick(&mut seed, &["#0", "#1", "1 0 auto", "auto", "@f"]),
                ),
                (
                    "overflow-y",
                    pick(&mut seed, &["auto", "scroll", "hidden", "visible"]),
                ),
            ],
            vec![],
            i,
        );
        let wrap = node(
            "column",
            &[(
                pick(
                    &mut seed,
                    &["max-height", "height", "min-height", "flex-basis"],
                ),
                pick(&mut seed, &["auto", "none", "0", "50%", &length]),
            )],
            vec![scroll],
            i + 1,
        );
        let view = [node(
            "column",
            &[(
                "height",
                pick(&mut seed, &["100%", "100vh", "auto", &length]),
            )],
            vec![wrap],
            i + 2,
        )];
        let mut t = Tree::new();
        t.view(&view);
        out.clear();
        scroll_bound::scroll_grows(&view, &[], &mut out);
        cases.compare(4, &t.finish(), &out, &[]);

        let side = node(
            "text",
            &[(
                "width",
                pick(&mut seed, &["#48", "#49", "48px", "@x", &length]),
            )],
            vec![],
            i,
        );
        let view = [
            node("header", &[], vec![], 1),
            node(
                tag,
                &[],
                vec![side, node("list", &[("flex", "#1")], vec![], i + 1)],
                i + 2,
            ),
        ];
        let mut t = Tree::new();
        t.route(("view", &[]), &view, &[]);
        out.clear();
        fixed_beside::fixed_beside(("view", &[]), &view, &mut out);
        cases.compare(5, &t.finish(), &out, &[]);

        let text = node(
            "text",
            &[
                ("text", "hi"),
                (
                    "font-size",
                    pick(&mut seed, &["1rem", "1em", "12px", "inherit", &length]),
                ),
            ],
            vec![],
            i,
        );
        let view = [node(
            tag,
            &[(
                pick(&mut seed, &["width", "max-width", "min-width"]),
                &length,
            )],
            vec![text],
            i + 1,
        )];
        let mut t = Tree::new();
        t.view(&view);
        out.clear();
        width::text_px_width(&view, &[], &lowered, &mut out);
        cases.compare(7, &t.finish(), &out, &[]);

        let name = format!(
            "id{}{}",
            pick(&mut seed, &["é", "x", "", "\n", "🦀"]),
            draw(&mut seed) % 10000
        );
        let query = match i % 5 {
            0 => name.clone(),
            1 => name.to_ascii_uppercase(),
            2 => format!("{name}x"),
            3 => name.chars().skip(1).collect(),
            _ => tokens.clone(),
        };
        c.expanded.root.actions[0].body = vec![Stmt::Let {
            name: "x".into(),
            expr: Expr::Call(
                pick(&mut seed, &["frame", "measure", "rangeFrame", "Frame"]).into(),
                vec![Expr::Str(query, at)],
                at,
            ),
            span: at,
        }];
        c.expanded.root.view = vec![node(
            "view",
            &[("id", &name), ("testId", "hero")],
            vec![],
            i,
        )];
        out.clear();
        geometry::unnamed(&c, &mut out);
        cases.compare(6, &Tree::checked(&c, 6).finish(), &out, &[]);

        let idx = format!(
            "{}{}{}",
            pick(&mut seed, &["i", "aé", "", "n#p", "列"]),
            pick(&mut seed, &["#", "##", "", "#\n"]),
            draw(&mut seed)
        );
        let key = Expr::Ident(
            if i % 5 == 0 {
                "item".into()
            } else {
                idx.clone()
            },
            at,
        );
        c.expanded.root.view = vec![Node::Each {
            tag: 3,
            var: "item".into(),
            index: Some(idx),
            key,
            list: Expr::Ident("items".into(), at),
            body: vec![node(
                pick(&mut seed, &["view", "text", "input"]),
                &[(
                    pick(
                        &mut seed,
                        &["color", "tabindex", "-exact-animation", "overflow-x"],
                    ),
                    &length,
                )],
                vec![],
                i,
            )],
            span: at,
        }];
        let rows = rows::row_lookup(&c);
        cases.compare(8, &Tree::checked(&c, 8).finish(), &rows, &[]);

        let attr_expr = |name: &str, value| Attr {
            name: name.into(),
            value,
            written: true,
            span: at,
        };
        let pattern = |prefix: &str, suffix: &str, var: &str| {
            Expr::Template(
                vec![
                    TemplatePart::Text(prefix.into()),
                    TemplatePart::Expr(Expr::Ident(var.into(), at)),
                    TemplatePart::Text(suffix.into()),
                ],
                at,
            )
        };
        let inner = pattern("doc", "end", "x");
        let outer = pattern(
            pick(&mut seed, &["doc", "do", "x", "", &name]),
            pick(&mut seed, &["end", "nd", "z", "", &tokens]),
            "y",
        );
        let handle = element(
            "view",
            vec![
                attr_expr("transformDragFor", inner.clone()),
                attr("transformgeometry", "@foo"),
                attr("transformrelease", "@bar"),
            ],
            vec![],
            i,
        );
        let target = element("box", vec![attr_expr("id", inner)], vec![handle], i + 1);
        c.expanded.root.view = vec![
            element(
                "view",
                vec![attr_expr("id", outer)],
                vec![target.clone()],
                i + 2,
            ),
            target,
        ];
        out.clear();
        transform::owners(&c, &mut out);
        cases.compare(11, &Tree::checked(&c, 11).finish(), &out, &[]);

        let handle = node("view", &[("transformDragFor", &name)], vec![], i);
        let view = [node(
            "box",
            &[
                ("id", &name),
                (
                    pick(
                        &mut seed,
                        &[
                            "scale",
                            "padding",
                            "width",
                            "height",
                            "overflow",
                            "inset",
                            ":active scale",
                            "transform",
                        ],
                    ),
                    pick(
                        &mut seed,
                        &[
                            "#0",
                            "#1",
                            "#2",
                            "rotate(30deg)",
                            "100%",
                            "hidden",
                            "auto",
                            &length,
                        ],
                    ),
                ),
            ],
            vec![handle],
            i + 1,
        )];
        out.clear();
        transform_drag::check(&view, &[], &mut out);
        cases.compare(12, &Tree::drag(&view, &[], drag_order).finish(), &out, &[]);
        if i % 100_000 == 0 {
            writeln!(log, "completed {i}").unwrap();
        }
    }
    for op in [2, 3, 4, 5, 6, 7, 8, 11, 12, 13, 14, 15, 16] {
        writeln!(log, "op {op} {} {}", cases.runs[op], cases.nonempty[op]).unwrap();
        assert!(cases.nonempty[op] > 0, "op {op} never produced a reply");
    }
}
