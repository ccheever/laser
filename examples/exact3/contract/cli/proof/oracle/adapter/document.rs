use super::{packet::Packet, queries};
use contract_syntax::{Component, Expr, Node, Owner, Param, Stmt, TypeExpr};
use contract_types::{ComponentTypes, Ty};

impl Packet<'_> {
    fn stmts(&self, v: &[Stmt]) -> u64 {
        self.seq(v.iter().map(|s| {
            self.at(
                match s {
                    Stmt::Let { name, expr, .. } => self.row(40, &[self.s(name), self.expr(expr)]),
                    Stmt::Assign { target, expr, .. } => {
                        self.row(41, &[self.s(target), self.expr(expr)])
                    }
                    Stmt::Command { name, args, .. } => self.row(
                        42,
                        &[
                            self.s(name),
                            self.seq(
                                command_args(name, args)
                                    .iter()
                                    .map(|a| a.map_or(0, |e| self.expr(e))),
                            ),
                        ],
                    ),
                    Stmt::Send {
                        target,
                        source,
                        args,
                        ..
                    } => self.row(43, &[self.s(target), self.s(source), self.exprs(args)]),
                    Stmt::Refresh { target, .. } => self.row(44, &[self.s(target)]),
                    Stmt::More { .. } | Stmt::Retry { .. } => self.row(45, &[]),
                    Stmt::If {
                        cond,
                        then,
                        otherwise,
                        ..
                    } => self.row(
                        46,
                        &[self.expr(cond), self.stmts(then), self.stmts(otherwise)],
                    ),
                    Stmt::Match {
                        subject,
                        some,
                        none,
                        ..
                    } => self.row(
                        47,
                        &[
                            self.expr(subject),
                            self.s(&some.0),
                            self.stmts(&some.1),
                            self.stmts(none),
                        ],
                    ),
                    Stmt::Call { action, args, .. } => {
                        self.row(48, &[self.s(action), self.exprs(args)])
                    }
                    Stmt::MatchArms { .. } => self.row(49, &[]),
                },
                s.span(),
            )
        }))
    }
    fn nodes(&self, v: &[Node]) -> u64 {
        self.seq(v.iter().map(|n| {
            self.at(
                match n {
                    Node::Element {
                        tag,
                        positional,
                        attrs,
                        children,
                        ..
                    } => self.row(
                        50,
                        &[
                            self.s(tag),
                            self.exprs(positional),
                            self.seq(attrs.iter().map(|a| {
                                // Attribute target 3 carries the event name as bytes.
                                let (text, nodes) = project_value(&a.value);
                                let index =
                                    queries::cl_tags_attr_valued(a.name.as_bytes(), &text, &nodes)
                                        .unwrap();
                                let mut data = [0; 256];
                                let n = queries::cl_tags_entry(index, &mut data).unwrap();
                                let event = if n != u32::MAX && n > 0 && data[0] == 3 {
                                    self.s(std::str::from_utf8(&data[1..n as usize]).unwrap())
                                } else {
                                    0
                                };
                                self.at(
                                    self.row(57, &[self.s(&a.name), self.expr(&a.value), event]),
                                    a.span,
                                )
                            })),
                            self.nodes(children),
                        ],
                    ),
                    Node::Use {
                        name,
                        args,
                        children,
                        ..
                    } => self.row(
                        51,
                        &[
                            self.s(name),
                            self.seq(
                                args.iter()
                                    .map(|a| self.pair(self.s(&a.name), self.expr(&a.value))),
                            ),
                            self.nodes(children),
                        ],
                    ),
                    Node::Children { .. } => self.row(52, &[]),
                    Node::When {
                        tag,
                        cond,
                        then,
                        otherwise,
                        ..
                    } => self.row(
                        53,
                        &[
                            *tag as u64,
                            self.expr(cond),
                            self.nodes(then),
                            self.nodes(otherwise),
                        ],
                    ),
                    Node::Each {
                        tag,
                        var,
                        index,
                        list,
                        key,
                        body,
                        ..
                    } => self.row(
                        54,
                        &[
                            *tag as u64,
                            self.s(var),
                            index.as_deref().map_or(0, |i| self.s(i)),
                            self.expr(list),
                            self.expr(key),
                            self.nodes(body),
                        ],
                    ),
                    Node::Match {
                        tag,
                        subject,
                        some,
                        none,
                        ..
                    } => self.row(
                        55,
                        &[
                            *tag as u64,
                            self.expr(subject),
                            self.s(&some.0),
                            self.nodes(&some.1),
                            self.nodes(none),
                        ],
                    ),
                    _ => self.row(56, &[]),
                },
                n.span(),
            )
        }))
    }
    fn props(&self, v: &[Param]) -> u64 {
        self.seq(v.iter().map(|p| {
            let ty =
                p.ty.as_ref()
                    .and_then(|t| self.checked.types.shapes.resolve(t).ok());
            self.row(
                61,
                &[
                    self.s(&p.name),
                    self.ty(&ty.unwrap_or(Ty::Unknown)),
                    p.ty.is_some() as u64,
                    match &p.ty {
                        Some(TypeExpr::Named(n, _)) => self.s(n),
                        _ => 0,
                    },
                ],
            )
        }))
    }
    fn params(&self, ps: &[Param], ts: &[Ty]) -> u64 {
        self.seq(
            ps.iter().enumerate().map(|(i, p)| {
                self.pair(self.s(&p.name), self.ty(ts.get(i).unwrap_or(&Ty::Unknown)))
            }),
        )
    }
    fn opt(&self, e: &Option<Expr>) -> u64 {
        e.as_ref().map_or(0, |e| self.expr(e))
    }
    fn tys(&self, v: &[Ty]) -> u64 {
        self.seq(v.iter().map(|t| self.ty(t)))
    }
    fn component(&self, c: &Component, ct: &ComponentTypes) -> u64 {
        let states = self.seq(c.states.iter().map(|s| {
            self.row(
                62,
                &[
                    self.s(&s.name),
                    self.expr(&s.expr),
                    c.persists(&s.name) as u64,
                ],
            )
        }));
        let derives = self.seq(c.derives.iter().enumerate().map(|(i, d)| {
            self.row(
                63,
                &[
                    self.s(&d.name),
                    self.ty(ct.derives.get(i).unwrap_or(&Ty::Unknown)),
                    self.expr(&d.expr),
                ],
            )
        }));
        let resources = self.seq(c.resources.iter().enumerate().map(|(i, r)| {
            self.at(
                self.row(
                    64,
                    &[
                        self.s(&r.name),
                        self.ty(&ct.resources[i]),
                        self.s(&r.source),
                        self.exprs(&r.args),
                        r.pages.is_some() as u64,
                        r.each.as_ref().map_or(0, |e| {
                            self.row(65, &[self.s(&e.item), self.expr(&e.list), self.opt(&e.key)])
                        }),
                        self.opt(&r.gate),
                        r.placeholder
                            .as_ref()
                            .map_or(0, |p| self.pair(self.s(&p.source), self.exprs(&p.args))),
                    ],
                ),
                r.span,
            )
        }));
        let mutations = self.seq(c.mutations.iter().enumerate().map(|(i, m)| {
            self.row(
                66,
                &[
                    self.s(&m.name),
                    self.ty(&ct.mutations[i]),
                    self.seq(m.refreshes.iter().map(|(s, _)| self.s(s))),
                    m.then.as_ref().map_or(0, |(s, _)| self.s(s)),
                    m.mode as u64,
                ],
            )
        }));
        let actions = self.seq(c.actions.iter().enumerate().map(|(i, a)| {
            self.row(
                67,
                &[
                    self.s(&a.name),
                    self.params(&a.params, ct.actions.get(i).map_or(&[], Vec::as_slice)),
                    self.stmts(&a.body),
                ],
            )
        }));
        let tasks = self.seq(c.tasks.iter().map(|t| {
            self.row(
                68,
                &[
                    self.s(&t.name),
                    t.kind as u64,
                    self.expr(&t.timer.0),
                    self.s(&t.timer.1),
                    self.opt(&t.gate),
                    self.opt(&t.key),
                    self.seq(
                        t.options
                            .iter()
                            .map(|(n, v, _)| self.pair(self.s(n), self.expr(v))),
                    ),
                ],
            )
        }));
        self.row(
            60,
            &[
                self.s(&c.name),
                self.props(&c.props),
                self.props(&c.injects),
                self.seq(
                    c.provides
                        .iter()
                        .map(|b| self.pair(self.s(&b.name), self.expr(&b.expr))),
                ),
                c.slot as u64,
                states,
                derives,
                resources,
                mutations,
                actions,
                tasks,
                self.nodes(&c.view),
                self.tys(&ct.slots),
            ],
        )
    }
    fn fields(&self, v: &[(String, Ty)]) -> u64 {
        self.seq(
            v.iter()
                .map(|(n, t)| self.row(72, &[self.s(n), self.ty(t)])),
        )
    }
    fn variants(&self) -> u64 {
        self.seq(
            self.checked
                .types
                .shapes
                .tagged_enums
                .iter()
                .map(|(name, vs)| {
                    self.pair(
                        self.s(name),
                        self.seq(
                            vs.iter()
                                .map(|(v, fs)| self.pair(self.s(v), self.fields(fs))),
                        ),
                    )
                }),
        )
    }
    fn tables(&self) -> [u64; 3] {
        let Some(st) = self.checked.types.shapes.strings.as_ref() else {
            return [0; 3];
        };
        let mut tags = vec![];
        let mut ends = vec![];
        for locale in st.tables.keys() {
            tags.extend(locale.as_bytes());
            ends.push(u32::try_from(tags.len()).unwrap());
        }
        let mut offsets = vec![0; ends.len() + 1];
        let mut formats = vec![0; ends.len().checked_mul(8192).unwrap()];
        let size =
            queries::cl_formats_records(&tags, &ends, &mut formats, &mut offsets[1..]).unwrap();
        assert_ne!(size, u32::MAX);
        let tables = self.seq(st.tables.iter().enumerate().map(|(i, (locale, texts))| {
            self.row(
                73,
                &[
                    self.s(locale),
                    self.seq(texts.iter().map(|(k, v)| self.pair(self.s(k), self.s(v)))),
                    if size == 0 {
                        0
                    } else {
                        self.s(std::str::from_utf8(
                            &formats[offsets[i] as usize..offsets[i + 1] as usize],
                        )
                        .unwrap())
                    },
                ],
            )
        }));
        [self.s(&st.base), (size != 0) as u64, tables]
    }
    pub fn document(&self, expanded: Option<&Component>, shared: bool) -> super::packet::Args {
        let checked = self.checked;
        let file = checked.file;
        let shapes = &checked.types.shapes;
        let types = &checked.types.components;
        let [base, formats, tables] = self.tables();
        // Preserve checker views in two runs. K handles shadowing and order.
        let payloads = shapes.tagged_enums.keys().filter_map(|n| {
            shapes
                .enum_record_fields(n)
                .map(|fields| self.row(71, &[self.s(n), self.fields(&fields)]))
        });
        let ordinary = shapes
            .map
            .iter()
            .map(|(name, fs)| self.row(71, &[self.s(name), self.fields(fs)]));
        let map = self.seq(payloads.chain(ordinary));
        let enums = self.variants();
        if shared {
            return self.finish(self.row(
                100,
                &[
                    0,
                    0,
                    map,
                    base,
                    formats,
                    tables,
                    0,
                    0,
                    0,
                    0,
                    self.thunks(),
                    enums,
                ],
            ));
        }
        let comps = match expanded {
            Some(c) => self.seq(std::iter::once(self.component(c, &types[0]))),
            None => self.seq(
                file.components
                    .iter()
                    .zip(types)
                    .map(|(c, t)| self.component(c, t)),
            ),
        };
        let fns = self.seq(file.fns.iter().map(|f| {
            let (params, ret) = &shapes.fns[&f.name];
            self.row(
                70,
                &[
                    self.s(&f.name),
                    self.params(&f.params, params),
                    self.ty(ret),
                    self.expr(&f.body),
                ],
            )
        }));
        let owners = self.seq(checked.expanded.owners.iter().map(|o| {
            self.row(
                69,
                &match o {
                    Owner::Root => [0, 0, 0],
                    Owner::Instance => [1, 0, 0],
                    Owner::Arm { tag, arm } => [2, *tag as u64, *arm as u64],
                },
            )
        }));
        let routes = self.seq(shapes.routes.iter().flat_map(|t| &t.routes).map(|r| {
            self.row(
                74,
                &[
                    self.s(&r.name),
                    self.s(&r.pattern),
                    r.parent.map_or(u32::MAX as u64, |p| p as u64),
                    r.tab as u64,
                    r.notfound as u64,
                ],
            )
        }));
        let declarations = self.seq(file.routes.iter().flat_map(|d| &d.rows).map(|r| {
            self.row(
                75,
                &[
                    self.s(&r.name),
                    self.seq(
                        r.query_params
                            .iter()
                            .map(|q| self.pair(self.s(&q.name), q.identity as u64)),
                    ),
                    r.presentation.as_deref().map_or(0, |p| self.s(p)),
                ],
            )
        }));
        let sources = self.seq(types[0].sources.iter().map(|(n, (ps, t))| {
            self.row(
                76,
                &[
                    self.s(n),
                    self.tys(ps),
                    self.ty(t),
                    queries::plan_runner_owned_source(n.as_bytes()).unwrap() as u64,
                ],
            )
        }));
        let records = self.seq(file.shapes.iter().map(|s| self.s(&s.name)));
        let roster = self.seq(exact_plan::Stdlib::ALL.iter().map(|f| {
            self.pair(
                self.s(f.name()),
                self.seq(
                    f.params()
                        .iter()
                        .chain([&f.returns()])
                        .map(|s| self.ty(&Ty::from_roster(s))),
                ),
            )
        }));
        let meta = self.row(77, &[owners, declarations, roster]);
        self.finish(self.row(
            100,
            &[
                fns,
                comps,
                map,
                base,
                formats,
                tables,
                file.routes.as_ref().map_or(0, |r| self.s(&r.slot)),
                routes,
                sources,
                records,
                meta,
                enums,
            ],
        ))
    }
}

