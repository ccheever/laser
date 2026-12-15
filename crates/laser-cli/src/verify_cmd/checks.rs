//! @ref LLP 0034.007#source-level-checks — answer about the original K
//! statement without treating a Tier-1 result as a Lean verdict.
use super::{LeanVerdict, load_graph};
use crate::{effects, jstr};
use laser_ir::{IrFunction, IrModule, IrStmt, LocalId, PureExpr, ScalarTy, Ty};
use laser_syntax::ParamMode;
use laser_verify::{LeanRejectReason, ResidualObligation, verify_module};
use std::path::Path;

fn input(f: &IrFunction, id: LocalId) -> Option<&str> {
    let local = f.locals.get(id.0 as usize)?;
    (local.is_param && !local.is_mut && !local.is_project && local.mode == ParamMode::In)
        .then_some(&local.name)
}

fn end_name(m: &IrModule, f: &IrFunction, end: &PureExpr) -> Option<String> {
    // @ref LLP 0034.007#paired-field-guards — follow only the compiler's
    // immutable projection, then apply the original input checks to its root.
    // Do not infer a source expression from a temporary's display name.
    let end = match end {
        PureExpr::Local(id, _, _) if f.locals.get(id.0 as usize)?.field_snapshot => {
            f.body.iter().find_map(|stmt| match stmt {
                IrStmt::Let {
                    dst,
                    value: field @ PureExpr::FieldGet { .. },
                    ..
                } if dst == id => Some(field),
                _ => None,
            })?
        }
        _ => end,
    };
    match end {
        PureExpr::Local(id, Ty::Scalar(ScalarTy::U32), _) => Some(input(f, *id)?.to_owned()),
        PureExpr::FieldGet {
            base,
            record,
            field_idx,
            ty: Ty::Scalar(ScalarTy::U32),
            ..
        } => {
            let PureExpr::Local(id, _, _) = **base else {
                return None;
            };
            let field = m
                .records
                .get(record.0 as usize)?
                .fields
                .get(*field_idx as usize)?;
            Some(format!("{}.{}", input(f, id)?, field.name))
        }
        _ => None,
    }
}

// A sufficient condition for a direct read may be stronger than necessary
// on empty ranges or early returns. Never infer a new caller precondition.
pub(super) fn range_hints(
    m: &IrModule,
    repairs: &mut [ResidualObligation],
    mut lean: Option<&mut LeanVerdict>,
) {
    for r in repairs.iter_mut().filter(|r| r.kind == "bounds_check") {
        let Some(f) = m.functions.iter().find(|f| f.name == r.fn_name) else {
            continue;
        };
        for stmt in &f.body {
            let IrStmt::ForCounted { iv, end, body, .. } = stmt else {
                continue;
            };
            let Some((data, site)) = body.iter().find_map(|stmt| {
                let IrStmt::SliceLoad {
                    slice,
                    index: PureExpr::Local(i, Ty::Scalar(ScalarTy::U32), _),
                    span,
                    site_id,
                    ..
                } = stmt
                else {
                    return None;
                };
                if i != iv
                    || *span != r.span
                    || !matches!(
                        f.locals[slice.0 as usize].ty,
                        Ty::Slice {
                            writable: false,
                            ..
                        }
                    )
                {
                    return None;
                }
                Some((input(f, *slice)?, *site_id))
            }) else {
                continue;
            };
            let Some(limit) = end_name(m, f, end) else {
                continue;
            };
            let index = &f.locals[iv.0 as usize].name;
            let bound = format!("{limit} <= {data}.len");
            r.hint = format!(
                "{data}[{index}] needs {index} < {data}.len. If the full range must fit, check {bound} before the loop."
            );
            if let Some(verdict) = lean.as_mut() {
                for d in &mut verdict.residuals {
                    if d.fn_id == f.id.0
                        && d.site_id == Some(site)
                        && d.span == r.span
                        && d.site_kind == "bounds_check"
                        && matches!(
                            d.reason,
                            LeanRejectReason::NonlinearOrWrap
                                | LeanRejectReason::CertMissing
                                | LeanRejectReason::UntrackedField
                        )
                    {
                        d.hint.clone_from(&r.hint);
                    }
                }
            }
            break;
        }
    }
}

