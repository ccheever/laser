//! @ref LLP 0046.040.002.000#review-revision — a fact is the true
//! result of a particular call on whole parameters or exact named loans, until a possible edit.
//! Neither a pointer comparison nor a Boolean supplied by the user
//! establishes it. No check mask or runtime token is produced here.
use crate::{
    Diagnostic, FnId, IrFunction, IrModule, IrStmt, LocalId, PureExpr, ScalarTy, Severity, Ty,
    Validation,
};
use laser_syntax::{Expr, FileAst, Item, ParamMode, Span, UnaryOp};
use std::collections::{BTreeMap, BTreeSet};

mod writes;
use writes::{Facts, Places, editable};
type Args = [(ParamMode, PureExpr)];

fn error(span: Span, message: impl Into<String>) -> Diagnostic {
    Diagnostic {
        code: "LSR0121",
        severity: Severity::Error,
        span,
        message: message.into(),
        hint: None,
    }
}

fn unparen(mut e: &Expr) -> &Expr {
    while let Expr::Paren(inner, _) = e {
        e = inner
    }
    e
}

fn input(f: &IrFunction, id: LocalId) -> bool {
    let l = &f.locals[id.0 as usize];
    l.is_param
        && !l.is_mut
        && !l.is_project
        && l.mode == ParamMode::In
        && matches!(
            l.ty,
            Ty::Slice {
                writable: false,
                elem: ScalarTy::U8 | ScalarTy::U32 | ScalarTy::U64
            }
        )
}

// Closed leaf. In particular a predicate may loop and trap, but cannot
// delegate to a foreign function, a host operation or another validator.
fn leaf(code: &[IrStmt]) -> bool {
    use IrStmt::*;
    code.iter().all(|s| match s {
        Let { .. }
        | Assign { .. }
        | SliceLoad { .. }
        | SliceEqAt { .. }
        | SliceReadLe { .. }
        | SliceTail {
            writable: false, ..
        }
        | SliceTake {
            writable: false, ..
        }
        | Return { .. }
        | Break(_)
        | Continue(_) => true,
        If {
            then_body,
            else_body,
            ..
        } => leaf(then_body) && leaf(else_body),
        ForCounted { body, .. } | While { body, .. } => leaf(body),
        _ => false,
    })
}

fn validator_shape(v: &IrFunction, arity: usize) -> bool {
    v.ret_ty == Ty::Scalar(ScalarTy::Bool)
        && !v.params.is_empty()
        && v.params.len() == arity
        && v.operation.is_none()
        && v.facets.fail_sum.is_none()
        && !v.facets.raw
        && leaf(&v.body)
        && v.params.iter().all(|&p| input(v, p))
}

fn resolve(
    m: &IrModule,
    f: &IrFunction,
    e: &Expr,
    names: &BTreeMap<&str, FnId>,
) -> Result<Validation, Diagnostic> {
    let span = e.span();
    let bad = || {
        error(
            span,
            "validated needs a local Boolean validator on immutable slice parameters",
        )
    };
    let Expr::Call { callee, args, .. } = unparen(e) else {
        return Err(bad());
    };
    let Expr::Ident(name, _) = callee.as_ref() else {
        return Err(bad());
    };
    let &validator = names.get(name.as_str()).ok_or_else(bad)?;
    let v = m.func(validator);
    if v.is_pub || v.export_abi {
        return Err(error(span, "validated needs a private validator"));
    }
    if !validator_shape(v, args.len()) {
        return Err(error(
            span,
            format!(
                "`{name}` must be a local read-only Boolean leaf with {} immutable slice parameters",
                args.len()
            ),
        ));
    }
    let mut inputs = Vec::new();
    let named = args.len() >= 4
        || v.params
            .windows(2)
            .any(|ps| v.locals[ps[0].0 as usize].ty == v.locals[ps[1].0 as usize].ty);
    for (&p, a) in v.params.iter().zip(args) {
        let param = &v.locals[p.0 as usize];
        if a.mode.is_some() || a.label.as_ref().map_or(named, |s| s != &param.name) {
            return Err(error(
                a.span,
                format!("use `{}:` for this input of `{name}`", param.name),
            ));
        }
        let Expr::Ident(arg, _) = unparen(&a.value) else {
            return Err(bad());
        };
        let mut slots = f
            .params
            .iter()
            .copied()
            .filter(|id| f.locals[id.0 as usize].name == *arg);
        let id = slots.next().ok_or_else(bad)?;
        if slots.next().is_some() || !input(f, id) || f.locals[id.0 as usize].ty != param.ty {
            return Err(error(
                a.span,
                format!(
                    "`{arg}` must be a whole immutable input of the same slice type as `{}`",
                    param.name
                ),
            ));
        }
        inputs.push(id);
    }
    Ok(Validation { validator, inputs })
}

