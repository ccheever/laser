//! @ref LLP 0049.010.000#one-body-for-proof-and-emission — close a
//! demanded call before proving it. Never translate a checker verdict.
use crate::{
    FnId, ImportedFnMeta, IrFunction, IrModule, IrStmt, ProgramIr, PureExpr, ScalarTy, Ty,
};
use laser_syntax::{ParamMode, Span};
use std::collections::{BTreeMap, BTreeSet};

type Key = (usize, FnId);
const MAX_DEPTH: usize = 96;
// K reserves the __k prefix for lowering. Length delimits the module
// name even when both components contain underscores.
const PREFIX: &str = "__kContract";

impl IrFunction {
    pub fn is_contract_copy(&self) -> bool {
        !self.is_pub && !self.export_abi && self.name.starts_with(PREFIX)
    }
}

impl ProgramIr {
    /// Run once on a freshly elaborated K project, before verification.
    /// The resulting modules must feed both replay and code generation.
    pub fn resolve_contract_calls(&mut self) {
        if self.k_sources.is_empty() || self.has_errors() {
            return;
        }
        let modules: BTreeMap<_, _> = self
            .modules
            .iter()
            .enumerate()
            .map(|(i, m)| (m.name.clone(), i))
            .collect();
        // Later consumers always see the unmodified source definitions.
        for i in (1..self.modules.len()).rev() {
            let (sources, rest) = self.modules.split_at_mut(i);
            let m = &mut rest[0];
            if !portable(m) || m.imported_fns.is_empty() {
                continue;
            }
            let mut plan = Plan {
                sources,
                modules: &modules,
                base: m.functions.len(),
                copies: vec![],
                ids: BTreeMap::new(),
                heights: BTreeMap::new(),
                peak: 0,
                remaining: 0,
                depth: 0,
                opaque: BTreeSet::new(),
            };
            for f in &mut m.functions {
                if !f.ensures.is_empty() || f.certify.bounds_eliminated || f.certify.no_trap {
                    plan.roots(&m.imported_fns, &mut f.body);
                }
            }
            if !plan.copies.is_empty() {
                for ((j, _), mut f) in plan.copies {
                    let module = &sources[j].name;
                    f.name = format!("{PREFIX}{}_{}_{}", module.len(), module, f.name);
                    m.functions.push(f);
                }
                crate::assign_site_ids(m);
            }
        }
    }
}

fn portable(m: &IrModule) -> bool {
    m.closed_calls && m.pointer_width.is_none() && laser_syntax::compact::module_name(&m.name)
}

struct Plan<'a> {
    sources: &'a [IrModule],
    modules: &'a BTreeMap<String, usize>,
    base: usize,
    copies: Vec<(Key, IrFunction)>,
    ids: BTreeMap<Key, FnId>,
    heights: BTreeMap<Key, Option<usize>>,
    peak: usize,
    remaining: usize,
    depth: usize,
    opaque: BTreeSet<Key>,
}