// @ref LLP 0034.007#arena-loop-bounds — suggest a spelling only. The
// verdict covers the whole function and cannot identify a guilty loop.
fn edit_call(body: &[IrStmt], id: LocalId) -> Option<laser_ir::FnId> {
    body.iter().find_map(|stmt| match stmt {
        IrStmt::Call { callee, args, .. }
            if args.iter().any(|(mode, arg)| {
                *mode == ParamMode::InOut && matches!(arg, PureExpr::Local(x, ..) if *x == id)
            }) =>
        {
            Some(*callee)
        }
        IrStmt::If {
            then_body,
            else_body,
            ..
        } => edit_call(then_body, id).or_else(|| edit_call(else_body, id)),
        _ => None,
    })
}

// @ref LLP 0038.009#diagnostic-trial — a cutpoint failure is per
// function. Name one candidate for the author to try, never a cause.
fn bound_candidate(
    m: &IrModule,
    f: &IrFunction,
    map: &laser_syntax::compact::SourceMap,
    stmt: &IrStmt,
) -> Option<String> {
    let IrStmt::ForCounted {
        start, end, span, ..
    } = stmt
    else {
        return None;
    };
    let PureExpr::FieldGet {
        base,
        record,
        field_idx,
        ty: Ty::Scalar(ScalarTy::U32),
        ..
    } = end
    else {
        return None;
    };
    let PureExpr::Local(root, _, _) = **base else {
        return None;
    };
    let local = f.locals.get(root.0 as usize)?;
    let def = m.records.get(record.0 as usize)?;
    if local.is_param
        || local.is_mut
        || local.is_project
        || local.mode != ParamMode::In
        || def.ownership != laser_ir::OwnershipKind::Copy
        || !matches!(start, PureExpr::Int(..) | PureExpr::Local(..))
    {
        return None;
    }
    let field = &def.fields.get(*field_idx as usize)?.name;
    let expr = format!("{}.{field}", local.name);
    let origin = map.origin(*span)?;
    let line = map
        .source
        .get(origin.span.start as usize..origin.span.end as usize)?;
    let header = line
        .split("//")
        .next()?
        .split_whitespace()
        .collect::<String>();
    if !header.ends_with(&format!("..<{expr}:")) {
        return None;
    }
    Some(format!(
        " At line {} try binding {expr} to a fresh local immediately before the loop and using that local as its upper bound. Recheck the loop and its accesses.",
        origin.line
    ))
}

fn field_loop_hint(
    m: &IrModule,
    f: &IrFunction,
    map: &laser_syntax::compact::SourceMap,
    body: &[IrStmt],
    target: Option<laser_syntax::Span>,
) -> Option<String> {
    let nested = |stmts: &[IrStmt]| field_loop_hint(m, f, map, stmts, target);
    body.iter().find_map(|stmt| match stmt {
        IrStmt::ForCounted { body, span, .. } => {
            if target.is_some_and(|wanted| wanted != *span) {
                nested(body)
            } else {
                bound_candidate(m, f, map, stmt).or_else(|| nested(body))
            }
        }
        IrStmt::If {
            then_body,
            else_body,
            ..
        } => nested(then_body).or_else(|| nested(else_body)),
        IrStmt::While { body, .. } | IrStmt::WithLock { body, .. } => nested(body),
        IrStmt::Match { arms, .. } => arms.iter().find_map(|arm| nested(&arm.body)),
        IrStmt::SwitchInt { arms, default, .. } => arms
            .iter()
            .find_map(|arm| nested(&arm.body))
            .or_else(|| nested(default)),
        _ => None,
    })
}

