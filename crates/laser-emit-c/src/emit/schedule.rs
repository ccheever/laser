//! @ref LLP 0049.012.008#revision — schedule one typed, forward
//! loop. The primary loop consumes complete groups. The original
//! scalar test, with its original failure behavior, handles the tail.
use super::*;
use laser_ir::{IrStmt as S, PureExpr as E};
use laser_syntax::{BinOp as B, ParamMode};

const INDEX: Ty = Ty::Scalar(ScalarTy::U32);
const WORD: Ty = Ty::Scalar(ScalarTy::U64);

#[derive(Clone)]
pub struct LoopSchedule {
    pub root: String,
    pub provider: String,
    pub width: u32,
    pub stride: u32,
    pub cursor: LocalId,
    pub end: LocalId,
    pub split: Option<(LocalId, LocalId)>,
    pub span: u32,
}

fn local(e: &E, ty: Ty) -> Option<LocalId> {
    match e {
        E::Local(id, t, _) if *t == ty => Some(*id),
        _ => None,
    }
}

// Require straight-line, read-only computation. No jump or borrow
// can escape one copy. The ordinary caller exporter checks all callees.
fn target(s: &S) -> Option<LocalId> {
    match s {
        S::Let { dst, .. }
        | S::Assign { dst, .. }
        | S::SliceTail {
            dst,
            writable: false,
            ..
        }
        | S::SliceTake {
            dst,
            writable: false,
            ..
        } => Some(*dst),
        S::Call {
            dst: Some(dst),
            args,
            ..
        }
        | S::BuiltinCall {
            dst: Some(dst),
            args,
            ..
        } if args.iter().all(|(mode, _)| *mode == ParamMode::In) => Some(*dst),
        _ => None,
    }
}

impl LoopSchedule {
    pub(super) fn resolve(
        m: &IrModule,
        function: &str,
        spec: &str,
        provider: &str,
    ) -> Result<Self, String> {
        let (factor, name) = spec
            .split_once('+')
            .map_or((spec, None), |(n, s)| (n, Some(s)));
        let width = factor
            .parse::<u32>()
            .ok()
            .filter(|n| matches!(n, 1 | 2 | 4 | 8) && n.to_string() == factor)
            .ok_or("--unroll-loop width must be 1, 2, 4 or 8")?;
        let f = m
            .functions
            .iter()
            .find(|f| f.name == function && f.is_pub && f.export_abi)
            .ok_or("--unroll-loop unknown public function")?;
        let bad =
            "--unroll-loop expects one top-level forward blocks loop with a straight-line body";
        let [
            init @ ..,
            S::While {
                cond,
                body,
                invariants,
                guard_len: 0,
                decreases: None,
                span,
            },
            S::Return { .. },
        ] = f.body.as_slice()
        else {
            return Err(bad.into());
        };
        if init.iter().any(|s| target(s).is_none()) {
            return Err(bad.into());
        }
        let E::Binary {
            op: B::Ge,
            lhs,
            rhs,
            ..
        } = cond
        else {
            return Err(bad.into());
        };
        let E::Int(stride, INDEX, _) = &**rhs else {
            return Err(bad.into());
        };
        let stride = u32::try_from(*stride)
            .ok()
            .filter(|n| *n > 0 && n.checked_mul(width).is_some())
            .ok_or("--unroll-loop distance must fit u32")?;
        let E::Binary {
            op: B::Sub,
            lhs,
            rhs,
            ..
        } = &**lhs
        else {
            return Err(bad.into());
        };
        let end = local(lhs, INDEX).ok_or(bad)?;
        let cursor = local(rhs, INDEX).ok_or(bad)?;
        let [
            S::Let {
                value: index, dst, ..
            },
            S::Assign {
                dst: next,
                value:
                    E::Binary {
                        op: B::Add,
                        lhs,
                        rhs,
                        ..
                    },
                ..
            },
            rest @ ..,
        ] = body.as_slice()
        else {
            return Err(bad.into());
        };
        // blocks introduces cursor <= end. The checked subtraction
        // already enforces it. Refuse any additional proof obligation.
        if !invariants.iter().all(|e| {
            matches!(e,
            E::Binary { op: B::Le, lhs, rhs, .. }
            if local(lhs, INDEX)==Some(cursor) && local(rhs, INDEX)==Some(end))
        }) || end == cursor
            || [end, cursor].contains(dst)
            || *next != cursor
            || local(index, INDEX) != Some(cursor)
            || local(lhs, INDEX) != Some(cursor)
            || !matches!(&**rhs,E::Int(x,INDEX,_) if *x==i128::from(stride))
            || rest
                .iter()
                .any(|s| target(s).is_none_or(|id| id == end || id == cursor))
        {
            return Err(bad.into());
        }
        let split = if let Some(name) = name {
            let err = "--unroll-loop split requires one independent wrapping u64 addition to the named accumulator";
            let [
                before @ ..,
                S::Assign {
                    dst: acc,
                    value:
                        E::Binary {
                            op: B::WrapAdd,
                            lhs,
                            rhs,
                            ..
                        },
                    ..
                },
            ] = body.as_slice()
            else {
                return Err(err.into());
            };
            let term = local(rhs, WORD).ok_or(err)?;
            let mut prefix = f.clone();
            prefix.body = before.to_vec();
            if width == 1
                || name.is_empty()
                || term == *acc
                || local(lhs, WORD) != Some(*acc)
                || f.locals.iter().filter(|d| d.name == name).count() != 1
                || f.locals[acc.0 as usize].name != name
                || !f.locals[acc.0 as usize].is_mut
                || f.locals[acc.0 as usize].is_temp
                || f.locals[acc.0 as usize].is_param
                || before.iter().any(|s| {
                    target(s) == Some(*acc) || matches!(s,S::Assign{dst,..} if *dst!=cursor)
                })
                || prefix.proof_reads().contains(acc)
                || *acc >= cursor
            {
                return Err(err.into());
            }
            Some((*acc, term))
        } else {
            None
        };
        Ok(Self {
            provider: provider.into(),
            root: format!("{}.{function}", m.name),
            width,
            stride,
            cursor,
            end,
            split,
            span: span.start,
        })
    }
}