pub(crate) fn check(m: &mut IrModule, ast: &FileAst, closed: bool) {
    if m.has_errors()
        || !ast
            .items
            .iter()
            .any(|it| matches!(it,Item::Fn(d) if !d.validated.is_empty() || d.attrs.iter().any(|a| a.name == "view_method")))
    {
        return;
    }
    // Resolve *after* specialization and renumbering. A template that
    // disappears without any instances must not lose a requirement.
    let mut clauses = Vec::new();
    {
        let names: BTreeMap<_, _> = m
            .functions
            .iter()
            .map(|f| (f.name.as_str(), f.id))
            .collect();
        for item in &ast.items {
            let Item::Fn(d) = item else { continue };
            for expr in &d.validated {
                let Some(&id) = names.get(d.name.as_str()) else {
                    m.diagnostics.push(error(
                        expr.span(),
                        "validated requires an ordinary private K function",
                    ));
                    continue;
                };
                let f = m.func(id);
                if !closed
                    || !m.externs.is_empty()
                    || f.export_abi
                    || f.is_pub
                    || f.operation.is_some()
                    || f.name == "main"
                    || f.name.starts_with("test_")
                {
                    m.diagnostics.push(error(
                        expr.span(),
                        "validated requires a private helper in a closed K program",
                    ));
                    continue;
                }
                match resolve(m, f, expr, &names) {
                    Ok(fact) => clauses.push((id, expr.span(), fact)),
                    Err(diag) => m.diagnostics.push(diag),
                }
            }
        }
    }
    let validators: BTreeSet<_> = clauses.iter().map(|(_, _, v)| v.validator).collect();
    for (id, span, fact) in clauses {
        let f = &mut m.functions[id.0 as usize];
        if validators.contains(&id) {
            m.diagnostics
                .push(error(span, "a validator cannot itself require validation"));
        } else if f.validated.contains(&fact) {
            m.diagnostics
                .push(error(span, "duplicate validation requirement"));
        } else {
            f.validated.push(fact)
        }
    }
    if m.has_errors() {
        return;
    }
    if m.functions.iter().any(|f| f.view_method)
        && let Err(e) = m.borrowed_methods()
    {
        m.diagnostics.push(e);
        return;
    }
    m.diagnostics.extend(call_errors(m, &validators))
}

// @ref LLP 0046.044.007#revision — repeat the flow check on the
// final resolved calls before sharing validator results at a machine site.
pub(super) fn recheck(m: &IrModule) -> Result<(), String> {
    let mut validators = BTreeSet::new();
    for f in &m.functions {
        let mut changed = false;
        crate::visit_operand_writes(&f.body, &mut |dst| {
            changed |= f.params.contains(&dst) && input(f, dst);
        });
        if changed {
            return Err(format!("immutable field input changed in {}", f.name));
        }
        for fact in &f.validated {
            let v = m.func(fact.validator);
            if f.is_pub
                || f.export_abi
                || v.is_pub
                || v.export_abi
                || !v.validated.is_empty()
                || !validator_shape(v, fact.inputs.len())
                || !fact.inputs.iter().zip(&v.params).all(|(&a, &b)| {
                    f.params.contains(&a)
                        && input(f, a)
                        && f.locals[a.0 as usize].ty == v.locals[b.0 as usize].ty
                })
            {
                return Err(
                    "field reuse needs a private read-only validator and whole immutable inputs"
                        .into(),
                );
            }
            validators.insert(v.id);
        }
    }
    match call_errors(m, &validators).into_iter().next() {
        Some(error) => Err(error.message),
        None => Ok(()),
    }
}