pub(super) fn loop_hints(
    m: &IrModule,
    map: &laser_syntax::compact::SourceMap,
    verdict: &mut LeanVerdict,
) {
    for d in &mut verdict.residuals {
        if !matches!(d.site_kind, "fn_cutpoint" | "loop_cutpoint") || d.reason != LeanRejectReason::CutpointFail {
            continue;
        }
        let Some(f) = m.functions.iter().find(|f| f.id.0 == d.fn_id) else {
            continue;
        };
        let target = (d.site_kind == "loop_cutpoint").then_some(d.span);
        if !f.facets.raw {
            if let Some(hint) = field_loop_hint(m, f, map, &f.body, target) {
                d.hint.push_str(&hint);
            }
        }
        let Some(name) = ["count", "extent"]
            .into_iter()
            .find(|n| f.locals.iter().all(|l| l.name != *n))
        else {
            continue;
        };
        for (i, stmt) in f.body.iter().enumerate() {
            let IrStmt::ForCounted { end, body, span, .. } = stmt else {
                continue;
            };
            if target.is_some_and(|wanted| wanted != *span) {
                continue;
            }
            // @ref LLP 0041#counted-loop-expressions — the captured
            // length may have run out of proof slots. Report the K
            // expression only for a compiler-created binding.
            let container = match end {
                PureExpr::ContainerLen { container, .. } => container,
                PureExpr::Local(id, ..) if f.locals[id.0 as usize].is_temp => {
                    match f.body[..i].last() {
                        Some(IrStmt::Let {
                            dst,
                            value: PureExpr::ContainerLen { container, .. },
                            ..
                        }) if dst == id => container,
                        _ => continue,
                    }
                }
                _ => continue,
            };
            let local = &f.locals[container.0 as usize];
            if !matches!(local.ty, Ty::Arena(_)) || map.origin(*span).is_none() {
                continue;
            }
            let Some(callee) = edit_call(body, *container) else {
                continue;
            };
            let Some(target) = m.functions.iter().find(|g| g.id == callee) else {
                continue;
            };
            let (loc, _) = effects::location(m, Some(map), *span);
            let arena = &local.name;
            let helper = effects::display(&target.name);
            d.hint.push_str(&format!(
                " At {loc} the loop uses {arena}.len and passes edit {arena} to {helper}. Try binding let {name}={arena}.len before the loop and using {name} as the end. This captures the iteration count only. Check each access if the arena can shrink."
            ));
            break;
        }
    }
}

pub(super) fn query(path: &str, name: &str, std_dir: Option<&Path>, json: bool) -> i32 {
    let mut graph = match load_graph(path, std_dir) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    if graph.entry.has_errors() || !graph.errors.is_empty() {
        for error in &graph.errors {
            eprintln!("dependency error: {error}");
        }
        eprintln!("cannot report checks for an invalid graph. Run laser check {path}");
        return 1;
    }
    let Some(idx) = graph.function_index(name) else {
        eprintln!("unknown or ambiguous function {name}");
        return 1;
    };
    let mut report = verify_module(&mut graph.entry);
    let m = &graph.entry;
    let f = &report.functions[idx];
    let label = graph.source_name(&f.fn_name);
    let first = report
        .repair_queue
        .iter_mut()
        .find(|r| r.fn_name == f.fn_name)
        .map(|r| {
            if graph.map.is_some() {
                range_hints(m, std::slice::from_mut(r), None);
            }
            let (location, span) = effects::location(m, graph.map.as_ref(), r.span);
            let parent = graph
                .map
                .as_ref()
                .and_then(|map| map.origin(r.span))
                .and_then(|o| o.parent);
            (r, location, span, parent)
        });
    if json {
        let item = first.map_or_else(|| "null".to_owned(), |(r, loc, span, parent)| {
            let parent = parent.map_or_else(|| "null".to_owned(), |n| n.to_string());
            format!(
                r#"{{"kind":{},"loc":{},"span":[{},{}],"parent_line":{parent},"detail":{},"hint":{}}}"#,
                jstr(r.kind), jstr(&loc), span.start, span.end, jstr(&r.detail), jstr(&r.hint)
            )
        });
        println!(
            r#"{{"fn":{},"checks_total":{},"checks_deleted":{},"residual_count":{},"farkas_certs":{},"analysis":"tier1","revision":{},"first_residual":{item}}}"#,
            jstr(&label),
            f.checks_total,
            f.checks_deleted,
            f.residuals.len(),
            f.farkas_certs,
            jstr(&graph.revision())
        );
    } else {
        println!(
            "{label}  Tier-1 checks deleted {}/{}  |  residuals {}  |  Farkas certificates {}",
            f.checks_deleted,
            f.checks_total,
            f.residuals.len(),
            f.farkas_certs
        );
        if let Some((r, loc, _, _)) = first {
            println!("  [{}] {loc}  {}", r.kind, r.detail);
            println!("  {}", r.hint);
            println!("  Full report with laser verify {path} --explain");
        }
    }
    0
}