impl CEmitter<'_> {
    pub(crate) fn scheduled(
        &mut self,
        plan: LoopSchedule,
        cond: &E,
        body: &[S],
        f: &IrFunction,
        indent: usize,
    ) {
        let pad = "    ".repeat(indent);
        let width = plan.width;
        let end = plan.end.0;
        let cursor = plan.cursor.0;
        let distance = width * plan.stride;
        let cut = body.len() - usize::from(plan.split.is_some());
        // Generate one original sequence of typed sites, including any
        // failing calls. Each copy has its own block for C temporaries.
        let start = self.c.len();
        let check = self.emit_checked_expr(cond, f, indent + 1);
        let guard = self.c.split_off(start);
        self.emit_stmts(&body[..cut], f, indent + 1);
        let sequence = self.c.split_off(start);
        if width > 1 {
            let _ = writeln!(self.c, "{pad}{{\n{pad}bool _exited = false;");
            if plan.split.is_some() {
                let _ = writeln!(self.c, "{pad}uint64_t _partials[{width}] = {{0}};");
            }
            let _ = writeln!(
                self.c,
                "#pragma clang loop unroll(disable)\n{pad}while (l_{cursor} <= l_{end} && l_{end} - l_{cursor} >= {distance}u) {{"
            );
            for lane in 0..width {
                let _ = writeln!(self.c, "{pad}    {{");
                self.c.push_str(&guard);
                let _ = writeln!(
                    self.c,
                    "{pad}    if (!({check})) {{ _exited = true; break; }}"
                );
                self.c.push_str(&sequence);
                if let Some((_, v)) = plan.split {
                    let _ = writeln!(
                        self.c,
                        "{pad}    _partials[{lane}] = laser_u64_add_wrap(_partials[{lane}], l_{});",
                        v.0
                    );
                }
                let _ = writeln!(self.c, "{pad}    }}");
            }
            let _ = writeln!(self.c, "{pad}}}");
            if let Some((a, _)) = plan.split {
                for lane in 0..width {
                    let _ = writeln!(
                        self.c,
                        "{pad}l_{0} = laser_u64_add_wrap(l_{0}, _partials[{lane}]);",
                        a.0
                    );
                }
            }
            let _ = writeln!(self.c, "{pad}if (!_exited) {{");
        }
        let _ = writeln!(
            self.c,
            "#pragma clang loop unroll(disable)\n{pad}while (1) {{"
        );
        self.c.push_str(&guard);
        let _ = writeln!(self.c, "{pad}    if (!({check})) break;");
        self.c.push_str(&sequence);
        self.emit_stmts(&body[cut..], f, indent + 1);
        let _ = writeln!(self.c, "{pad}}}");
        if width > 1 {
            let _ = writeln!(self.c, "{pad}}}\n{pad}}}");
        }
    }
}