fn call_errors(m: &IrModule, validators: &BTreeSet<FnId>) -> Vec<Diagnostic> {
    let mut problems = Vec::new();
    for f in &m.functions {
        let places = match Places::new(f) {
            Ok(p) => p,
            Err(d) => {
                problems.push(d);
                continue;
            }
        };
        let mut cx = Context {
            m,
            f,
            validators,
            places,
            problems: &mut problems,
        };
        let mut facts = f.validated.iter().cloned().collect();
        cx.block(&f.body, &mut facts);
    }
    problems
}

impl Validation {
    pub fn describe(&self, m: &IrModule, owner: &IrFunction) -> String {
        let v = m.func(self.validator);
        let args = v
            .params
            .iter()
            .zip(&self.inputs)
            .map(|(&p, &x)| {
                format!(
                    "{}: {}",
                    v.locals[p.0 as usize].name, owner.locals[x.0 as usize].name
                )
            })
            .collect::<Vec<_>>();
        format!("{}({})", v.name, args.join(", "))
    }
}

struct Context<'a> {
    m: &'a IrModule,
    f: &'a IrFunction,
    validators: &'a BTreeSet<FnId>,
    places: Places,
    problems: &'a mut Vec<Diagnostic>,
}

impl Context<'_> {
    fn slots(&self, args: &Args, positions: impl Iterator<Item = usize>) -> Option<Vec<LocalId>> {
        positions
            .map(|i| match args.get(i)? {
                (ParamMode::In, PureExpr::Local(id, _, _))
                    if input(self.f, *id)
                        || editable(self.f, *id)
                        || (!self.f.locals[id.0 as usize].is_temp && self.places.known(*id)) =>
                {
                    Some(*id)
                }
                _ => None,
            })
            .collect()
    }

    fn call(&mut self, callee: FnId, args: &Args, span: Span, facts: &Facts) {
        let target = self.m.func(callee);
        for need in &target.validated {
            let positions = need
                .inputs
                .iter()
                .map(|p| target.params.iter().position(|x| x == p).unwrap());
            let Some(inputs) = self.slots(args, positions) else {
                self.problems.push(error(
                    span,
                    format!(
                        "`{}` requires {} on whole immutable or exclusively editable caller parameters or stable named split loans",
                        target.name,
                        need.describe(self.m, target)
                    ),
                ));
                continue;
            };
            let bound = Validation {
                validator: need.validator,
                inputs,
            };
            if !facts.contains(&bound) {
                let guard = bound.describe(self.m, self.f);
                let mut e = error(
                    span,
                    format!(
                        "call to `{}` needs successful validation by `{guard}` on every path",
                        target.name
                    ),
                );
                if let Some(write) = facts.invalidated.get(&bound) {
                    let source = &self.m.source;
                    if let Some(text) = source.get(write.start as usize..write.end as usize) {
                        let line = source[..write.start as usize]
                            .bytes()
                            .filter(|b| *b == b'\n')
                            .count()
                            + 1;
                        let op = text
                            .lines()
                            .next()
                            .unwrap_or("")
                            .trim()
                            .chars()
                            .take(90)
                            .collect::<String>();
                        e.message
                            .push_str(&format!(" (possible edit on lowered line {line}, `{op}`)"));
                    }
                }
                e.hint = Some(format!(
                    "guard this call with `if {guard}:` or return when the validator fails"
                ));
                self.problems.push(e);
            }
        }
    }

    // Only the compiler's own immediately preceding call result may
    // introduce a fact. Never infer success from a name, label or shape.
    fn guard(&self, prev: Option<&IrStmt>, cond: &PureExpr) -> Option<(bool, Validation)> {
        let IrStmt::Call {
            callee,
            args,
            dst: Some(dst),
            is_try: false,
            ..
        } = prev?
        else {
            return None;
        };
        if !self.validators.contains(callee) || !self.f.locals[dst.0 as usize].is_temp {
            return None;
        }
        let (positive, test) = match cond {
            PureExpr::Unary {
                op: UnaryOp::Not,
                expr,
                ..
            } => (false, expr.as_ref()),
            _ => (true, cond),
        };
        if !matches!(test,PureExpr::Local(id,Ty::Scalar(ScalarTy::Bool),_) if id==dst) {
            return None;
        }
        let inputs = self.slots(args, 0..args.len())?;
        Some((
            positive,
            Validation {
                validator: *callee,
                inputs,
            },
        ))
    }

    // Return whether there is an ordinary successor within this block.
    // Loops can execute zero times. Locks and matches can have give exits.
    // Inspect every nested call without exporting new facts from them.
    fn block(&mut self, code: &[IrStmt], facts: &mut Facts) -> bool {
        use IrStmt::*;
        let mut live = true;
        let mut prev = None;
        for s in code {
            match s {
                Call {
                    callee, args, span, ..
                } => self.call(*callee, args, *span, facts),
                Tailcall {
                    callee_id: Some(id),
                    args,
                    span,
                    ..
                } => {
                    self.call(*id, args, *span, facts);
                    live = false;
                }
                If {
                    cond,
                    then_body,
                    else_body,
                    ..
                } => {
                    let mut yes = facts.clone();
                    let mut no = facts.clone();
                    if let Some((positive, fact)) = self.guard(prev, cond) {
                        if positive {
                            yes.insert(fact);
                        } else {
                            no.insert(fact);
                        }
                    }
                    let t = self.block(then_body, &mut yes);
                    let e = self.block(else_body, &mut no);
                    match (t, e) {
                        (true, true) => {
                            yes.intersect(no);
                            *facts = yes;
                        }
                        (true, false) => *facts = yes,
                        (false, true) => *facts = no,
                        (false, false) => live = false,
                    }
                }
                While { body, .. } | ForCounted { body, .. } => {
                    facts.subtract_writes(self.f, &self.places, body);
                    self.block(body, &mut facts.clone());
                }
                WithLock {
                    init_call, body, ..
                } => {
                    if let Some(init) = init_call {
                        self.block(std::slice::from_ref(init), facts);
                    }
                    facts.write(self.f, &self.places, s);
                    self.block(body, &mut facts.clone());
                    facts.subtract_writes(self.f, &self.places, body);
                }
                Match { arms, .. } => {
                    for arm in arms {
                        self.block(&arm.body, &mut facts.clone());
                    }
                }
                SwitchInt { arms, default, .. } => {
                    for arm in arms {
                        self.block(&arm.body, &mut facts.clone());
                    }
                    self.block(default, &mut facts.clone());
                }
                Return { .. } | Fail { .. } | Break(_) | Continue(_) => live = false,
                Tailcall {
                    callee_id: None,
                    span,
                    ..
                } => {
                    self.problems
                        .push(error(*span, "unresolved tail call in validated module"));
                }
                // Keep traversal exhaustive as the IR gains new call sites.
                Let { .. }
                | Assign { .. }
                | FieldAssign { .. }
                | SliceLoad { .. }
                | SliceStore { .. }
                | SliceEqAt { .. }
                | SliceTail { .. }
                | SliceTake { .. }
                | ArenaAsSlice { .. }
                | FixedAsSlice { .. }
                | SliceReadLe { .. }
                | V128LoadU { .. }
                | V128Or { .. }
                | V128AllAscii { .. }
                | ArenaNew { .. }
                | ArenaPush { .. }
                | ArenaPop { .. }
                | ArenaClear { .. }
                | ArenaFill { .. }
                | ArenaGet { .. }
                | ArenaSet { .. }
                | PoolNew { .. }
                | PoolInsert { .. }
                | PoolGet { .. }
                | PoolUpdate { .. }
                | PoolRemove { .. }
                | PoolIsLive { .. }
                | CageLoad { .. }
                | CageStoreBarrier { .. }
                | BuiltinCall { .. }
                | Give { .. }
                | DropLocal { .. } => {}
            }
            match s {
                Match { .. } | SwitchInt { .. } => {
                    facts.subtract_writes(self.f, &self.places, std::slice::from_ref(s))
                }
                If { .. } | While { .. } | ForCounted { .. } | WithLock { .. } => {}
                _ => facts.write(self.f, &self.places, s),
            }
            prev = Some(s);
        }
        live
    }
}

