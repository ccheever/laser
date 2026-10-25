use super::*;

pub(super) fn op(o: BinOp) -> &'static str {
    match o {
        BinOp::Add => "add",
        BinOp::Sub => "sub",
        BinOp::Mul => "mul",
        BinOp::Div => "div",
        BinOp::Rem => "rem",
        BinOp::Eq => "eq",
        BinOp::Ne => "ne",
        BinOp::Lt => "lt",
        BinOp::Le => "le",
        BinOp::Gt => "gt",
        BinOp::Ge => "ge",
        BinOp::BitAnd | BinOp::And => "and",
        BinOp::BitOr | BinOp::Or => "or",
        BinOp::BitXor => "xor",
        BinOp::Shl => "shl",
        BinOp::Shr => "shr",
    }
}

impl Printer<'_, '_> {
    pub(super) fn checked_binary(
        &mut self,
        o: BinOp,
        a: Scalar,
        b: Scalar,
        span: Span,
        out: &mut Vec<String>,
    ) -> R<Scalar> {
        let comparison = matches!(
            o,
            BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge
        );
        if !comparison {
            let Ty::Int(k) = a.ty else {
                return Err(self.error(span, "noninteger arithmetic"));
            };
            let (lo, hi) = k.range();
            let safe = Scalar {
                term: format!(
                    "(.safe .{} {} {} {} ({lo}) ({hi}))",
                    op(o),
                    signed(&a.ty),
                    a.term,
                    b.term
                ),
                ty: Ty::Bool,
            };
            if matches!(o, BinOp::Shl | BinOp::Shr) {
                let bits = match k {
                    IntKind::I53 => 54,
                    IntKind::Size => 53,
                    _ => (bytes(&a.ty) * 8) as i128,
                };
                out.push(self.guard(
                    &Scalar {
                        term: format!("(.inRange {} {} 0 {})", signed(&b.ty), b.term, bits - 1),
                        ty: Ty::Bool,
                    },
                    span,
                    "E_OVERFLOW",
                ));
            }
            if matches!(o, BinOp::Div | BinOp::Rem) {
                out.push(self.guard(
                    &binary("ne", &b, &literal(0, &b.ty), Ty::Bool),
                    span,
                    "E_DIVIDE_BY_ZERO",
                ));
            }
            if matches!(o, BinOp::BitAnd | BinOp::BitOr | BinOp::BitXor) {
                let value = binary(op(o), &a, &b, a.ty.clone());
                out.push(self.guard(
                    &Scalar {
                        term: format!("(.inRange {} {} ({lo}) ({hi}))", signed(&a.ty), value.term),
                        ty: Ty::Bool,
                    },
                    span,
                    "E_OVERFLOW",
                ));
            } else {
                out.push(self.guard(&safe, span, "E_OVERFLOW"));
            }
        }
        Ok(binary(
            op(o),
            &a,
            &b,
            if comparison { Ty::Bool } else { a.ty.clone() },
        ))
    }

    pub(super) fn wrapping(
        &mut self,
        name: &str,
        a: &Scalar,
        b: &Scalar,
        span: Span,
        out: &mut Vec<String>,
    ) -> R<Scalar> {
        let operation = name.rsplit('_').next().unwrap();
        let Ty::Int(k) = a.ty else {
            return Err(self.error(span, "noninteger wrapping operation"));
        };
        let raw = binary(operation, a, b, a.ty.clone());
        if k == IntKind::Size {
            return Ok(binary(
                "and",
                &raw,
                &literal(k.range().1, &a.ty),
                a.ty.clone(),
            ));
        }
        if k != IntKind::I53 {
            return Ok(raw);
        }
        let (lo, hi) = k.range();
        let modulus = hi - lo + 1;
        if operation != "mul" {
            let dst = self.temp(a.ty.clone(), "sourceRangeWrap");
            out.push(Self::assign(&dst, &raw));
            let large = binary("gt", &dst, &literal(hi, &a.ty), Ty::Bool);
            let small = binary("lt", &dst, &literal(lo, &a.ty), Ty::Bool);
            out.push(format!(
                "(.ite .skip {} {} .skip)",
                large.term,
                Self::assign(
                    &dst,
                    &binary("sub", &dst, &literal(modulus, &a.ty), a.ty.clone())
                )
            ));
            out.push(format!(
                "(.ite .skip {} {} .skip)",
                small.term,
                Self::assign(
                    &dst,
                    &binary("add", &dst, &literal(modulus, &a.ty), a.ty.clone())
                )
            ));
            return Ok(dst);
        }
        // @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — explicit modular loop uses the complete LoopAnn schema
        // Exact modular multiply in 64 bits: every intermediate is < 2*modulus.
        // This is the printed source-range adjustment, with a bounded scalar rank.
        let x = self.temp(a.ty.clone(), "wrapMultiplicand");
        let y = self.temp(a.ty.clone(), "wrapMultiplier");
        for (dst, v) in [(&x, a), (&y, b)] {
            out.push(Self::assign(dst, v));
            out.push(format!(
                "(.ite .skip {} {} .skip)",
                binary("lt", dst, &literal(0, &a.ty), Ty::Bool).term,
                Self::assign(
                    dst,
                    &binary("add", dst, &literal(modulus, &a.ty), a.ty.clone())
                )
            ));
        }
        let acc = self.temp(a.ty.clone(), "wrapProduct");
        out.push(Self::assign(&acc, &literal(0, &a.ty)));
        let reduce = |v: &Scalar| {
            format!(
                "(.ite .skip {} {} .skip)",
                binary("ge", v, &literal(modulus, &v.ty), Ty::Bool).term,
                Self::assign(v, &binary("sub", v, &literal(modulus, &v.ty), v.ty.clone()))
            )
        };
        let mut body = vec![];
        let odd = binary(
            "ne",
            &binary("and", &y, &literal(1, &a.ty), a.ty.clone()),
            &literal(0, &a.ty),
            Ty::Bool,
        );
        body.push(format!(
            "(.ite .skip {} {} .skip)",
            odd.term,
            self.sequence(&[
                Self::assign(&acc, &binary("add", &acc, &x, a.ty.clone())),
                reduce(&acc)
            ])
        ));
        body.push(Self::assign(&x, &binary("add", &x, &x, a.ty.clone())));
        body.push(reduce(&x));
        body.push(Self::assign(
            &y,
            &binary("shr", &y, &literal(1, &a.ty), a.ty.clone()),
        ));
        let ann = format!(
            "⟨\"i53 modular multiplication\", [⟨(.inRange .signed {} 0 {}), {}⟩], {}, {}, [], [], []⟩",
            y.term,
            modulus - 1,
            self.site(span),
            y.term,
            self.site(span)
        );
        out.push(format!(
            "(.while .skip {} {ann} {})",
            binary("gt", &y, &literal(0, &a.ty), Ty::Bool).term,
            self.sequence(&body)
        ));
        out.push(format!(
            "(.ite .skip {} {} .skip)",
            binary("gt", &acc, &literal(hi, &a.ty), Ty::Bool).term,
            Self::assign(
                &acc,
                &binary("sub", &acc, &literal(modulus, &a.ty), a.ty.clone())
            )
        ));
        Ok(acc)
    }
}
