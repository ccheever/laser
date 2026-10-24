//! Draft [inferred]: source-to-function translation. No generated body calls Eval.
//! @ref LLP 0002.000#p4-obligations-are-generated-modular-over-a-shallow-pure-embedding-and-composed-honestly — retain the deep terms only as validation witnesses
use super::*;

impl Emitter<'_> {
    pub(super) fn shallow_observation(&mut self, e: &Expr) -> Result<String> {
        Ok(match &e.kind {
            ExprKind::Binary { op: o, lhs, rhs } if !matches!(o, BinOp::And | BinOp::Or) => {
                format!(
                    "(Shallow.operands .{} {} {})",
                    op(*o),
                    self.expr(lhs)?,
                    self.expr(rhs)?
                )
            }
            _ => format!("(Shallow.predicate {})", self.expr(e)?),
        })
    }
    fn shallow_invariants(&mut self, spec: &LoopSpec) -> Result<String> {
        Ok(list(
            spec.invariants
                .iter()
                .map(|e| self.shallow_observation(e))
                .collect::<Result<Vec<_>>>()?,
        ))
    }
    fn shallow_measure(&mut self, spec: &LoopSpec) -> Result<String> {
        Ok(spec
            .decreases
            .as_ref()
            .map(|e| self.shallow_observation(e).map(|s| format!("(some {s})")))
            .transpose()?
            .unwrap_or_else(|| "none".into()))
    }
    fn shallow_place(&mut self, e: &Expr) -> Result<String> {
        self.place(e)?;
        Ok(match &e.kind {
            ExprKind::Path(p) => format!("(lookup {})", self.def(p.id, p.span)?.0),
            ExprKind::Index { base, index } => format!(
                "(Shallow.indexPlace {} {})",
                self.shallow_place(base)?,
                self.expr(index)?
            ),
            ExprKind::Field { base, name } => format!(
                "(do fieldPlace (← {}) {})",
                self.shallow_place(base)?,
                string(&name.name)
            ),
            _ => return refuse(e.span, "shallow place"),
        })
    }
    fn shallow_arg(&mut self, e: &Expr) -> Result<String> {
        let place = if self.place(e).is_ok() {
            format!("(some {})", self.shallow_place(e)?)
        } else {
            "none".into()
        };
        Ok(format!("⟨{}, {place}⟩", self.expr(e)?))
    }
    fn shallow_apply(&mut self, d: DefId, args: &[&Expr], span: Span) -> Result<String> {
        let info = self.tables.def(d);
        if info.kind == DefKind::Variant {
            let (family, tag, name) = self.variant(d, span)?;
            let xs = args
                .iter()
                .map(|e| self.expr(e))
                .collect::<Result<Vec<_>>>()?;
            return Ok(format!(
                "(Shallow.aggregate (.variant {} {tag} {}) {})",
                string(&family),
                string(&name),
                list(xs)
            ));
        }
        if let Some(b) = info.builtin.as_deref() {
            let b = match b {
                "view.len" => "list.len",
                "view.is_empty" => "list.is_empty",
                "view.get" => "list.get",
                "view.to_list" => "list.to_list",
                "derive.clone" | "list.clone" | "string.clone" | "bytes.clone" => "clone",
                b => b,
            };
            if !supported(b) {
                return refuse(span, format!("shallow library operation `{b}`"));
            }
            if matches!(b, "list.push" | "list.extend" | "list.pop") {
                let xs = args[1..]
                    .iter()
                    .map(|e| self.expr(e))
                    .collect::<Result<Vec<_>>>()?;
                return Ok(format!(
                    "(Shallow.mutate {} {} {})",
                    string(b),
                    self.shallow_place(args[0])?,
                    list(xs)
                ));
            }
            let mut xs = args
                .iter()
                .map(|e| self.expr(e))
                .collect::<Result<Vec<_>>>()?;
            if b == "int.try_from" {
                let Ty::Adt { args: ts, .. } = &self
                    .tables
                    .fn_sigs
                    .get(&d)
                    .ok_or_else(|| Refusal {
                        span,
                        message: "missing shallow function signature".into(),
                    })?
                    .ret
                else {
                    return refuse(span, "shallow conversion destination");
                };
                xs.insert(
                    0,
                    format!("(Shallow.lit (.int .{} 0))", self.int_kind(&ts[0], span)?),
                );
            }
            return Ok(format!("(Shallow.builtin {} {})", string(b), list(xs)));
        }
        if info.kind != DefKind::Fn {
            return refuse(span, "shallow indirect call");
        }
        self.pending.insert(d);
        let params = self
            .tables
            .fn_sigs
            .get(&d)
            .ok_or_else(|| Refusal {
                span,
                message: "missing shallow function signature".into(),
            })?
            .params
            .iter()
            .map(|(id, mode, ty)| {
                format!(
                    "({}, {}, {})",
                    id.0,
                    *mode == ParamMode::Inout,
                    matches!(mode, ParamMode::Default | ParamMode::Read)
                        && !laser_sema::is_copyable(self.tables, ty)
                )
            })
            .collect::<Vec<_>>();
        let xs = args
            .iter()
            .map(|e| self.shallow_arg(e))
            .collect::<Result<Vec<_>>>()?;
        Ok(format!(
            "(Shallow.call {} {} (fn{} fuel))",
            list(params),
            list(xs),
            d.0
        ))
    }
    pub(super) fn shallow_block(&mut self, b: &Block) -> Result<String> {
        Ok(format!("(withScope {})", self.shallow_open_block(b)?))
    }
    pub(super) fn shallow_open_block(&mut self, b: &Block) -> Result<String> {
        let mut xs = Vec::new();
        for s in &b.stmts {
            xs.push(match &s.kind {
                StmtKind::Let { pat, init, .. } => {
                    format!("(Shallow.bind {} {})", self.pattern(pat)?, self.expr(init)?)
                }
                StmtKind::Assign {
                    target,
                    op: o,
                    value,
                } => format!(
                    "(Shallow.assign {} {} {})",
                    self.shallow_place(target)?,
                    o.map(|o| format!("(some .{})", op(o)))
                        .unwrap_or_else(|| "none".into()),
                    self.expr(value)?
                ),
                StmtKind::Assert { cond, message } => {
                    let cond = match &cond.kind {
                        ExprKind::Binary { op: o, lhs, rhs }
                            if !matches!(o, BinOp::And | BinOp::Or) =>
                        {
                            format!(
                                "(Shallow.operands .{} {} {})",
                                op(*o),
                                self.expr(lhs)?,
                                self.expr(rhs)?
                            )
                        }
                        _ => format!("(Shallow.predicate {})", self.expr(cond)?),
                    };
                    let message = message
                        .as_ref()
                        .map(|e| self.expr(e))
                        .transpose()?
                        .map(|s| format!("(some {s})"))
                        .unwrap_or_else(|| "none".into());
                    format!("(Shallow.assertion {cond} {message})")
                }
                StmtKind::Expr(e) => self.expr(e)?,
                _ => return refuse(s.span, "shallow resource, region, or authority statement"),
            });
        }
        Ok(format!("(Shallow.openBlock {})", list(xs)))
    }
    pub(super) fn shallow_expr(&mut self, e: &Expr) -> Result<String> {
        let ty = self.tables.ty(e.id).ok_or_else(|| Refusal {
            span: e.span,
            message: "missing shallow expression type".into(),
        })?;
        self.ty(ty, e.span)?;
        Ok(match &e.kind {
            ExprKind::Lit(l) => format!("(Shallow.lit {})", self.literal(l, ty, e.span)?),
            ExprKind::Path(p) => {
                let d = self.def(e.id, e.span).or_else(|_| self.def(p.id, p.span))?;
                match self.tables.def(d).kind {
                    DefKind::Local | DefKind::Param => format!("(Shallow.read {})", d.0),
                    DefKind::Variant => self.shallow_apply(d, &[], e.span)?,
                    _ => return refuse(e.span, "shallow constant or function value"),
                }
            }
            ExprKind::Tuple(xs) | ExprKind::List(xs) => {
                let make = if matches!(e.kind, ExprKind::Tuple(_)) {
                    "tuple"
                } else {
                    "list"
                };
                let xs = xs
                    .iter()
                    .map(|e| self.expr(e))
                    .collect::<Result<Vec<_>>>()?;
                format!("(Shallow.aggregate .{make} {})", list(xs))
            }
            ExprKind::Call { .. }
                if self
                    .tables
                    .contracts
                    .values()
                    .any(|c| c.olds.contains(&e.id)) =>
            {
                format!(
                    "(do liftResult (((← get).olds.find? (·.1 == {})).map (·.2) |>.toExcept (.invalid \"missing old snapshot\")))",
                    e.id.0
                )
            }
            ExprKind::Call { callee, args } => {
                let d = self
                    .def(callee.id, callee.span)
                    .or_else(|_| match &callee.kind {
                        ExprKind::Path(p) => self.def(p.id, p.span),
                        _ => refuse(callee.span, "shallow indirect call"),
                    })?;
                self.shallow_apply(d, &args.iter().collect::<Vec<_>>(), e.span)?
            }
            ExprKind::MethodCall { receiver, args, .. } => {
                let m = self.tables.methods.get(&e.id).ok_or_else(|| Refusal {
                    span: e.span,
                    message: "missing shallow method resolution".into(),
                })?;
                let args = m
                    .self_mode
                    .map(|_| receiver.as_ref())
                    .into_iter()
                    .chain(args.iter())
                    .collect::<Vec<_>>();
                self.shallow_apply(m.fn_def, &args, e.span)?
            }
            ExprKind::Index { base, index } => {
                format!("(Shallow.index {} {})", self.expr(base)?, self.expr(index)?)
            }
            ExprKind::Field { base, name } => {
                if self.place(base).is_ok() {
                    format!("(do readPlace (← {}))", self.shallow_place(e)?)
                } else {
                    format!(
                        "(Shallow.field {} {})",
                        self.expr(base)?,
                        string(&name.name)
                    )
                }
            }
            ExprKind::Record { fields, .. } => {
                let Ty::Adt { def, .. } = ty else {
                    return refuse(e.span, "shallow record type");
                };
                if self.tables.def(*def).kind != DefKind::Record {
                    return refuse(e.span, "shallow record-shaped enum constructor");
                }
                let fields_layout = self.tables.fields.get(def).ok_or_else(|| Refusal {
                    span: e.span,
                    message: "record has no checked field layout".into(),
                })?;
                let layout = list(fields_layout.iter().map(|(n, _)| string(n)));
                let fields = fields
                    .iter()
                    .map(|f| {
                        let x = if let Some(v) = &f.value {
                            self.expr(v)?
                        } else {
                            self.expr(&Expr {
                                id: f.id,
                                span: f.span,
                                kind: ExprKind::Path(Path {
                                    id: f.name.id,
                                    span: f.span,
                                    segments: vec![PathSegment {
                                        name: f.name.clone(),
                                        args: vec![],
                                    }],
                                }),
                            })?
                        };
                        Ok(format!("({}, {x})", string(&f.name.name)))
                    })
                    .collect::<Result<Vec<_>>>()?;
                format!("(Shallow.record {} {layout} {})", def.0, list(fields))
            }
            ExprKind::Unary {
                op: UnOp::Neg,
                expr,
            } if matches!(expr.kind, ExprKind::Lit(Lit::Int(_))) => {
                let ExprKind::Lit(Lit::Int(n)) = expr.kind else {
                    unreachable!()
                };
                format!(
                    "(Shallow.lit (.int .{} (-{n})))",
                    self.int_kind(ty, e.span)?
                )
            }
            ExprKind::Unary { op, expr } => {
                format!("(Shallow.unary {} {})", *op == UnOp::Neg, self.expr(expr)?)
            }
            ExprKind::Binary { op: o, lhs, rhs } => format!(
                "(Shallow.bin .{} {} {})",
                op(*o),
                self.expr(lhs)?,
                self.expr(rhs)?
            ),
            ExprKind::Cast { expr, .. } => format!(
                "(Shallow.cast .{} {})",
                self.int_kind(ty, e.span)?,
                self.expr(expr)?
            ),
            ExprKind::Range { lo, hi, inclusive } => format!(
                "(Shallow.range {} {} {inclusive})",
                self.expr(lo)?,
                self.expr(hi)?
            ),
            ExprKind::Block(b) => self.block(b)?,
            ExprKind::If { cond, then, else_ } => format!(
                "(Shallow.branch {} {} {})",
                self.expr(cond)?,
                self.block(then)?,
                else_
                    .as_ref()
                    .map(|e| self.expr(e))
                    .transpose()?
                    .unwrap_or_else(|| "(pure .unit)".into())
            ),
            ExprKind::Match { scrutinee, arms } => {
                let x = self.expr(scrutinee)?;
                let arms = arms
                    .iter()
                    .map(|a| {
                        let p = self.pattern(&a.pat)?;
                        let g = a
                            .guard
                            .as_ref()
                            .map(|e| self.expr(e))
                            .transpose()?
                            .map(|s| format!("(some {s})"))
                            .unwrap_or_else(|| "none".into());
                        Ok(format!("({p}, {g}, {})", self.expr(&a.body)?))
                    })
                    .collect::<Result<Vec<_>>>()?;
                format!("(Shallow.matchValue {x} {})", list(arms))
            }
            ExprKind::For {
                label,
                pat,
                iter,
                body,
                spec,
            } => {
                let iter = match self.byte_view_receiver(iter) {
                    Some((base, kind)) => format!(
                        "⟨(Shallow.builtin {} [{}]), none⟩",
                        string(kind),
                        self.expr(base)?
                    ),
                    None => self.shallow_arg(iter)?,
                };
                format!(
                    "(Shallow.forChecked fuel {} {} {} {} {} {})",
                    label_term(label),
                    self.shallow_invariants(spec)?,
                    self.shallow_measure(spec)?,
                    self.pattern(pat)?,
                    iter,
                    self.block(body)?
                )
            }
            ExprKind::While {
                label,
                cond,
                body,
                spec,
            } => format!(
                "(Shallow.whileChecked fuel {} {} {} {} {})",
                label_term(label),
                self.shallow_invariants(spec)?,
                self.shallow_measure(spec)?,
                self.expr(cond)?,
                self.block(body)?
            ),
            ExprKind::Loop { label, body } => format!(
                "(Shallow.whileChecked fuel {} [] none (pure (.bool true)) {})",
                label_term(label),
                self.block(body)?
            ),
            ExprKind::Return(x)
            | ExprKind::Break {
                label: None,
                value: x,
            } => format!(
                "(Shallow.exit {} {})",
                matches!(e.kind, ExprKind::Return(_)),
                x.as_ref()
                    .map(|e| self.expr(e))
                    .transpose()?
                    .unwrap_or_else(|| "(pure .unit)".into())
            ),
            ExprKind::Break {
                label: Some(l),
                value,
            } => format!(
                "(do throw (.breakTo {} (← {})))",
                string(&l.name),
                value
                    .as_ref()
                    .map(|e| self.expr(e))
                    .transpose()?
                    .unwrap_or_else(|| "(pure .unit)".into())
            ),
            ExprKind::Continue { label } => label
                .as_ref()
                .map(|l| format!("(throw (.continueTo {}))", string(&l.name)))
                .unwrap_or_else(|| "(throw .continueE)".into()),
            ExprKind::Try(x) => format!("(Shallow.tryValue {})", self.expr(x)?),
            _ => return refuse(e.span, "expression outside shallow profile"),
        })
    }
}

