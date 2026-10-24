//! Source-linked verification conditions for the executable specification slice.
//! @ref LLP 0007#specification-surface--2026-10-23 — P60 entry, preservation and active-head descent
use super::goals::{Goal, goal};
use crate::{commands::Compilation, lean_emit, query_support as q};
use laser_sema::{DefId, DefKind, Res, Ty};
use laser_syntax::ast::*;
use std::collections::{BTreeMap, BTreeSet};

fn term(c: &Compilation, e: &Expr) -> Option<String> {
    lean_emit::proof_expr(&c.files, c.tables.as_ref()?, e).ok()
}
fn body(c: &Compilation, b: &Block) -> Option<String> {
    lean_emit::proof_block(&c.files, c.tables.as_ref()?, b).ok()
}
fn clauses(c: &Compilation, spec: &LoopSpec) -> Option<String> {
    Some(format!(
        "[{}]",
        spec.invariants
            .iter()
            .map(|e| term(c, e))
            .collect::<Option<Vec<_>>>()?
            .join(", ")
    ))
}
fn observation_list(c: &Compilation, spec: &LoopSpec) -> Option<String> {
    Some(format!(
        "[{}]",
        spec.invariants
            .iter()
            .map(|e| observation(c, e))
            .collect::<Option<Vec<_>>>()?
            .join(", ")
    ))
}
fn loop_parts(e: &Expr) -> Option<(&LoopSpec, Option<&Expr>, &Block)> {
    static EMPTY: LoopSpec = LoopSpec {
        invariants: Vec::new(),
        decreases: None,
    };
    match &e.kind {
        ExprKind::While {
            spec, cond, body, ..
        } => Some((spec, Some(cond), body)),
        ExprKind::For { spec, body, .. } => Some((spec, None, body)),
        ExprKind::Loop { body, .. } => Some((&EMPTY, None, body)),
        _ => None,
    }
}
fn variables(c: &Compilation, exprs: &[&Expr], blocks: &[&Block], cutoff: u32) -> Vec<(DefId, Ty)> {
    let t = c.tables.as_ref().unwrap();
    let mut vars = BTreeMap::new();
    let mut visit = |e: &Expr| {
        if let ExprKind::Path(p) = &e.kind {
            if let Some(Res::Def(d)) = t.res(e.id).or_else(|| t.res(p.id)) {
                let info = t.def(d);
                if matches!(info.kind, DefKind::Local | DefKind::Param)
                    && info.span.is_some_and(|s| s.start < cutoff)
                {
                    if let Some(ty) = t.def_types.get(&d) {
                        vars.insert(d, ty.clone());
                    }
                }
            }
        }
    };
    for e in exprs {
        q::walk_expr(e, &mut visit, &mut |_| {});
    }
    for b in blocks {
        q::block(b, &mut visit, &mut |_| {});
    }
    vars.into_iter().collect()
}

