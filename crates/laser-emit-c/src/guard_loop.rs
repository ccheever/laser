//! Optional native loop versioning. A failed guard selects the ordinary loop
//! from iteration zero, including its original order of writes and traps.
//! @ref LLP 0018.000#summary — leave verification, forced checks and audit code independent.
use crate::emit::CEmitter;
use laser_ir::*;
use laser_syntax::{BinOp, ParamMode};
use std::{collections::BTreeMap, fmt::Write as _};

const U32_TY: Ty = Ty::Scalar(ScalarTy::U32);

struct Guard<'a> {
    f: &'a IrFunction,
    iv: LocalId,
    tests: Vec<String>,
    high: String,
    dynamic: u32,
    budget: usize,
    // Only a recognized transfer establishes a complete set of scalar writes.
    transfer_writes: Option<[LocalId; 2]>,
    indices: BTreeMap<u32, String>,
}

impl Guard<'_> {
    fn check(&mut self, unchecked: bool) {
        self.dynamic += u32::from(!unchecked);
    }

    // Derive the low endpoint, high endpoint and actual index together.
    // Only the closed transfer plan can also read stable outer locals.
    fn endpoints(&mut self, expr: &PureExpr) -> Option<[String; 3]> {
        self.budget = self.budget.checked_sub(1)?;
        if expr.ty() != U32_TY {
            return None;
        }
        match expr {
            PureExpr::Int(n, ..) if u32::try_from(*n).is_ok() => {
                Some(std::array::from_fn(|_| format!("UINT64_C({n})")))
            }
            PureExpr::Local(id, ..) if *id == self.iv => Some([
                "UINT64_C(0)".into(),
                self.high.clone(),
                format!("((uint64_t)l_{})", id.0),
            ]),
            PureExpr::Local(id, ..) => {
                let l = &self.f.locals[id.0 as usize];
                let stable = if l.is_param {
                    l.mode == ParamMode::In && !l.is_mut
                } else {
                    self.transfer_writes
                        .is_some_and(|writes| !writes.contains(id))
                };
                if l.is_project || l.ty != U32_TY || !stable {
                    return None;
                }
                let s = format!("((uint64_t)l_{})", id.0);
                Some([s.clone(), s.clone(), s])
            }
            PureExpr::Binary {
                op,
                lhs,
                rhs,
                unchecked,
                ..
            } => {
                let op = match op {
                    BinOp::Add => "+",
                    BinOp::Sub => "-",
                    BinOp::Mul
                        if matches!(**lhs, PureExpr::Int(..))
                            || matches!(**rhs, PureExpr::Int(..)) =>
                    {
                        "*"
                    }
                    _ => return None,
                };
                let a = self.endpoints(lhs)?;
                let b = self.endpoints(rhs)?;
                let results = std::array::from_fn(|i| format!("({} {op} {})", a[i], b[i]));
                // Children are guarded first. A product of two u32s always
                // fits in u64. Check operand order before subtracting, without
                // depending on C integer promotions for a negative difference.
                // Every intermediate is affine, so both endpoints suffice.
                for i in 0..2 {
                    self.tests.push(if op == "-" {
                        format!("{} >= {}", a[i], b[i])
                    } else {
                        format!("{} <= UINT32_MAX", results[i])
                    });
                }
                self.check(*unchecked);
                Some(results)
            }
            _ => None,
        }
    }

    fn access(&mut self, id: LocalId, index: &PureExpr, site: u32, unchecked: bool) -> Option<()> {
        let p = &self.f.locals[id.0 as usize];
        if !p.is_param || p.is_project || !matches!(p.mode, ParamMode::In | ParamMode::InOut) {
            return None;
        }
        let len = match p.ty {
            Ty::Arena(_) | Ty::ArenaScalar(_) | Ty::ArenaHandle(_) => {
                format!("l_{}->len", id.0)
            }
            Ty::Slice { .. } => format!("l_{}.len", id.0),
            _ => return None,
        };
        let [first, last, index] = self.endpoints(index)?;
        if self.indices.insert(site, index).is_some() {
            return None;
        }
        for end in [first, last] {
            self.tests.push(format!("{end} < {len}"));
        }
        self.check(unchecked);
        Some(())
    }
}

// Copy only ordinary data. No calls, control flow, assignments, mutations of
// descriptors or bounds, or arithmetic hidden inside stored values.
fn copied(v: &PureExpr) -> bool {
    match v {
        PureExpr::Local(_, Ty::Scalar(_) | Ty::Record(_), _)
        | PureExpr::Int(..)
        | PureExpr::Float(..)
        | PureExpr::Byte(..)
        | PureExpr::Bool(..) => true,
        PureExpr::RecordLit { fields, .. } => fields.iter().all(copied),
        PureExpr::FieldGet { base, .. } => copied(base),
        _ => false,
    }
}

