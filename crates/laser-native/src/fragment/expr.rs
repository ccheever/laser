use super::*;

pub(super) enum Place {
    Local(Bundle),
    Memory {
        buffer: String,
        index: Scalar,
        fields: Vec<(String, Ty)>,
    },
}

impl Printer<'_, '_> {
    pub(super) fn value(&mut self, e: &Expr, out: &mut Vec<String>) -> R<Bundle> {
        let t = self.expr_ty(e);
        Ok(match &e.kind {
            ExprKind::Lit(Lit::Int(n)) => vec![literal(*n as i128, &t)],
            ExprKind::Lit(Lit::Bool(b)) => vec![boolean(*b)],
            ExprKind::Lit(Lit::Unit) => vec![],
            ExprKind::Path(p) => {
                let d = def(self.t(), e.id)
                    .or_else(|| def(self.t(), p.id))
                    .ok_or_else(|| self.error(e.span, "unresolved scalar path"))?;
                if self.t().def(d).name == "None" && self.t().def(d).span.is_none() {
                    let payload = fields(self.t(), &t)[1].1.clone();
                    vec![
                        boolean(false),
                        if payload == Ty::Bool {
                            boolean(false)
                        } else {
                            literal(0, &payload)
                        },
                    ]
                } else {
                    self.bindings
                        .get(&d)
                        .cloned()
                        .ok_or_else(|| self.error(e.span, "path is not a scalar binding"))?
                }
            }
            ExprKind::Field { base, name } => {
                // Loading a single field must not read uninitialized sibling fields.
                if matches!(base.kind, ExprKind::Index { .. }) {
                    let p = self.place(e, out)?;
                    self.read_place(&p, e.span, out)
                } else {
                    let values = self.value(base, out)?;
                    let fs = fields(self.t(), &self.expr_ty(base));
                    fs.into_iter()
                        .zip(values)
                        .filter(|((n, _), _)| {
                            n == &format!(".{}", name.name)
                                || n.starts_with(&format!(".{}.", name.name))
                        })
                        .map(|(_, v)| v)
                        .collect()
                }
            }
            ExprKind::Index { .. } => {
                let p = self.place(e, out)?;
                self.read_place(&p, e.span, out)
            }
            ExprKind::Record { fields: fs, .. } => {
                let mut written = BTreeMap::new();
                for f in fs {
                    let value = if let Some(v) = &f.value {
                        self.value(v, out)?
                    } else {
                        self.value(&shorthand(f), out)?
                    };
                    let values = self.save(value, "recordField", out);
                    written.insert(format!(".{}", f.name.name), values);
                }
                let mut result = vec![];
                for (n, _) in fields(self.t(), &t) {
                    result.extend(
                        written
                            .remove(&n)
                            .ok_or_else(|| self.error(e.span, "record field mismatch"))?,
                    );
                }
                result
            }
            ExprKind::Tuple(es) => {
                let mut values = vec![];
                for e in es {
                    let v = self.value(e, out)?;
                    values.extend(self.save(v, "tupleField", out));
                }
                values
            }
            ExprKind::Unary {
                op: UnOp::Not,
                expr,
            } => {
                let v = self.scalar(expr, out)?;
                let value = Scalar {
                    term: not(&v).term,
                    ty: t,
                };
                if let Ty::Int(k) = value.ty {
                    let (lo, hi) = k.range();
                    out.push(self.guard(
                        &Scalar {
                            term: format!(
                                "(.inRange {} {} ({lo}) ({hi}))",
                                signed(&value.ty),
                                value.term
                            ),
                            ty: Ty::Bool,
                        },
                        e.span,
                        "E_OVERFLOW",
                    ));
                }
                vec![value]
            }
            ExprKind::Unary {
                op: UnOp::Neg,
                expr,
            } => {
                // The parser represents a negative minimum as unary negation of its magnitude.
                if let ExprKind::Lit(Lit::Int(n)) = expr.kind {
                    vec![literal(-(n as i128), &t)]
                } else {
                    let v = self.saved_scalar(expr, "negArg", out)?;
                    let zero = literal(0, &v.ty);
                    vec![self.checked_binary(BinOp::Sub, zero, v, e.span, out)?]
                }
            }
            ExprKind::Binary {
                op: op @ (BinOp::And | BinOp::Or),
                lhs,
                rhs,
            } => {
                let left = self.saved_scalar(lhs, "shortCircuitLeft", out)?;
                let result = self.temp(Ty::Bool, "shortCircuitResult");
                out.push(Self::assign(&result, &left));
                let mut prep = vec![];
                let right = self.scalar(rhs, &mut prep)?;
                prep.push(Self::assign(&result, &right));
                let (yes, no) = if *op == BinOp::And {
                    (self.sequence(&prep), ".skip".into())
                } else {
                    (".skip".into(), self.sequence(&prep))
                };
                out.push(format!("(.ite .skip {} {yes} {no})", left.term));
                vec![result]
            }
            ExprKind::Binary {
                op: op @ (BinOp::Eq | BinOp::Ne),
                lhs,
                rhs,
            } => {
                let a = self.value(lhs, out)?;
                let a = self.save(a, "equalityLeft", out);
                let b = self.value(rhs, out)?;
                let b = self.save(b, "equalityRight", out);
                if a.len() != b.len() {
                    return Err(self.error(e.span, "equality bundle shape mismatch"));
                }
                let mut equal = boolean(true);
                for (a, b) in a.iter().zip(&b) {
                    let field = binary("eq", a, b, Ty::Bool);
                    equal = Scalar {
                        term: format!("(.andThen {} {})", equal.term, field.term),
                        ty: Ty::Bool,
                    };
                }
                if *op == BinOp::Ne {
                    equal.term = format!("(.boolNot {})", equal.term);
                }
                vec![equal]
            }
            ExprKind::Binary { op, lhs, rhs } => {
                let a = self.saved_scalar(lhs, "lhs", out)?;
                let b = self.saved_scalar(rhs, "rhs", out)?;
                vec![self.checked_binary(*op, a, b, e.span, out)?]
            }
            ExprKind::Cast { expr, .. } => {
                let v = self.saved_scalar(expr, "castArg", out)?;
                let Ty::Int(k) = t else {
                    return Err(self.error(e.span, "noninteger cast"));
                };
                let (lo, hi) = k.range();
                out.push(self.guard(
                    &Scalar {
                        term: format!("(.inRange {} {} ({lo}) ({hi}))", signed(&v.ty), v.term),
                        ty: Ty::Bool,
                    },
                    e.span,
                    "E_OVERFLOW",
                ));
                vec![Scalar {
                    term: format!("(.cast {} {} {})", width(k), signed(&v.ty), v.term),
                    ty: Ty::Int(k),
                }]
            }
            ExprKind::Call { callee, args } => {
                let d = def(self.t(), callee.id)
                    .or_else(|| {
                        if let ExprKind::Path(p) = &callee.kind {
                            def(self.t(), p.id)
                        } else {
                            None
                        }
                    })
                    .ok_or_else(|| self.error(e.span, "unresolved call"))?;
                self.call(e, d, None, args, out)?
            }
            ExprKind::MethodCall { receiver, args, .. } => {
                let d = self
                    .t()
                    .methods
                    .get(&e.id)
                    .ok_or_else(|| self.error(e.span, "unresolved method"))?
                    .fn_def;
                self.call(e, d, Some(receiver), args, out)?
            }
            ExprKind::Block(b) => self.block(b, out)?,
            ExprKind::If { cond, then, else_ } => {
                let dst = self.bundle_temp(&t, "ifResult");
                let mut prep = vec![];
                let cond = self.scalar(cond, &mut prep)?;
                let mut yes = vec![];
                let a = self.block(then, &mut yes)?;
                Self::copy(&dst, &a, &mut yes);
                let mut no = vec![];
                if let Some(e) = else_ {
                    let b = self.value(e, &mut no)?;
                    Self::copy(&dst, &b, &mut no);
                }
                out.push(format!(
                    "(.ite {} {} {} {})",
                    self.sequence(&prep),
                    cond.term,
                    self.sequence(&yes),
                    self.sequence(&no)
                ));
                dst
            }
            ExprKind::Match { scrutinee, arms } => {
                let scrutinee = self.saved_scalar(scrutinee, "matchScrutinee", out)?;
                let dst = self.bundle_temp(&t, "matchResult");
                let mut tail = ".skip".to_owned();
                let mut cases = vec![];
                for a in arms {
                    let mut body = vec![];
                    let v = self.value(&a.body, &mut body)?;
                    Self::copy(&dst, &v, &mut body);
                    let cond = match a.pat.kind {
                        PatternKind::Wild => None,
                        PatternKind::Lit(Lit::Int(n)) => Some(binary(
                            "eq",
                            &scrutinee,
                            &literal(n as i128, &scrutinee.ty),
                            Ty::Bool,
                        )),
                        PatternKind::NegativeInt(n) => Some(binary(
                            "eq",
                            &scrutinee,
                            &literal(-(n as i128), &scrutinee.ty),
                            Ty::Bool,
                        )),
                        PatternKind::Lit(Lit::Bool(b)) => {
                            Some(binary("eq", &scrutinee, &boolean(b), Ty::Bool))
                        }
                        _ => return Err(self.error(a.span, "nonliteral match pattern")),
                    };
                    cases.push((cond, self.sequence(&body)));
                }
                for (cond, body) in cases.into_iter().rev() {
                    tail = format!(
                        "(.ite .skip {} {body} {tail})",
                        cond.unwrap_or_else(|| boolean(true)).term
                    );
                    tail = self.statement(tail);
                }
                out.push(tail);
                dst
            }
            ExprKind::While {
                cond, spec, body, ..
            } => {
                self.while_(e, cond, spec, body, out)?;
                vec![]
            }
            ExprKind::For {
                pat,
                iter,
                spec,
                body,
                ..
            } => {
                self.for_(e, pat, iter, spec, body, out)?;
                vec![]
            }
            ExprKind::Return(v) => {
                let v = if let Some(e) = v {
                    self.value(e, out)?
                } else {
                    vec![]
                };
                out.push(format!("(.ret {})", list(v.into_iter().map(|v| v.term))));
                vec![]
            }
            ExprKind::Break { .. } => {
                if let Some(checks) = self.exit_checks.last() {
                    out.extend(checks.clone());
                }
                out.push(".breakLoop".into());
                vec![]
            }
            ExprKind::Continue { .. } => {
                if let Some(checks) = self.exit_checks.last() {
                    out.extend(checks.clone());
                }
                if let Some(Some(increment)) = self.increments.last() {
                    out.push(increment.clone());
                }
                out.push(".continueLoop".into());
                vec![]
            }
            _ => return Err(self.error(e.span, "unsupported expression reached printer")),
        })
    }