impl Plan<'_> {
    fn imported(&self, imports: &[ImportedFnMeta], stmt: &IrStmt) -> Option<Key> {
        let IrStmt::BuiltinCall {
            name,
            args,
            on_err_drops,
            ..
        } = stmt
        else {
            return None;
        };
        if !on_err_drops.is_empty() {
            return None;
        }
        let symbol = name.strip_prefix("__modcall_")?;
        let mut found = imports.iter().filter(|f| f.name == symbol);
        let import = found.next()?;
        let &j = self.modules.get(&import.module)?;
        let target = self.sources.get(j)?.imported_target(import)?;
        if found.next().is_some()
            || args.len() != import.params.len()
            || !args
                .iter()
                .zip(&import.params)
                .all(|((mode, e), (_, expected, ty, project))| {
                    *mode == ParamMode::In && mode == expected && e.ty() == *ty && !project
                })
        {
            return None;
        }
        Some((j, target.id))
    }

    fn roots(&mut self, imports: &[ImportedFnMeta], body: &mut [IrStmt]) {
        use IrStmt::*;
        for s in body {
            match s {
                BuiltinCall { .. } => {
                    let Some(key) = self.imported(imports, s) else {
                        continue;
                    };
                    if self.opaque.contains(&key)
                        || self.sources[key.0].func(key.1).ensures.is_empty()
                    {
                        continue;
                    }
                    let BuiltinCall { span, .. } = s else {
                        unreachable!()
                    };
                    if let Some(&id) = self.ids.get(&key) {
                        localize(s, id);
                        continue;
                    }
                    let mark = self.copies.len();
                    self.heights.clear();
                    self.peak = 0;
                    self.remaining = 4096;
                    self.depth = 0;
                    if let Some(id) = self.intern(key, *span) {
                        localize(s, id);
                    } else {
                        // An incomplete closure must leave no extra definitions,
                        // unresolved transitive imports or changed caller sites.
                        for (k, _) in self.copies.drain(mark..) {
                            self.ids.remove(&k);
                        }
                        self.opaque.insert(key);
                    }
                }
                If {
                    then_body,
                    else_body,
                    ..
                } => {
                    self.roots(imports, then_body);
                    self.roots(imports, else_body);
                }
                ForCounted { body, .. } | While { body, .. } => self.roots(imports, body),
                SwitchInt { arms, default, .. } => {
                    for a in arms {
                        self.roots(imports, &mut a.body);
                    }
                    self.roots(imports, default);
                }
                Match { arms, .. } => {
                    for a in arms {
                        self.roots(imports, &mut a.body);
                    }
                }
                WithLock { body, .. } => self.roots(imports, body),
                _ => {}
            }
        }
    }

    fn intern(&mut self, key: Key, span: Span) -> Option<FnId> {
        // Charge the whole dependency graph to each requested import.
        // A repeat in this traversal is either a diamond or a back edge.
        if let Some(height) = self.heights.get(&key).copied() {
            // Visiting means a cycle. A completed diamond arm saves
            // construction work, but still counts on this deeper path.
            let peak = self.depth + height?;
            if peak > MAX_DEPTH {
                return None;
            }
            self.peak = self.peak.max(peak);
            return self.ids.get(&key).copied();
        }
        self.heights.insert(key, None);
        let parent_peak = self.peak;
        self.peak = self.depth;
        let m = self.sources.get(key.0)?;
        let f = m.functions.get(key.1.0 as usize)?;
        if self.heights.len() > 64
            || !portable(m)
            || f.id != key.1
            || f.operation.is_some()
            || !f.validated.is_empty()
            || f.view_method
            || f.facets.fail_sum.is_some()
            || f.facets.raw
            || f.facets.must_tail
            || f.facets.preserve_none
            || !matches!(f.ret_ty, Ty::Scalar(_))
            || !plain(f.ret_ty)
        {
            return None;
        }
        self.remaining = self.remaining.checked_sub(1 + f.locals.len())?;
        if f.locals
            .iter()
            .any(|l| !plain(l.ty) || l.is_project || (l.is_param && l.mode != ParamMode::In))
        {
            return None;
        }
        // Construct only admitted nodes. In particular a rejected ROM
        // literal or an oversized statement list is never cloned wholesale.
        let requires = self.expressions(&f.requires, span)?;
        let ensures = self.expressions(&f.ensures, span)?;
        let body = self.close(key.0, &f.body, span)?;
        self.heights.insert(key, Some(self.peak - self.depth));
        self.peak = parent_peak.max(self.peak);
        if let Some(id) = self.ids.get(&key) {
            return Some(*id);
        }
        let id = FnId((self.base + self.copies.len()).try_into().ok()?);
        let mut locals = f.locals.clone();
        for l in &mut locals {
            l.span = span;
        }
        // Keep original definitions in their own source maps. The
        // supplemental checks here refer to the first importing use.
        let copy = IrFunction {
            id,
            operation: None,
            name: f.name.clone(),
            is_pub: false,
            export_abi: false,
            params: f.params.clone(),
            ret_ty: f.ret_ty,
            facets: f.facets,
            certify: f.certify,
            validated: vec![],
            view_method: false,
            requires,
            ensures,
            locals,
            body,
            header_span: span,
            span,
        };
        self.ids.insert(key, id);
        self.copies.push((key, copy));
        Some(id)
    }

    fn expressions(&mut self, values: &[PureExpr], span: Span) -> Option<Vec<PureExpr>> {
        values.iter().map(|e| self.expr(e, span)).collect()
    }

    fn expr(&mut self, e: &PureExpr, span: Span) -> Option<PureExpr> {
        use PureExpr::*;
        self.remaining = self.remaining.checked_sub(1)?;
        if !plain(e.ty()) {
            return None;
        }
        self.descend()?;
        let value = match *e {
            Int(x, t, _) => Int(x, t, span),
            Bool(x, _) => Bool(x, span),
            Byte(x, _) => Byte(x, span),
            Local(id, t, _) => Local(id, t, span),
            ResultVal(t, _) => ResultVal(t, span),
            SliceLen { slice, .. } => SliceLen { slice, span },
            Cast {
                ref expr,
                to,
                sign_ext_bits,
                ..
            } => Cast {
                expr: Box::new(self.expr(expr, span)?),
                to,
                sign_ext_bits,
                span,
            },
            Unary {
                op, ref expr, ty, ..
            } => Unary {
                op,
                expr: Box::new(self.expr(expr, span)?),
                ty,
                unchecked: false,
                site_id: u32::MAX,
                span,
            },
            Binary {
                op,
                ref lhs,
                ref rhs,
                ty,
                ..
            } => Binary {
                op,
                lhs: Box::new(self.expr(lhs, span)?),
                rhs: Box::new(self.expr(rhs, span)?),
                ty,
                unchecked: false,
                site_id: u32::MAX,
                span,
            },
            _ => return None,
        };
        self.depth -= 1;
        Some(value)
    }

    // A short chain can still alternate deeply nested branches and
    // calls. Bound the combined traversal, even for many small helpers.
    fn descend(&mut self) -> Option<()> {
        self.depth += 1;
        self.peak = self.peak.max(self.depth);
        (self.depth <= MAX_DEPTH).then_some(())
    }

    fn close(&mut self, j: usize, body: &[IrStmt], span: Span) -> Option<Vec<IrStmt>> {
        use IrStmt::*;
        self.descend()?;
        let mut out = Vec::new();
        for s in body {
            self.remaining = self.remaining.checked_sub(1)?;
            out.push(match *s {
                Call {
                    dst,
                    ref args,
                    is_try: false,
                    ref on_err_drops,
                    ..
                }
                | BuiltinCall {
                    dst,
                    ref args,
                    ref on_err_drops,
                    ..
                } if on_err_drops.is_empty() => {
                    let key = match s {
                        Call { callee, .. } => (j, *callee),
                        _ => self.imported(&self.sources[j].imported_fns, s)?,
                    };
                    let callee = self.intern(key, span)?;
                    let mut values = Vec::new();
                    for (mode, arg) in args {
                        if *mode != ParamMode::In {
                            return None;
                        }
                        values.push((*mode, self.expr(arg, span)?));
                    }
                    Call {
                        dst,
                        callee,
                        args: values,
                        is_try: false,
                        on_err_drops: vec![],
                        requires_unchecked: false,
                        site_id: u32::MAX,
                        span,
                    }
                }
                Let { dst, ref value, .. } => Let {
                    dst,
                    value: self.expr(value, span)?,
                    span,
                },
                Assign { dst, ref value, .. } => Assign {
                    dst,
                    value: self.expr(value, span)?,
                    span,
                },
                Return {
                    value: Some(ref value),
                    ..
                } => Return {
                    value: Some(self.expr(value, span)?),
                    span,
                },
                SliceLoad {
                    dst,
                    slice,
                    ref index,
                    ..
                } => SliceLoad {
                    dst,
                    slice,
                    index: self.expr(index, span)?,
                    unchecked: false,
                    site_id: u32::MAX,
                    span,
                },
                SliceReadLe {
                    dst,
                    slice,
                    ref index,
                    width,
                    signed,
                    ..
                } => SliceReadLe {
                    dst,
                    slice,
                    index: self.expr(index, span)?,
                    width,
                    signed,
                    unchecked: false,
                    site_id: u32::MAX,
                    span,
                },
                SliceTail {
                    dst,
                    slice,
                    ref off,
                    writable: false,
                    ..
                } => SliceTail {
                    dst,
                    slice,
                    off: self.expr(off, span)?,
                    writable: false,
                    unchecked: false,
                    site_id: u32::MAX,
                    span,
                },
                SliceTake {
                    dst,
                    slice,
                    ref len,
                    writable: false,
                    ..
                } => SliceTake {
                    dst,
                    slice,
                    len: self.expr(len, span)?,
                    writable: false,
                    unchecked: false,
                    site_id: u32::MAX,
                    span,
                },
                If {
                    ref cond,
                    ref then_body,
                    ref else_body,
                    ..
                } => If {
                    cond: self.expr(cond, span)?,
                    then_body: self.close(j, then_body, span)?,
                    else_body: self.close(j, else_body, span)?,
                    span,
                },
                ForCounted {
                    iv,
                    ref start,
                    ref end,
                    ref invariants,
                    ref body,
                    ..
                } => ForCounted {
                    iv,
                    start: self.expr(start, span)?,
                    end: self.expr(end, span)?,
                    invariants: self.expressions(invariants, span)?,
                    body: self.close(j, body, span)?,
                    span,
                },
                While {
                    ref cond,
                    guard_len,
                    ref invariants,
                    ref decreases,
                    ref body,
                    ..
                } => While {
                    cond: self.expr(cond, span)?,
                    guard_len,
                    invariants: self.expressions(invariants, span)?,
                    decreases: match decreases {
                        Some(e) => Some(self.expr(e, span)?),
                        None => None,
                    },
                    body: self.close(j, body, span)?,
                    span,
                },
                Break(_) => Break(span),
                Continue(_) => Continue(span),
                _ => return None,
            })
        }
        self.depth -= 1;
        Some(out)
    }
}

fn plain(ty: Ty) -> bool {
    matches!(ty,Ty::Scalar(s) | Ty::Slice{elem:s,writable:false}
        if matches!(s,ScalarTy::U8|ScalarTy::U32|ScalarTy::I32|ScalarTy::U64|ScalarTy::I64|ScalarTy::Bool))
}

fn localize(stmt: &mut IrStmt, callee: FnId) {
    let IrStmt::BuiltinCall {
        dst,
        args,
        on_err_drops,
        span,
        ..
    } = stmt
    else {
        unreachable!()
    };
    *stmt = IrStmt::Call {
        dst: *dst,
        callee,
        args: std::mem::take(args),
        is_try: false,
        on_err_drops: std::mem::take(on_err_drops),
        requires_unchecked: false,
        site_id: u32::MAX,
        span: *span,
    };
}
