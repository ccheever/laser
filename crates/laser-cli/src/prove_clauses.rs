//! Source-linked verification conditions for the executable specification slice.
//! @ref LLP 0007#specification-surface--2026-10-23 — P60 entry, preservation and active-head descent
use super::goals::{Goal, goal};
use crate::{commands::Compilation, lean_emit, query_support as q};
use laser_sema::{DefId, DefKind, Res, Ty};
use laser_syntax::ast::*;
use std::collections::BTreeMap;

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
fn loop_parts(e: &Expr) -> Option<(&LoopSpec, Option<&Expr>, &Block)> {
    match &e.kind {
        ExprKind::While {
            spec, cond, body, ..
        } => Some((spec, Some(cond), body)),
        ExprKind::For { spec, body, .. } => Some((spec, None, body)),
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
// additionally require canonical owned cells, excluding aliases and loans.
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
        " (h_owned : Shallow.owned [{}] s)",
        ids.iter()
            .map(|d| d.0.to_string())
            .collect::<Vec<_>>()
            .join(", ")
    )
}
fn hypoth(c: &Compilation, loops: &[&Expr]) -> Option<String> {
    let mut result = String::new();
    for e in loops {
        let (spec, cond, _) = loop_parts(e)?;
        if !spec.invariants.is_empty() {
            result.push_str(&format!(
                " (h_invariant_{} : Shallow.clausesHold {} s)",
                e.id.0,
                clauses(c, spec)?
            ));
        }
        if let Some(cond) = cond {
            result.push_str(&format!(
                " (h_condition_{} : Shallow.holds {} s)",
                e.id.0,
                term(c, cond)?
            ));
        }
    }
    Some(result)
}
fn dependencies(g: &mut Goal, loops: &[&Expr]) {
    g.assumptions.push("typed entry/read premises and site reachability; propagation from function entry is not proved".into());
    for e in loops {
        if let Some((spec, _, _)) = loop_parts(e) {
            for inv in &spec.invariants {
                g.assumptions.push(format!(
                    "loop-invariant({}:{}); establishment/preservation remain separate obligations",
                    inv.span.file.0, inv.span.start
                ));
            }
        }
    }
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

fn prefix(item: &Item, exprs: &[Expr], target: &Expr) -> Option<Block> {
    let mut blocks = Vec::new();
    match &item.kind {
        ItemKind::Fn(FnDecl {
            body: FnBody::Block(b),
            ..
        }) => blocks.push(b),
        ItemKind::Test(t) => blocks.push(&t.body),
        _ => (),
    }
    for e in exprs {
        match &e.kind {
            ExprKind::Block(b)
            | ExprKind::Loop { body: b, .. }
            | ExprKind::While { body: b, .. }
            | ExprKind::For { body: b, .. } => blocks.push(b),
            ExprKind::If { then, .. } => blocks.push(then),
            _ => (),
        }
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
        if let Some((entry, _)) =
            typed_entry(c, &source_exprs(site, &enclosing), &[], site.span.start)
        {
            if let (Some(term), Some(hyp)) = (term(c, site), hypoth(c, &enclosing)) {
                g.statement = Some(format!("{entry}{hyp}, Shallow.safe (({term}).run.run s).1"));
                g.bounds_check = None;
                g.reason = "Actual source expression under named typed reads, loop invariants and active conditions; reachability/propagation are open assumptions.".into();
                dependencies(g, &enclosing);
            }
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
        let mut active = enclosing.clone();
        active.push(e);
        let mut es = source_exprs(e, &active);
        es.extend(spec.decreases.as_deref());
        let typed = typed_entry(c, &es, &[b], b.span.start);
        let inv = clauses(c, spec);
        let hyp = hypoth(c, &active);
        // Establishment needs a real source prefix. A missing typed prefix is a
        // template, never an implication assuming the invariant being proved.
        for g in goals
            .iter_mut()
            .filter(|g| g.item == name && g.span == e.span)
        {
            if g.kind == "invariant-establishment" {
                g.reason = "Template: source invariant present; supply the typed reachable entry/prefix relation for this loop, then establish each clause before the first condition (for: after binding).".into();
                if cond.is_some() && !spec.invariants.is_empty() {
                    if let Some(prefix) = prefix(item, exprs, e) {
                        let refs =
                            spec.invariants
                                .iter()
                                .chain(enclosing.iter().flat_map(|outer| {
                                    loop_parts(outer).unwrap().0.invariants.iter()
                                }))
                                .collect::<Vec<_>>();
                        if let (Some((entry, ids)), Some(inv), Ok(prefix_term)) = (
                            typed_entry(c, &refs, &[&prefix], prefix.span.start),
                            &inv,
                            lean_emit::proof_open_block(
                                &c.files,
                                c.tables.as_ref().unwrap(),
                                &prefix,
                            ),
                        ) {
                            g.statement = Some(format!(
                                "{entry}{} (after : Store) (value : Value) (h_prefix : ({prefix_term}).run.run s = (.ok value, after)), Shallow.clausesHold {inv} after",
                                ownership(&ids)
                            ));
                            g.reason = "Actual source block prefix establishes the loop clauses on completed entry, before evaluating the first while condition.".into();
                            dependencies(g, &enclosing);
                        }
                    }
                }
            }
            if g.kind == "invariant-preservation" && !spec.invariants.is_empty() {
                if let (Some((entry, ids)), Some(inv), Some(hyp), Some(body)) =
                    (&typed, &inv, &hyp, body(c, b))
                {
                    g.statement = Some(format!(
                        "{entry}{}{hyp} (after : Store) (result : Except Outcome Value) (h_iteration : ({body}).run.run s = (result, after)) (h_exit : iterationExit result = true), Shallow.clausesHold {inv} after",
                        ownership(ids)
                    ));
                    g.reason = "Source body preserves its clauses on normal and jump exits, including labeled exits; return/traps are excluded exactly as P60.".into();
                    dependencies(g, &active);
                }
            }
        }
        if let Some(measure) = &spec.decreases {
            let mut nonneg = goal(
                name,
                "decreases-nonnegative",
                measure.span,
                None,
                "Template: decreases expression needs a typed loop binding/entry condition.",
            );
            let head = typed_entry(c, &source_exprs(measure, &active), &[], b.span.start);
            if let (Some((entry, _)), Some(hyp), Some(measure)) = (&head, &hyp, term(c, measure)) {
                nonneg.statement = Some(format!("{entry}{hyp}, Shallow.nonnegative {measure} s"));
                nonneg.reason = "Nonnegative measure at the actual active loop head under named typed entry and invariant/condition premises.".into();
                dependencies(&mut nonneg, &active);
            }
            goals.push(nonneg);
            let mut decrease = goal(
                name,
                "decreases-strict",
                measure.span,
                None,
                "Template: connect consecutive active heads, including the next for binding, and prove strict decrease.",
            );
            if let (Some((entry, ids)), Some(hyp), Some(measure), Some(cond), Some(body)) = (
                &typed,
                &hyp,
                term(c, measure),
                cond.and_then(|e| term(c, e)),
                body(c, b),
            ) {
                // Only normal/matching-continue backedges reach another head.
                let label = match &e.kind {
                    ExprKind::While { label, .. } => {
                        label.as_ref().map(|l| lean_emit::string(&l.name))
                    }
                    _ => None,
                };
                let backedge = label.map(|l| format!("(∃ value, result = .ok value) ∨ result = .error .continueE ∨ result = .error (.continueTo {l})")).unwrap_or_else(|| "(∃ value, result = .ok value) ∨ result = .error .continueE".into());
                decrease.statement = Some(format!(
                    "{entry}{}{hyp} (after next : Store) (result : Except Outcome Value) (h_iteration : ({body}).run.run s = (result, after)) (h_backedge : {backedge}) (h_next_condition : ({cond}).run.run after = (.ok (.bool true), next)), Shallow.descending {measure} s next",
                    ownership(ids)
                ));
                decrease.reason = "Strict descent compares consecutive active heads; break/return/trap/final-false exits do not evaluate another measure.".into();
                dependencies(&mut decrease, &active);
            }
            goals.push(decrease);
        }
        let mut safe = goal(
            name,
            "no_trap_from",
            b.span,
            None,
            "Template: loop-body safety needs typed reachable storage and entry assumptions.",
        );
        if let (Some((entry, ids)), Some(hyp), Some(body)) = (&typed, &hyp, body(c, b)) {
            safe.statement = Some(format!(
                "{entry}{}{hyp}, Shallow.controlSafe (({body}).run.run s).1",
                ownership(ids)
            ));
            safe.reason = "Source loop body under its invariant and active condition; returns/jumps are control flow and unknown fuel is partial correctness.".into();
            dependencies(&mut safe, &active);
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
                    term(c, measure),
                ) {
                    g.statement = Some(format!("{entry}, Shallow.nonnegative {term} s"));
                    dependencies(&mut g, &[]);
                }
            }
            goals.push(g);
            goals.push(goal(name, "decreases-strict", measure.span, None, "Template: typed argument/call relation to the nearest active same-function frame, including indirect recursion; independent executions reset the measure stack."));
        }
    }
}