    fn call(
        &mut self,
        e: &Expr,
        d: DefId,
        receiver: Option<&Expr>,
        args: &[Expr],
        out: &mut Vec<String>,
    ) -> R<Bundle> {
        let builtin = self.t().def(d).builtin.clone();
        let name = self.t().def(d).name.clone();
        let result_ty = self.expr_ty(e);
        if let Some(builtin) = builtin {
            if matches!(builtin.as_str(), "list.len" | "view.len") {
                let b = self.buffer_name(receiver.unwrap())?;
                return Ok(vec![Scalar {
                    term: format!("(.len {})", string(&b)),
                    ty: result_ty,
                }]);
            }
            if builtin == "int.try_from" {
                let value = self.saved_scalar(&args[0], "conversionArg", out)?;
                let payload_ty = fields(self.t(), &result_ty)[1].1.clone();
                let Ty::Int(k) = payload_ty else {
                    return Err(self.error(e.span, "only integer conversions"));
                };
                let (lo, hi) = k.range();
                let tag = Scalar {
                    term: format!(
                        "(.inRange {} {} ({lo}) ({hi}))",
                        signed(&value.ty),
                        value.term
                    ),
                    ty: Ty::Bool,
                };
                let payload = self.temp(payload_ty.clone(), "optionPayload");
                // The unobserved None payload is deterministic and never interpreted as Some.
                out.push(Self::assign(&payload, &literal(0, &payload_ty)));
                out.push(format!(
                    "(.ite .skip {} {} .skip)",
                    tag.term,
                    Self::assign(
                        &payload,
                        &Scalar {
                            term: format!(
                                "(.cast {} {} {})",
                                width(k),
                                signed(&value.ty),
                                value.term
                            ),
                            ty: payload_ty
                        }
                    )
                ));
                return Ok(vec![tag, payload]);
            }
            let mut values = if let Some(r) = receiver {
                let v = self.value(r, out)?;
                self.save(v, "receiver", out)
            } else {
                vec![]
            };
            for a in args {
                let v = self.value(a, out)?;
                values.extend(self.save(v, "builtinArg", out));
            }
            return Ok(match builtin.as_str() {
                "option.is_some" => vec![values[0].clone()],
                "option.is_none" => vec![Scalar {
                    term: format!("(.boolNot {})", values[0].term),
                    ty: Ty::Bool,
                }],
                "option.unwrap" => {
                    out.push(self.guard(&values[0], e.span, "E_UNWRAP_NONE"));
                    vec![values[1].clone()]
                }
                "int.ctz" | "int.clz" => {
                    let v = &values[0];
                    vec![Scalar {
                        term: format!(
                            "(.unary .{} .unsigned (.cast .w64 {} {}))",
                            if builtin == "int.ctz" { "ctz" } else { "clz" },
                            signed(&v.ty),
                            v.term
                        ),
                        ty: Ty::Int(IntKind::U32),
                    }]
                }
                "int.wrapping_add" | "int.wrapping_sub" | "int.wrapping_mul" => {
                    vec![self.wrapping(&builtin, &values[0], &values[1], e.span, out)?]
                }
                _ => return Err(self.error(e.span, format!("unlisted builtin {builtin}"))),
            });
        }
        if name == "Some" && self.t().def(d).span.is_none() {
            let v = self.scalar(&args[0], out)?;
            return Ok(vec![boolean(true), v]);
        }
        let (item, f) = *self
            .checked
            .functions
            .get(&d)
            .ok_or_else(|| self.error(e.span, "non-source direct call"))?;
        let sig = self.t().fn_sigs[&d].clone();
        let mut call_args = vec![];
        let mut inline_args = vec![];
        for (a, (param, mode, t)) in args.iter().zip(&sig.params) {
            if check::buffer(self.t(), t).is_some() {
                call_args.push(format!("(.buffer {})", string(&self.buffer_name(a)?)));
            } else if *mode == ParamMode::Inout {
                let Place::Local(values) = self.place(a, out)? else {
                    return Err(self.error(a.span, "inout must bind a complete scalar root"));
                };
                if !values.is_empty() {
                    call_args.push(format!(
                        "(.inout {})",
                        list(values.iter().map(|v| string(Self::name(v))))
                    ));
                }
            } else {
                let values = self.value(a, out)?;
                let values = self.save(
                    values,
                    if super::super::predicate(&name).is_some() {
                        "eagerPredicateArgument"
                    } else {
                        "callArgument"
                    },
                    out,
                );
                inline_args.push((*param, values.clone()));
                for v in values {
                    call_args.push(format!("(.value {})", v.term));
                }
            }
        }
        if super::super::predicate(&name).is_some() {
            if sig.params.len() != 1
                || sig.params[0].2 != Ty::Int(IntKind::U8)
                || sig.ret != Ty::Bool
                || !sig.effects.effects.is_empty()
            {
                return Err(self.primitive_error(
                    item.span,
                    "predicate expansion needs the reviewed pure u8 -> bool signature; restore it or rename the helper",
                ));
            }
            let FnBody::Block(b) = &f.body else {
                unreachable!()
            };
            if b.stmts.len() != 1 || !matches!(b.stmts[0].kind, StmtKind::Expr(_)) {
                return Err(self.primitive_error(
                    item.span,
                    "predicate expansion requires a single pure expression body; rename the helper to retain a direct call",
                ));
            }
            let old = self.bindings.clone();
            for (d, values) in inline_args {
                self.bindings.insert(d, values);
            }
            self.frames
                .push(format!("{} at {}", name, self.site(e.span)));
            out.push(format!(
                "(.fact ⟨{}, (.lit (.bool true)), .source, {}⟩)",
                string(&format!(
                    "eager predicate expansion: {}",
                    identity(item).unwrap()
                )),
                self.site(f.name.span)
            ));
            let result = self.block(b, out);
            self.frames.pop();
            self.bindings = old;
            return result;
        }
        let dst = self.bundle_temp(&result_ty, "callResult");
        out.push(format!(
            "(.call {} {} {} {})",
            list(dst.iter().map(|v| string(Self::name(v)))),
            string(&name),
            list(call_args),
            self.site(e.span)
        ));
        Ok(dst)
    }