// Pure fragments need only successful, non-mutating typed reads. Body proofs
// additionally require a frame for the referenced cells, allowing ambient storage.
fn entry(vars: &[(DefId, Ty)]) -> Option<String> {
    let mut binders = String::from("∀ (fuel : Nat) (s : Store)");
    let mut hypotheses = String::new();
    for (d, ty) in vars {
        let id = d.0;
        let (binder, value, bound) = match ty {
            Ty::Int(k) => {
                let k = match k {
                    laser_sema::types::IntKind::I53 => "i53",
                    laser_sema::types::IntKind::I64 => "i64",
                    laser_sema::types::IntKind::U8 => "u8",
                    laser_sema::types::IntKind::Size => "size",
                    _ => return None,
                };
                (
                    format!(" (v{id} : Int)"),
                    format!("(.int .{k} v{id})"),
                    format!("Shallow.inBounds .{k} v{id}"),
                )
            }
            Ty::Bool => (
                format!(" (v{id} : Bool)"),
                format!("(.bool v{id})"),
                "True".into(),
            ),
            Ty::Adt { args, .. } if c_list_byte(args) => (
                format!(" (v{id} : List Value)"),
                format!("(.list v{id})"),
                format!("Shallow.bytesTyped v{id} ∧ (v{id}.length : Int) ≤ 9007199254740991"),
            ),
            Ty::View {
                mutable: false,
                elem,
            } if matches!(elem.as_ref(), Ty::Int(laser_sema::types::IntKind::U8)) => (
                format!(" (v{id} : List Value)"),
                format!("(.list v{id})"),
                format!("Shallow.bytesTyped v{id} ∧ (v{id}.length : Int) ≤ 9007199254740991"),
            ),
            _ => return None,
        };
        binders.push_str(&binder);
        hypotheses.push_str(&format!(" (h_type_{id} : {bound}) (h_entry_{id} : Shallow.returns (Shallow.read {id}) s {value})"));
    }
    Some(format!("{binders}{hypotheses}"))
}
fn c_list_byte(args: &[Ty]) -> bool {
    matches!(args, [Ty::Int(laser_sema::types::IntKind::U8)])
}
fn typed_entry(
    c: &Compilation,
    exprs: &[&Expr],
    blocks: &[&Block],
    cutoff: u32,
) -> Option<(String, Vec<DefId>)> {
    let vars = variables(c, exprs, blocks, cutoff);
    let t = c.tables.as_ref()?;
    if vars.iter().any(|(_, ty)| matches!(ty, Ty::Adt { def, .. } if t.def(*def).name != "List" || t.def(*def).span.is_some())) { return None; }
    Some((entry(&vars)?, vars.iter().map(|v| v.0).collect()))
}
fn ownership(ids: &[DefId]) -> String {
    format!(
        " (h_frame : Shallow.frame [{}] s)",
        ids.iter()
            .map(|d| d.0.to_string())
            .collect::<Vec<_>>()
            .join(", ")
    )
}
fn frame_allowed(c: &Compilation, exprs: &[Expr], at: laser_core::Span, ids: &[DefId]) -> bool {
    let overlaps = |e: &Expr| {
        variables(c, &[e], &[], u32::MAX)
            .iter()
            .any(|(d, _)| ids.contains(d))
    };
    for e in exprs {
        if let ExprKind::For { iter, body, .. } = &e.kind {
            if q::contains(body.span, at) && overlaps(iter) {
                return false;
            }
        }
        // An enclosing call can already hold reservations for earlier
        // arguments. Without a loan trace, even possibly borrowed cells stay open.
        if q::contains(e.span, at)
            && matches!(e.kind, ExprKind::Call { .. } | ExprKind::MethodCall { .. })
            && overlaps(e)
        {
            return false;
        }
    }
    let t = c.tables.as_ref().unwrap();
    // Stored/temporary view lifetimes are not reconstructed here. A loan
    // acquired earlier is conservatively considered live through this point.
    if exprs.iter().any(|e| {
        e.span.start < at.start && matches!(t.ty(e.id), Some(Ty::View { .. })) && overlaps(e)
    }) {
        return false;
    }
    if t.view_loans.values().any(|loan| {
        exprs
            .iter()
            .any(|e| e.id == loan.backing && e.span.start < at.start && overlaps(e))
    }) {
        return false;
    }
    // View inputs may be backed by another referenced parameter. The frame
    // relation for that aliasing is open, rather than a claim about reachability.
    !ids.iter()
        .any(|d| matches!(t.def_types.get(d), Some(Ty::View { .. })))
}
// A head fact may be reused only for expressions with no store effects.
fn pure(c: &Compilation, e: &Expr) -> bool {
    let t = c.tables.as_ref().unwrap();
    let mut result = true;
    q::walk_expr(
        e,
        &mut |x| {
            result &= match &x.kind {
                ExprKind::Lit(_)
                | ExprKind::Path(_)
                | ExprKind::Binary { .. }
                | ExprKind::Unary { .. }
                | ExprKind::Cast { .. } => true,
                ExprKind::MethodCall { .. } => t.methods.get(&x.id).is_some_and(|m| {
                    matches!(
                        t.def(m.fn_def).builtin.as_deref(),
                        Some("list.len" | "view.len" | "bytes.len")
                    )
                }),
                _ => false,
            };
        },
        &mut |_| {},
    );
    result
}
fn stable(c: &Compilation, head: &Expr, site: &Expr) -> bool {
    let (spec, cond, b) = loop_parts(head).unwrap();
    if spec.invariants.is_empty() && cond.is_none() {
        return true; // This head contributes no facts.
    }
    let refs = source_exprs(site, &[head]);
    let ids = variables(c, &refs[1..], &[], u32::MAX)
        .into_iter()
        .map(|v| v.0)
        .collect::<BTreeSet<_>>();
    if !spec.invariants.iter().all(|e| pure(c, e)) || cond.is_some_and(|e| !pure(c, e)) {
        return false;
    }
    let changed = std::cell::Cell::new(false);
    q::block(
        b,
        &mut |e| {
            // A nested back edge can execute its suffix before this site on
            // later iterations, without rechecking the enclosing head.
            if loop_parts(e).is_some() && q::contains(e.span, site.span) {
                changed.set(true);
            }
            if e.span.start < site.span.start
                && matches!(e.kind, ExprKind::Call { .. } | ExprKind::MethodCall { .. })
            {
                changed.set(true); // No callee-effect or alias proof is available.
            }
        },
        &mut |s| {
            if s.span.start < site.span.start {
                if let StmtKind::Assign { target, .. } = &s.kind {
                    changed.set(
                        changed.get()
                            || variables(c, &[target], &[], u32::MAX)
                                .iter()
                                .any(|v| ids.contains(&v.0)),
                    );
                }
            }
        },
    );
    !changed.get()
}
// Return the emitted premises and their names together, so evidence cannot
// accidentally claim a dependency missing from the theorem. Each source is named,
// including distinct conditions/invariants with equal terms.
fn hypoth(
    c: &Compilation,
    loops: &[&Expr],
    conditions: bool,
    justification: &str,
) -> Option<(String, Vec<String>)> {
    let mut result = String::new();
    let mut assumptions = Vec::new();
    for e in loops {
        let (spec, cond, _) = loop_parts(e)?;
        for inv in &spec.invariants {
            let p = format!("Shallow.holds {} s", term(c, inv)?);
            result.push_str(&format!(" (h_invariant_{} : {p})", inv.id.0));
            assumptions.push(format!("loop-invariant({}:{}); justified-by: {justification}; establishment/preservation remain separate obligations", inv.span.file.0, inv.span.start));
        }
        if conditions {
            if let Some(cond) = cond {
                let p = format!("Shallow.holds {} s", term(c, cond)?);
                result.push_str(&format!(" (h_condition_{} : {p})", e.id.0));
                assumptions.push(format!(
                    "loop-condition({}:{}; justified-by: {justification})",
                    cond.span.file.0, cond.span.start
                ));
            }
        }
    }
    Some((result, assumptions))
}
fn dependencies(g: &mut Goal, assumptions: &[String]) {
    g.assumptions
        .retain(|a| !a.starts_with("source-loop-ranges("));
    if g.statement.as_ref().is_some_and(|s| s.contains("h_frame")) {
        g.assumptions.push("open storage-frame premise (h_frame): distinct referenced cells and no overlapping iteration/foreign exclusive loans; not established at the program point".into());
    }
    g.assumptions.push("typed entry/read premises and site reachability; propagation from function entry is not proved".into());
    g.assumptions.extend_from_slice(assumptions);
}
fn condition_dependency(g: &mut Goal, cond: &Expr, reason: &str) {
    g.assumptions.push(format!(
        "loop-condition({}:{}; justified-by: {reason})",
        cond.span.file.0, cond.span.start
    ));
}
fn observation(c: &Compilation, e: &Expr) -> Option<String> {
    lean_emit::proof_observation(&c.files, c.tables.as_ref()?, e).ok()
}
fn source_exprs<'a>(target: &'a Expr, loops: &[&'a Expr]) -> Vec<&'a Expr> {
    let mut es = vec![target];
    for e in loops {
        if let Some((spec, cond, _)) = loop_parts(e) {
            es.extend(&spec.invariants);
            es.extend(cond);
        }
    }
    es
}

fn prefix(item: &Item, _exprs: &[Expr], target: &Expr) -> Option<Block> {
    let mut blocks = Vec::new();
    match &item.kind {
        ItemKind::Fn(FnDecl {
            body: FnBody::Block(b),
            ..
        }) => blocks.push(b),
        ItemKind::Test(t) => blocks.push(&t.body),
        _ => (),
    }
    for b in blocks {
        if let Some(i) = b
            .stmts
            .iter()
            .position(|s| matches!(&s.kind, StmtKind::Expr(e) if e.id == target.id))
        {
            let mut b = b.clone();
            b.stmts.truncate(i);
            return Some(b);
        }
    }
    None
}

pub(super) fn enrich(
    c: &Compilation,
    item: &Item,
    name: &str,
    exprs: &[Expr],
    goals: &mut Vec<Goal>,
) {
    let loops = exprs
        .iter()
        .filter(|e| loop_parts(e).is_some())
        .collect::<Vec<_>>();
    for g in goals
        .iter_mut()
        .filter(|g| g.item == name && g.kind == "trap-site")
    {
        let Some(site) = exprs.iter().find(|e| {
            e.span == g.span
                && matches!(
                    e.kind,
                    ExprKind::Binary { .. }
                        | ExprKind::Cast { .. }
                        | ExprKind::Unary { .. }
                        | ExprKind::Index { .. }
                )
        }) else {
            continue;
        };
        let effectful = std::cell::Cell::new(false);
        q::walk_expr(
            site,
            &mut |e| {
                if matches!(e.kind, ExprKind::Call { .. } | ExprKind::MethodCall { .. }) {
                    effectful.set(true);
                }
            },
            &mut |s| {
                if matches!(s.kind, StmtKind::Assign { .. }) {
                    effectful.set(true);
                }
            },
        );
        if effectful.get() {
            g.statement = None;
            g.bounds_check = None;
            g.reason = "Template: trap-site subexpressions contain a write or call; supply their complete evaluation and store relation.".into();
            continue;
        }
        // Clause/condition sites must never inherit an enclosing body's facts.
        if loops.iter().any(|e| {
            let (spec, cond, _) = loop_parts(e).unwrap();
            spec.invariants
                .iter()
                .chain(spec.decreases.as_deref())
                .chain(cond)
                .any(|clause| q::contains(clause.span, site.span))
        }) {
            g.statement = None;
            g.reason = "Template: clause/condition expression uses its owning loop's evaluation phase; measure safety is included in decreases-nonnegative.".into();
            continue;
        }
        let enclosing = loops
            .iter()
            .copied()
            .filter(|e| loop_parts(e).is_some_and(|(_, _, b)| q::contains(b.span, site.span)))
            .collect::<Vec<_>>();
        if !enclosing.iter().any(|e| {
            loop_parts(e)
                .is_some_and(|(spec, _, _)| !spec.invariants.is_empty() || spec.decreases.is_some())
        }) {
            continue;
        }
        if !enclosing.iter().all(|e| stable(c, e, site)) {
            g.statement = None;
            g.reason = "Template: loop head facts may have changed before this site (nested loop/back edge, assignment, call, or effectful condition); supply the complete head-to-site prefix relation.".into();
            continue;
        }
        if let (Some((entry, _)), Some(term), Some((hyp, assumptions))) = (
            typed_entry(c, &source_exprs(site, &enclosing), &[], site.span.start),
            term(c, site),
            hypoth(c, &enclosing, true, "unmodified-since-head"),
        ) {
            g.statement = Some(format!("{entry}{hyp}, Shallow.safe (({term}).run.run s).1"));
            g.bounds_check = None;
            g.reason = "Actual source expression; syntactic write/effect check preserves each named head fact through the body prefix.".into();
            dependencies(g, &assumptions);
        }
    }
    for e in &loops {
        let (spec, cond, b) = loop_parts(e).unwrap();
        if spec.invariants.is_empty() && spec.decreases.is_none() {
            continue;
        }
        let enclosing = loops
            .iter()
            .copied()
            .filter(|outer| {
                outer.id != e.id
                    && loop_parts(outer).is_some_and(|(_, _, b)| q::contains(b.span, e.span))
            })
            .collect::<Vec<_>>();
        // Only this loop's invariants hold at its head. Enclosing conditions can
        // already be stale, even before the first statement of this body.
        let active = [*e];
        let es = source_exprs(e, &active);
        let typed = typed_entry(c, &es, &[b], b.span.start);
        let framed = typed
            .as_ref()
            .filter(|(_, ids)| frame_allowed(c, exprs, e.span, ids));
        let inv = clauses(c, spec);
        let hyp = hypoth(c, &active, false, "head");
        let pure_inv = spec.invariants.iter().all(|e| pure(c, e));
        let cond_term = cond.and_then(|e| term(c, e));
        let body_term = body(c, b);
        let observation = spec.decreases.as_deref().and_then(|e| observation(c, e));
        let measure_premise = observation.as_ref().map(|o| format!(
            " (start : Store) (n : Int) (h_measure : (Shallow.measureValue {o} none).run.run mid = (.ok n, start))"
        )).unwrap_or_default();
        let start = if observation.is_some() {
            "start"
        } else {
            "mid"
        };
        for g in goals
            .iter_mut()
            .filter(|g| g.item == name && g.span == e.span)
        {
            if g.kind == "invariant-establishment" {
                g.reason = "Template: source invariant present; nested entry needs the enclosing head and complete body prefix (including branches/bindings), or a for-binding relation.".into();
                // A local block prefix alone is insufficient for nested loops.
                if enclosing.is_empty() && cond.is_some() && !spec.invariants.is_empty() {
                    if let Some(prefix) = prefix(item, exprs, e) {
                        let refs = spec.invariants.iter().collect::<Vec<_>>();
                        if let (Some((entry, ids)), Some(inv), Ok(prefix_term)) = (
                            typed_entry(c, &refs, &[&prefix], prefix.span.start),
                            &inv,
                            lean_emit::proof_open_block(
                                &c.files,
                                c.tables.as_ref().unwrap(),
                                &prefix,
                            ),
                        ) {
                            if !frame_allowed(c, exprs, prefix.span, &ids) {
                                continue;
                            }
                            g.statement = Some(format!(
                                "{entry}{} (after : Store) (value : Value) (h_prefix : ({prefix_term}).run.run s = (.ok value, after)), Shallow.clausesHold {inv} after",
                                ownership(&ids)
                            ));
                            g.reason = "Actual function entry prefix establishes clauses before the first condition.".into();
                            dependencies(g, &[]);
                        }
                    }
                }
            }
            if g.kind == "invariant-preservation" {
                g.reason = "Template: source invariant present; unsupported typed entry, unavailable storage frame (possible live loan), clause effects, or missing while-condition/binding transition.".into();
                if pure_inv && !spec.invariants.is_empty() {
                    if let (
                        Some((entry, ids)),
                        Some(inv),
                        Some((hyp, assumptions)),
                        Some(cond_term),
                        Some(body),
                    ) = (framed, &inv, &hyp, &cond_term, &body_term)
                    {
                        g.statement = Some(format!(
                            "{entry}{}{hyp} (mid : Store) (h_condition : ({cond_term}).run.run s = (.ok (.bool true), mid)){measure_premise} (after : Store) (result : Except Outcome Value) (h_iteration : ({body}).run.run {start} = (result, after)) (h_exit : iterationExit result = true), Shallow.clausesHold {inv} after",
                            ownership(ids)
                        ));
                        g.reason = "Invariant at the head, then condition, measure, body, and preservation at the resulting store on normal/jump exits.".into();
                        dependencies(g, assumptions);
                        condition_dependency(
                            g,
                            cond.unwrap(),
                            "head transition yields true at mid",
                        );
                    }
                }
            }
        }
        if let Some(measure) = &spec.decreases {
            let mut nonneg = goal(
                name,
                "decreases-nonnegative",
                measure.span,
                None,
                "Template: unsupported typed loop entry, clause effects, or for-binding transition.",
            );
            let head = typed_entry(c, &source_exprs(measure, &active), &[], b.span.start);
            if pure_inv {
                if let (Some((entry, _)), Some((hyp, assumptions)), Some(obs), Some(cond_term)) =
                    (&head, &hyp, &observation, &cond_term)
                {
                    nonneg.statement = Some(format!(
                        "{entry}{hyp} (mid : Store) (h_condition : ({cond_term}).run.run s = (.ok (.bool true), mid)), Shallow.observedNonnegative {obs} mid"
                    ));
                    nonneg.reason = "Actual measure observation after the condition returns true, including its resulting store.".into();
                    dependencies(&mut nonneg, assumptions);
                    condition_dependency(
                        &mut nonneg,
                        cond.unwrap(),
                        "head transition yields true at mid",
                    );
                }
            }
            goals.push(nonneg);
            let mut decrease = goal(
                name,
                "decreases-strict",
                measure.span,
                None,
                "Template: connect consecutive active heads, including next binding, with a typed transition.",
            );
            if pure_inv {
                if let (
                    Some((entry, ids)),
                    Some((hyp, assumptions)),
                    Some(obs),
                    Some(cond_term),
                    Some(body),
                ) = (framed, &hyp, &observation, &cond_term, &body_term)
                {
                    let label = match &e.kind {
                        ExprKind::While { label, .. } => {
                            label.as_ref().map(|l| lean_emit::string(&l.name))
                        }
                        _ => None,
                    };
                    let backedge = label.map(|l| format!("(∃ value, result = .ok value) ∨ result = .error .continueE ∨ result = .error (.continueTo {l})")).unwrap_or_else(|| "(∃ value, result = .ok value) ∨ result = .error .continueE".into());
                    decrease.statement = Some(format!(
                        "{entry}{}{hyp} (mid : Store) (h_condition : ({cond_term}).run.run s = (.ok (.bool true), mid)){measure_premise} (after checked next : Store) (result : Except Outcome Value) (h_iteration : ({body}).run.run {start} = (result, after)) (h_backedge : {backedge}) (h_invariant_check : (Shallow.invariants {}).run.run after = (.ok (), checked)) (h_next_condition : ({cond_term}).run.run checked = (.ok (.bool true), next)), Shallow.observedBelow {obs} n next",
                        ownership(ids),
                        observation_list(c, spec).unwrap_or_else(|| "[]".into())
                    ));
                    decrease.reason = "Condition, measure, body, preservation checks, next condition, then next measure; compares consecutive active heads.".into();
                    dependencies(&mut decrease, assumptions);
                    condition_dependency(
                        &mut decrease,
                        cond.unwrap(),
                        "head and next-head transitions yield true",
                    );
                }
            }
            goals.push(decrease);
        }
        let mut safe = goal(
            name,
            "no_trap_from",
            b.span,
            None,
            "Template: unsupported typed entry, unavailable storage frame (possible live loan), clause effects, or missing while-condition/for-binding transition.",
        );
        if pure_inv {
            if let (Some((entry, ids)), Some((hyp, assumptions)), Some(cond_term), Some(body)) =
                (framed, &hyp, &cond_term, &body_term)
            {
                safe.statement = Some(format!(
                    "{entry}{}{hyp} (mid : Store) (h_condition : ({cond_term}).run.run s = (.ok (.bool true), mid)){measure_premise}, Shallow.controlSafe (({body}).run.run {start}).1",
                    ownership(ids)
                ));
                safe.reason = "Body safety from the store left by the successful condition and measure; control exits and fuel exhaustion are partial correctness.".into();
                dependencies(&mut safe, assumptions);
                condition_dependency(
                    &mut safe,
                    cond.unwrap(),
                    "head transition yields true at mid",
                );
            }
        }
        goals.push(safe);
    }
    if let ItemKind::Fn(f) = &item.kind {
        if let Some(measure) = &f.decreases {
            let mut g = goal(
                name,
                "decreases-nonnegative",
                measure.span,
                None,
                "Template: supply a typed function entry satisfying its requires clauses.",
            );
            if f.requires.is_empty() {
                if let (Some((entry, _)), Some(term)) = (
                    typed_entry(c, &[measure], &[], measure.span.start),
                    observation(c, measure),
                ) {
                    g.statement = Some(format!("{entry}, Shallow.observedNonnegative {term} s"));
                    g.reason = "Function measure nonnegativity from the typed entry; requires clauses are empty.".into();
                    dependencies(&mut g, &[]);
                }
            }
            goals.push(g);
            goals.push(goal(name, "decreases-strict", measure.span, None, "Template: typed argument/call relation to the nearest active same-function frame, including indirect recursion; independent executions reset the measure stack."));
        }
    }
}
