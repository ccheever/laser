// The public input is a File. Generate owned subtrees before packing so
// every parent, including failing ones, is constructed through Rust types.
struct Seed(u32);
impl Seed {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }
    fn pick<T: Copy>(&mut self, values: &[T]) -> T {
        values[self.next() as usize % values.len()]
    }
    fn name(&mut self) -> &'static str {
        self.pick(&["", "x", "r", "m", "β", "q\n\0\u{1f}", "界", "e\u{301}"])
    }
    fn expr(&mut self) -> Expr {
        let n = self.name();
        match self.next() % 7 {
            0 => string(n),
            1 => id(n),
            2 => member("r", self.pick(&["ok", "err", "value"])),
            3 => test_out(
                "r",
                self.pick(&[
                    OutcomeVariant::Ok,
                    OutcomeVariant::Failed,
                    OutcomeVariant::Idle,
                    OutcomeVariant::Pending,
                ]),
            ),
            4 => Expr::Number(
                self.pick(&[
                    -0.0,
                    0.0,
                    1.0,
                    64.0,
                    65.0,
                    f64::INFINITY,
                    f64::from_bits(0xfff8000000000031),
                ]),
                sp(7),
            ),
            5 => Expr::None(sp(9)),
            _ => flag(),
        }
    }
    fn generate(&mut self, i: u32) -> File {
        let n = self.name();
        let mut f = file(vec![]);
        let mut nodes = vec![];
        match self.next() % 8 {
            0 => {
                let mut a = vec![attr("bind", id(n))];
                if self.next() % 2 == 0 {
                    a.push(attr(
                        "type",
                        string(self.pick(&["checkbox", "date", "text", "range", "time", "other"])),
                    ));
                }
                if self.next() % 3 == 0 {
                    a.push(attr(
                        self.pick(&["checked", "value", "input", "change"]),
                        self.expr(),
                    ));
                }
                if self.next() % 4 != 0 {
                    f.components[0].states.push(binding(n, self.expr()));
                }
                nodes.push(elem(
                    self.pick(&["input", "input", "textarea", "select", "text"]),
                    a,
                    vec![],
                ));
            }
            1 => {
                let lines = [0, 1, 20, 40];
                let mut a = vec![];
                match self.next() % 5 {
                    0 | 1 => {
                        let mut reach = attr(self.pick(&["reachend", "reach-margin"]), flag());
                        reach.span = Span::at(self.pick(&lines), self.pick(&[0, 13]), 15, 17);
                        a.push(reach);
                    }
                    2 => a.push(attr("virtualized", flag())),
                    _ => {}
                }
                if self.next() % 5 == 0 {
                    for line in [0, 20] {
                        nodes.push(at_section("empty", line, vec![Node::Hole(sp(9))]));
                    }
                } else {
                    for _ in 0..1 + self.next() % 5 {
                        let name = self.pick(&[
                            "empty",
                            "grid",
                            "rows",
                            "loading",
                            "loading-more",
                            "header",
                            "error",
                            "error-more",
                            "sticky",
                            "footer",
                            "other",
                        ]);
                        let value = Expr::Number(
                            self.pick(&[-1., -0., 0., 1., 1.5, 2., 63., 64., 65., f64::INFINITY]),
                            sp(11),
                        );
                        let mut columns = attr("columns", value);
                        columns.span = Span::at(self.pick(&lines), self.pick(&[0, 13]), 15, 17);
                        let body = if self.next() % 2 == 0 {
                            vec![each()]
                        } else {
                            vec![Node::Hole(sp(3))]
                        };
                        let mut section = at_section(name, self.pick(&lines), body);
                        if let Node::Section { attrs, when, .. } = &mut section {
                            attrs.push(columns);
                            if self.next() % 4 == 0 {
                                *when = Some(self.expr());
                            }
                        }
                        nodes.push(section);
                    }
                }
                nodes = vec![elem("list", a, nodes)];
            }
            2 => {
                let key = self.pick(&[
                    "x",
                    ":hover color",
                    "opacity",
                    "font-size",
                    ":focus-visible x",
                ]);
                let a = style("A", vec![attr(key, self.expr())]);
                let mut b = style("B", vec![attr(key, self.expr())]);
                b.base = self
                    .pick(&[None, Some("A"), Some("missing"), Some("B")])
                    .map(String::from);
                if self.next() % 2 == 0 {
                    b.reduced_motion.push(attr(key, self.expr()));
                }
                f.styles = vec![a, b];
                let e = if self.next() % 2 == 0 {
                    tern(id("A"), id("B"))
                } else {
                    id("B")
                };
                nodes.push(elem("view", vec![attr(STYLE_LIST_ATTR, e)], vec![]));
            }
            3 => {
                let mut r = res("r", "fetch", named("Shape"));
                if self.next() % 2 == 0 {
                    r.gate = Some(self.expr());
                }
                let c = &mut f.components[0];
                c.resources.push(r);
                c.derives.push(binding(
                    n,
                    Expr::Let {
                        name: n.into(),
                        value: Box::new(self.expr()),
                        body: Box::new(self.expr()),
                        span: sp(5),
                    },
                ));
                nodes.push(each());
            }
            4 => {
                f.names.vnext_mut().fragments.insert(
                    ("A".into(), "F".into()),
                    FragmentDecl {
                        name: "F".into(),
                        params: if self.next() % 2 == 0 {
                            vec![param(n)]
                        } else {
                            vec![]
                        },
                        body: if self.next() % 5 == 0 {
                            vec![elem("F", vec![], vec![])]
                        } else {
                            vec![Node::Children { span: sp(3) }]
                        },
                        span: sp(4),
                    },
                );
                nodes.push(elem(
                    "F",
                    vec![attr(self.name(), self.expr())],
                    vec![elem(n, vec![], vec![])],
                ));
            }
            5 => {
                f.components[0].resources.push(res(
                    "r",
                    self.pick(&["exactAccount", "exactTime", "bad"]),
                    TypeExpr::Infer(sp(11)),
                ));
                f.names.vnext_mut().app = Some(AppDecl {
                    root: self.pick(&["A", n]).into(),
                    capabilities: vec![],
                    span: sp(1),
                });
            }
            6 => {
                nodes.push(Node::WithStyle {
                    attrs: vec![attr(
                        self.pick(&["color", "font-weight", "accent-color", "bad"]),
                        self.expr(),
                    )],
                    body: vec![Node::Empty(sp(1))],
                    span: sp(2),
                });
            }
            _ => nodes.push(elem(n, vec![attr("v", self.expr())], vec![])),
        }
        let depth = if i % 32768 == 0 { 48 } else { self.next() % 4 };
        for _ in 0..depth {
            nodes = vec![elem(self.name(), vec![], nodes)];
        }
        let c = &mut f.components[0];
        c.view = nodes;
        c.span = Span::at(i, self.next(), u32::MAX, self.next());
        f
    }
}
fn generated() {
    const SEED: u32 = 0x44c0ffee;
    let mut random = Seed(SEED);
    let mut comparisons = 0u32;
    let mut errors = 0u32;
    for i in 0..1_000_000 {
        let f = random.generate(i);
        let (w, e, root, err) = pair(&f);
        let (out, s) = invoke(&w).unwrap();
        let d = e.document();
        if s[5] != root
            || s[6] != err
            || d.rows != out.rows
            || d.cells != out.cells
            || d.ranges != out.ranges
            || d.edges != out.edges
            || d.bytes != out.bytes
        {
            eprintln!("generated mismatch seed {SEED} index {i} input {f:#?}");
            std::fs::write("first-difference.bin", w.packed()).unwrap();
            panic!("generated differential mismatch");
        }
        comparisons += 1;
        errors += u32::from(err != u32::MAX);
    }
    println!("seed {SEED} generated {comparisons} errors {errors} mismatches 0");
}