struct Version {
    saved_index: Option<(LocalId, String)>,
    addition: Option<u32>,
    tests: String,
    indices: BTreeMap<u32, String>,
    dynamic: u32,
}

// @ref LLP 0043.042.001#guarded-transfer — the destination index is saved
// before the read. The two temporary writes must not affect either index.
fn transfer(g: &mut Guard<'_>, body: &[IrStmt]) -> Option<(LocalId, String)> {
    let [
        IrStmt::Let {
            dst: saved,
            value: target,
            ..
        },
        IrStmt::SliceLoad {
            dst: word,
            slice: src,
            index,
            site_id: read,
            unchecked: ru,
            ..
        },
        IrStmt::SliceStore {
            slice: dst,
            index: PureExpr::Local(at, U32_TY, _),
            value: PureExpr::Local(value, U32_TY, _),
            site_id: write,
            unchecked: wu,
            ..
        },
    ] = body
    else {
        return None;
    };
    let temp = |id: LocalId| {
        let l = &g.f.locals[id.0 as usize];
        id != g.iv && l.is_temp && !l.is_param && !l.is_project && l.ty == U32_TY
    };
    if saved != at || word != value || saved == word || !temp(*saved) || !temp(*word) {
        return None;
    }
    for id in [src, dst] {
        let Ty::Slice {
            elem: ScalarTy::U32,
            ..
        } = g.f.locals[id.0 as usize].ty
        else {
            return None;
        };
    }
    g.transfer_writes = Some([*saved, *word]);
    g.access(*dst, target, *write, *wu)?;
    g.access(*src, index, *read, *ru)?;
    // Use the saved u32 at the store, just as in the original body.
    let expr = g.indices.insert(*write, format!("l_{}", saved.0))?;
    Some((*saved, expr))
}

fn ordinary(g: &mut Guard<'_>, body: &[IrStmt]) -> Option<()> {
    let (iv, f) = (g.iv, g.f);
    let fresh = |id: LocalId| id != iv && !f.locals[id.0 as usize].is_param;
    for s in body {
        match s {
            IrStmt::Let { dst, value, .. } if fresh(*dst) && copied(value) => {}
            IrStmt::ArenaGet {
                dst,
                arena: id,
                index,
                site_id,
                unchecked,
                ..
            }
            | IrStmt::SliceLoad {
                dst,
                slice: id,
                index,
                site_id,
                unchecked,
                ..
            } if fresh(*dst) => g.access(*id, index, *site_id, *unchecked)?,
            IrStmt::ArenaSet {
                arena: id,
                index,
                site_id,
                value,
                unchecked,
                ..
            }
            | IrStmt::SliceStore {
                slice: id,
                index,
                site_id,
                value,
                unchecked,
                ..
            } if copied(value) => g.access(*id, index, *site_id, *unchecked)?,
            _ => return None,
        }
    }
    Some(())
}

fn plan(
    f: &IrFunction,
    iv: LocalId,
    end_tmp: u32,
    body: &[IrStmt],
    transfers: bool,
) -> Option<Version> {
    if body.len() > 24 || f.locals[iv.0 as usize].ty != U32_TY {
        return None;
    }
    let start = || Guard {
        f,
        iv,
        tests: vec![format!("_end_{end_tmp} != 0")],
        high: format!("((uint64_t)_end_{end_tmp} - UINT64_C(1))"),
        dynamic: 0,
        budget: 48,
        transfer_writes: None,
        indices: BTreeMap::new(),
    };
    let mut g = start();
    let saved_index = if ordinary(&mut g, body).is_some() {
        None
    } else if transfers && body.len() == 3 {
        g = start();
        Some(transfer(&mut g, body)?)
    } else {
        return None;
    };
    if g.dynamic == 0 {
        return None;
    }
    Some(Version {
        saved_index,
        addition: None,
        tests: g.tests.join(" &&\n        "),
        indices: g.indices,
        dynamic: g.dynamic,
    })
}