    pub(super) fn place(&mut self, e: &Expr, out: &mut Vec<String>) -> R<Place> {
        match &e.kind {
            ExprKind::Path(p) => {
                let d = def(self.t(), e.id)
                    .or_else(|| def(self.t(), p.id))
                    .ok_or_else(|| self.error(e.span, "unresolved place"))?;
                Ok(Place::Local(
                    self.bindings
                        .get(&d)
                        .cloned()
                        .ok_or_else(|| self.error(e.span, "not a scalar root"))?,
                ))
            }
            ExprKind::Index { base, index } => {
                let b = self.buffer_name(base)?;
                let i = self.saved_scalar(index, "index", out)?;
                let len = Scalar {
                    term: format!("(.len {})", string(&b)),
                    ty: i.ty.clone(),
                };
                out.push(self.guard(
                    &binary("lt", &i, &len, Ty::Bool),
                    e.span,
                    "E_INDEX_OUT_OF_RANGE",
                ));
                Ok(Place::Memory {
                    buffer: b,
                    index: i,
                    fields: fields(self.t(), &self.expr_ty(e))
                        .into_iter()
                        .map(|(n, t)| {
                            (
                                if n.is_empty() {
                                    "value".into()
                                } else {
                                    n[1..].into()
                                },
                                t,
                            )
                        })
                        .collect(),
                })
            }
            ExprKind::Field { base, name } => {
                let fs = fields(self.t(), &self.expr_ty(base));
                let positions = fs
                    .iter()
                    .enumerate()
                    .filter(|(_, (n, _))| {
                        n == &format!(".{}", name.name)
                            || n.starts_with(&format!(".{}.", name.name))
                    })
                    .map(|(i, _)| i)
                    .collect::<Vec<_>>();
                match self.place(base, out)? {
                    Place::Local(values) => Ok(Place::Local(
                        positions.iter().map(|i| values[*i].clone()).collect(),
                    )),
                    Place::Memory {
                        buffer,
                        index,
                        fields,
                    } => Ok(Place::Memory {
                        buffer,
                        index,
                        fields: positions.iter().map(|i| fields[*i].clone()).collect(),
                    }),
                }
            }
            _ => Err(self.error(e.span, "expression is not a scalar/buffer place")),
        }
    }