// Adapt the lower group's commands.rs borrow projection.
fn command_args<'e>(name: &str, args: &'e [Expr]) -> Vec<Option<&'e Expr>> {
    let mut text = vec![];
    let mut rows = vec![];
    let mut refs = vec![];
    for arg in args {
        let i = u32::try_from(refs.len()).unwrap();
        refs.push(arg);
        if let Expr::NamedArg(key, value, _) = arg {
            refs.push(value.as_ref());
            rows.extend([
                i,
                i + 1,
                u32::try_from(text.len()).unwrap(),
                u32::try_from(key.len()).unwrap(),
            ]);
            text.extend(key.as_bytes());
        } else {
            rows.extend([i, i, u32::MAX, 0]);
        }
    }
    let mut dst = vec![0; args.len() + 6];
    let n = queries::cl_expr_command_args(name.as_bytes(), &text, &rows, &mut dst).unwrap();
    dst[..n as usize]
        .iter()
        .map(|&i| refs.get(i as usize).copied())
        .collect()
}

// Adapt the tags group's expression projection without the unused span loan.
fn project_value(root: &Expr) -> (Vec<u8>, Vec<u32>) {
    let mut text = Vec::new();
    let mut nodes = Vec::new();
    let mut pending = vec![root];
    while let Some(expr) = pending.pop() {
        let start = u32::try_from(text.len()).unwrap();
        let kind = match expr {
            Expr::None(_) => 0,
            Expr::Str(word, _) => {
                text.extend_from_slice(word.as_bytes());
                1
            }
            Expr::Ident(..) => 2,
            Expr::Call(..) => 3,
            Expr::Ternary(_, yes, no, _)
            | Expr::Match {
                some: yes,
                none: no,
                ..
            } => {
                pending.extend([no.as_ref(), yes.as_ref()]);
                4
            }
            Expr::Let { body, .. } => {
                pending.push(body);
                5
            }
            _ => 6,
        };
        nodes.extend([kind, start, u32::try_from(text.len()).unwrap()]);
    }
    (text, nodes)
}