impl CEmitter<'_> {
    // Only sites on the true edge use the guarded expression. No writes
    // to the verifier's unchecked bits, including on temporary IR copies.
    pub(crate) fn access_index(
        &mut self,
        index: &PureExpr,
        site: u32,
        unchecked: bool,
        f: &IrFunction,
        indent: usize,
    ) -> (String, Option<&'static str>) {
        if let Some(s) = self.guarded_indices.get(&site) {
            (s.clone(), None)
        } else {
            (
                self.emit_checked_expr(index, f, indent),
                self.check_trap_code(unchecked, "LASER_TRAP_BOUNDS"),
            )
        }
    }

    pub(crate) fn counted_loop(
        &mut self,
        iv: LocalId,
        start: &PureExpr,
        end: &PureExpr,
        body: &[IrStmt],
        f: &IrFunction,
        indent: usize,
    ) {
        let pad = "    ".repeat(indent);
        let s_s = self.emit_checked_expr(start, f, indent);
        let e_s = self.emit_checked_expr(end, f, indent);
        let iv_cty = crate::ffi::c_ty(f.locals[iv.0 as usize].ty, self.module);
        let end_tmp = self.next_tmp();
        writeln!(self.c, "{pad}{iv_cty} _end_{end_tmp} = ({iv_cty})({e_s});").unwrap();
        let header = format!(
            "for (l_{} = ({iv_cty})({s_s}); l_{} < _end_{end_tmp}; l_{}++) {{",
            iv.0, iv.0, iv.0
        );
        let version = if (self.opts.guard_loops || self.opts.guard_sums)
            && !self.opts.force_all_checks
            && !self.opts.audit_deleted_checks
            && matches!(start, PureExpr::Int(0, U32_TY, _))
            && end.ty() == U32_TY
        {
            let src = crate::checked_pair::Source {
                f,
                iv,
                start,
                end,
                body,
                opts: &self.opts,
            };
            if self.opts.guard_sums
                && let Some((tests, site)) = crate::checked_pair::guard(src, end_tmp)
                    .inspect(|(_, site)| self.validated_pairs.push(*site))
                    .or_else(|| crate::guard_sum::sum_guard(f, iv, end_tmp, body))
            {
                Some(Version {
                    saved_index: None,
                    tests,
                    indices: BTreeMap::new(),
                    dynamic: 1,
                    addition: Some(site),
                })
            } else if self.opts.guard_loops {
                let transfers = self.prefix_output.is_none() && !self.guard_ranges;
                plan(f, iv, end_tmp, body, transfers)
            } else {
                None
            }
        } else {
            None
        };
        // stable() rejects nested loops, so only an innermost loop can
        // have borrowed arena bindings. The enclosing IV still needs saving.
        debug_assert!(self.loop_arenas.is_empty());
        let outer_iv = self.bounded_iv;
        self.bounded_iv = self.remainder_iv(iv, start, end, f);
        let mut depth = indent;
        // @ref LLP 0036.004#revised-trial — the end is already snapped.
        // Prefix output excludes the other loop transforms.
        let range = self.output_range(f, iv, start, end, body);
        let guarded = version.is_some() || range.is_some();
        if let Some(r) = range {
            debug_assert!(version.is_none());
            self.open_range(r, f, end_tmp, &header, indent);
            depth += 1;
        }
        if let Some(Version {
            tests: test,
            saved_index,
            addition,
            indices,
            dynamic,
        }) = version
        {
            self.guarded_loops += 1;
            self.guarded_sums += u32::from(addition.is_some());
            self.guarded_add = addition;
            self.guarded_checks += dynamic;
            writeln!(
                self.c,
                "{pad}/* Runtime loop guards. Original loop on any failure. */\n{pad}if ({test}) {{"
            )
            .unwrap();
            let counts = (
                self.checks_emitted,
                self.checks_elided,
                self.bounded_remainders,
            );
            depth += 1;
            self.guarded_indices = indices;
            self.bind_loop_arenas(body, f, &format!("{pad}    "));
            writeln!(self.c, "{pad}    {header}").unwrap();
            if let Some((id, expr)) = saved_index {
                writeln!(self.c, "{pad}        l_{} = (uint32_t)({expr});", id.0).unwrap();
                self.emit_stmts(&body[1..], f, depth + 1);
            } else {
                self.emit_stmts(body, f, depth + 1);
            }
            self.guarded_indices.clear();
            self.loop_arenas.clear();
            writeln!(self.c, "{pad}    }}\n{pad}}} else {{").unwrap();
            // The fast copy contributes no new static verification sites.
            (
                self.checks_emitted,
                self.checks_elided,
                self.bounded_remainders,
            ) = counts;
            self.guarded_add = None;
        }
        let inner = "    ".repeat(depth);
        self.bind_loop_arenas(body, f, &inner);
        writeln!(self.c, "{inner}{header}").unwrap();
        self.emit_stmts(body, f, depth + 1);
        self.loop_arenas.clear();
        writeln!(self.c, "{inner}}}").unwrap();
        self.bounded_iv = outer_iv;
        if guarded {
            writeln!(self.c, "{pad}}}").unwrap();
        }
    }
}