    pub(super) fn read_place(
        &mut self,
        place: &Place,
        span: Span,
        out: &mut Vec<String>,
    ) -> Bundle {
        match place {
            Place::Local(values) => values.clone(),
            Place::Memory {
                buffer,
                index,
                fields,
            } => fields
                .iter()
                .map(|(f, t)| {
                    let dst = self.temp(t.clone(), "loadField");
                    out.push(format!(
                        "(.load {} {} {} {} {})",
                        string(Self::name(&dst)),
                        string(buffer),
                        index.term,
                        string(f),
                        self.check(span)
                    ));
                    dst
                })
                .collect(),
        }
    }
    pub(super) fn write_place(
        &self,
        place: &Place,
        values: &Bundle,
        span: Span,
        out: &mut Vec<String>,
    ) {
        match place {
            Place::Local(dst) => Self::copy(dst, values, out),
            Place::Memory {
                buffer,
                index,
                fields,
            } => {
                for ((f, _), v) in fields.iter().zip(values) {
                    out.push(format!(
                        "(.store {} {} {} {} {})",
                        string(buffer),
                        index.term,
                        string(f),
                        v.term,
                        self.check(span)
                    ));
                }
            }
        }
    }
}

pub(crate) fn shorthand(f: &FieldInit) -> Expr {
    Expr {
        id: f.name.id,
        span: f.name.span,
        kind: ExprKind::Path(Path {
            id: f.name.id,
            span: f.name.span,
            segments: vec![PathSegment {
                name: f.name.clone(),
                args: vec![],
            }],
        }),
    }
}