// @ref LLP 0046.040.002.001#revised-boundary — the generator, not
// a command-line argument, chooses the input slots from the resolved
// relation. Check the same schema at elaboration and at the ABI boundary.
impl IrModule {
    pub fn borrowed_methods(&self) -> Result<(&IrFunction, Vec<&IrFunction>), Diagnostic> {
        let methods: Vec<_> = self.functions.iter().filter(|f| f.view_method).collect();
        let Some(first) = methods.first() else {
            return Err(error(
                Span { start: 0, end: 0 },
                "expected at least one @view_method",
            ));
        };
        let check = |f: &IrFunction| {
            let bad = || {
                error(
                    f.header_span,
                    "view entry needs a private no_gc function with no other preconditions",
                )
            };
            if f.is_pub
                || f.export_abi
                || f.operation.is_some()
                || !f.facets.no_gc
                || f.facets.may_gc
                || f.facets.raw
                || f.facets.fail_sum.is_some()
                || f.facets.must_tail
                || f.facets.preserve_none
                || !f.requires.is_empty()
            {
                return Err(bad());
            }
            Ok(())
        };
        let one = |f: &IrFunction| {
            if f.validated.len() != 1 {
                return Err(error(
                    f.header_span,
                    "@view_method requires exactly one validated clause",
                ));
            }
            Ok(f.validated[0].validator)
        };
        let validator = self.func(one(first)?);
        check(validator)?;
        if !validator.validated.is_empty()
            || validator.params.is_empty()
            || !validator.params.iter().all(|&id| input(validator, id))
            || validator.ret_ty != Ty::Scalar(ScalarTy::Bool)
            || !leaf(&validator.body)
        {
            return Err(error(
                validator.header_span,
                "expected a read-only leaf validator",
            ));
        }
        let word = |t| matches!(t, ScalarTy::U8 | ScalarTy::U32 | ScalarTy::U64);
        for &f in &methods {
            check(f)?;
            if one(f)? != validator.id {
                return Err(error(
                    f.header_span,
                    "all view methods must use the same validator",
                ));
            }
            if !matches!(f.ret_ty, Ty::Scalar(t) if word(t))
                || !f.params.iter().all(|&p| {
                    let l = &f.locals[p.0 as usize];
                    match (l.ty, l.mode) {
                        (Ty::Scalar(s), ParamMode::In) => word(s),
                        (
                            Ty::Slice {
                                writable: false,
                                elem,
                            },
                            ParamMode::In,
                        )
                        | (
                            Ty::Slice {
                                writable: true,
                                elem,
                            },
                            ParamMode::InOut,
                        ) => word(elem),
                        _ => false,
                    }
                })
            {
                return Err(error(
                    f.header_span,
                    "view methods require unsigned u8, u32 or u64 scalars and slices and a scalar result",
                ));
            }
            let bound = &f.validated[0].inputs;
            let mut seen = BTreeSet::new();
            if bound.len() != validator.params.len()
                || !bound.iter().zip(&validator.params).all(|(&slot, &p)| {
                    f.params.contains(&slot)
                        && seen.insert(slot)
                        && input(f, slot)
                        && f.locals[slot.0 as usize].ty == validator.locals[p.0 as usize].ty
                })
            {
                return Err(error(
                    f.header_span,
                    "view methods need distinct, type-matched immutable parameter slots",
                ));
            }
        }
        Ok((validator, methods))
    }
}