pub(crate) fn emit(files: &[File], tables: &Tables, revision: &str) -> Result<String> {
    // [observed] The deep extractor is the admission fence. Unexecuted branches
    // and unsupported payloads must be refused before emitting any claim.
    let deep = super::emit(files, tables, revision)?;
    let mut admission = Emitter {
        files,
        tables,
        pending: BTreeSet::new(),
        shallow: true,
    };
    for file in files {
        for item in &file.items {
            match &item.kind {
                ItemKind::Fn(f) => {
                    admission.function(item, f)?;
                }
                ItemKind::Impl(_) => return refuse(item.span, "shallow user impl/method"),
                _ => (),
            }
        }
    }
    let deep = deep.split("\ndef main :").next().unwrap();
    let mut e = Emitter {
        files,
        tables,
        pending: BTreeSet::new(),
        shallow: true,
    };
    let mut functions = BTreeMap::new();
    let mut tests = Vec::new();
    for file in files {
        for item in &file.items {
            match &item.kind {
                ItemKind::Fn(f) => {
                    functions.insert(e.def(item.id, item.span)?, (item, f));
                }
                ItemKind::Test(t) => tests.push(e.shallow_open_block(&t.body)?),
                _ => (),
            }
        }
    }
    // Translate uncalled functions as well: prove must not silently omit them.
    e.pending.extend(functions.keys());
    let mut done = BTreeSet::new();
    let mut defs = Vec::new();
    while let Some(d) = e.pending.pop_first() {
        if !done.insert(d) {
            continue;
        }
        let (item, f) = functions.get(&d).ok_or_else(|| Refusal {
            span: files[0].span,
            message: "shallow generated body or method".into(),
        })?;
        defs.push(e.function(item, f)?);
    }
    let definitions = if defs.is_empty() {
        String::new()
    } else {
        format!("mutual\n{}\nend\n", defs.join("\n"))
    };
    let mut text = format!(
        "{deep}\n-- Draft [inferred]: shallow functions; Expr terms above are validation only.\n{definitions}"
    );
    for (d, (item, f)) in &functions {
        if functions
            .values()
            .filter(|(_, other)| other.name.name == f.name.name)
            .count()
            != 1
        {
            continue;
        }
        let name = &f.name.name;
        text.push_str(&format!(
            "\ndef source_{name} := fn{}\ndef params_{name} : List Nat := {}\n",
            d.0,
            list(
                tables
                    .fn_sigs
                    .get(d)
                    .ok_or_else(|| Refusal {
                        span: item.span,
                        message: "missing shallow function signature".into(),
                    })?
                    .params
                    .iter()
                    .map(|(id, _, _)| id.0.to_string())
            )
        ));
    }
    for (i, d) in tables.defs.iter().enumerate() {
        if d.kind == DefKind::Enum && d.span.is_some() {
            if tables
                .defs
                .iter()
                .filter(|other| {
                    other.kind == DefKind::Enum && other.name == d.name && other.span.is_some()
                })
                .count()
                != 1
            {
                continue;
            }
            text.push_str(&format!(
                "\ndef family_{} : String := {}\n",
                d.name,
                string(&format!("enum:{i}"))
            ));
        }
    }
    let mut checks = Vec::new();
    for (i, open_body) in tests.iter().enumerate() {
        text.push_str(&format!(
            "\ndef shallowOpenTest{i} (fuel : Nat) : Shallow.Action := {open_body}\ndef shallowTest{i} (fuel : Nat) : Shallow.Action := withScope (shallowOpenTest{i} fuel)\n"
        ));
        checks.push(format!("match program.tests[{i}]!.body with | .block es => Shallow.agrees (evalBlock 1000000 program es) (shallowOpenTest{i} 1000000) | _ => false"));
    }
    text.push_str(&format!("\ndef validation : Bool := {}.all id\n\n-- [observed] Native decision checking names Lean's code generator in the trust base.\nexample : validation = true := by native_decide\n\ndef main : IO Unit := do\n  IO.println (\"shallow validation: \" ++ toString validation)\n", list(checks)));
    Ok(text)
}
