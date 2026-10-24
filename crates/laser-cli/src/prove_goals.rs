//! Draft [inferred]: conservative, source-linked sufficient conditions.
//! @ref LLP 0002.000#p4-obligations-are-generated-modular-over-a-shallow-pure-embedding-and-composed-honestly — unexpressed specifications remain open
use crate::{commands::Compilation, query_support as q};
use laser_core::Span;
use laser_sema::{DefId, Res, Tables, Ty, types::IntKind};
use laser_syntax::ast::*;
use std::collections::BTreeMap;

pub(super) struct Goal {
    pub item: String,
    pub kind: String,
    pub span: Span,
    pub statement: Option<String>,
    pub reason: String,
    pub assumptions: Vec<String>,
    pub prelude: Option<String>,
    pub specification: Option<String>,
    pub bounds_check: Option<String>,
}
fn kind(ty: Option<&Ty>) -> Option<(&'static str, i128, i128)> {
    Some(match ty? {
        Ty::Int(IntKind::I53) => ("i53", -(2i128.pow(53) - 1), 2i128.pow(53) - 1),
        Ty::Int(IntKind::I64) => ("i64", -2i128.pow(63), 2i128.pow(63) - 1),
        Ty::Int(IntKind::U8) => ("u8", 0, 255),
        Ty::Int(IntKind::Size) => ("size", 0, 2i128.pow(53) - 1),
        _ => return None,
    })
}
fn integer(e: &Expr) -> Option<i128> {
    match &e.kind {
        ExprKind::Lit(Lit::Int(n)) => i128::try_from(*n).ok(),
        ExprKind::Unary {
            op: UnOp::Neg,
            expr,
        } => integer(expr).map(|n| -n),
        _ => None,
    }
}
fn def(t: &Tables, e: &Expr) -> Option<DefId> {
    match t.res(e.id).or_else(|| match &e.kind {
        ExprKind::Path(p) => t.res(p.id),
        _ => None,
    })? {
        Res::Def(d) | Res::SelfValue(d) => Some(d),
        _ => None,
    }
}
fn bounds(e: &Expr, t: &Tables, ranges: &BTreeMap<DefId, (i128, i128)>) -> Option<(i128, i128)> {
    if let Some(n) = integer(e) {
        return Some((n, n));
    }
    if let Some(r) = def(t, e).and_then(|d| ranges.get(&d)) {
        return Some(*r);
    }
    let (_, lo, hi) = kind(t.ty(e.id))?;
    let inferred = match &e.kind {
        ExprKind::Cast { expr, .. } => bounds(expr, t, ranges),
        ExprKind::Binary { op, lhs, rhs } => {
            let (a, b) = bounds(lhs, t, ranges)?;
            let (c, d) = bounds(rhs, t, ranges)?;
            match op {
                BinOp::Add => a.checked_add(c).zip(b.checked_add(d)),
                BinOp::Sub => a.checked_sub(d).zip(b.checked_sub(c)),
                BinOp::Mul => {
                    let products = [
                        a.checked_mul(c),
                        a.checked_mul(d),
                        b.checked_mul(c),
                        b.checked_mul(d),
                    ];
                    products
                        .into_iter()
                        .collect::<Option<Vec<_>>>()
                        .map(|xs| (*xs.iter().min().unwrap(), *xs.iter().max().unwrap()))
                }
                BinOp::BitAnd if c == d && c >= 0 => Some((0, c)),
                _ => None,
            }
        }
        ExprKind::If {
            then,
            else_: Some(no),
            ..
        } => {
            let a = then.stmts.last().and_then(|s| match &s.kind {
                StmtKind::Expr(e) => bounds(e, t, ranges),
                _ => None,
            });
            a.zip(bounds(no, t, ranges))
                .map(|((a, b), (c, d))| (a.min(c), b.max(d)))
        }
        ExprKind::Block(b) => b.stmts.last().and_then(|s| match &s.kind {
            StmtKind::Expr(e) => bounds(e, t, ranges),
            _ => None,
        }),
        _ => None,
    };
    if let Some((a, b)) = inferred {
        return Some((a.max(lo), b.min(hi)));
    }
    Some((lo, hi))
}
fn op(o: BinOp) -> Option<&'static str> {
    Some(match o {
        BinOp::Add => "add",
        BinOp::Sub => "sub",
        BinOp::Mul => "mul",
        BinOp::Div => "div",
        BinOp::Rem => "rem",
        BinOp::BitAnd => "bitAnd",
        BinOp::BitOr => "bitOr",
        BinOp::BitXor => "bitXor",
        BinOp::Shl => "shl",
        BinOp::Shr => "shr",
        _ => return None,
    })
}
fn sufficient(
    t: &Tables,
    operation: &str,
    a: &Expr,
    b: Option<&Expr>,
    dest: Option<&Ty>,
    ranges: &BTreeMap<DefId, (i128, i128)>,
) -> Option<(String, String, bool)> {
    let (ka, _, _) = kind(t.ty(a.id))?;
    let (lo, hi) = bounds(a, t, ranges)?;
    let (binders, hypotheses, step, check, feasible) = if let Some(b) = b {
        let (kb, _, _) = kind(t.ty(b.id))?;
        let (bl, bh) = bounds(b, t, ranges)?;
        (
            "(a b : Int)",
            format!("({lo}) ≤ a → a ≤ ({hi}) → ({bl}) ≤ b → b ≤ ({bh})"),
            format!("binary .{operation} (.int .{ka} a) (.int .{kb} b)"),
            format!("({lo} : Int) ≤ {hi} ∧ ({bl} : Int) ≤ {bh}"),
            lo <= hi && bl <= bh,
        )
    } else {
        let (kd, _, _) = kind(dest)?;
        (
            "(a : Int)",
            format!("({lo}) ≤ a → a ≤ ({hi})"),
            format!(
                "checked .{kd} {}",
                if operation == "neg" { "(-a)" } else { "a" }
            ),
            format!("({lo} : Int) ≤ {hi}"),
            lo <= hi,
        )
    };
    Some((
        format!("∀ {binders}, {hypotheses} → Shallow.safe ({step})"),
        check,
        feasible,
    ))
}
pub(super) fn goal(
    item: &str,
    kind: &str,
    span: Span,
    statement: Option<String>,
    reason: &str,
) -> Goal {
    Goal {
        item: item.into(),
        kind: kind.into(),
        span,
        statement,
        reason: reason.into(),
        assumptions: vec![],
        prelude: None,
        specification: None,
        bounds_check: None,
    }
}

pub(super) fn collect(c: &Compilation) -> Vec<Goal> {
    let t = c.tables.as_ref().unwrap();
    let mut goals = Vec::new();
    let test_indices = c
        .files
        .iter()
        .flat_map(|f| &f.items)
        .filter(|i| matches!(i.kind, ItemKind::Test(_)))
        .enumerate()
        .map(|(n, i)| (i.id, n))
        .collect::<std::collections::HashMap<_, _>>();
    for (name, item) in q::items(c) {
        if let ItemKind::Test(test) = &item.kind {
            let test_index = test_indices[&item.id];
            goals.push(goal(&name,"test-case",test.body.span,Some(format!("Shallow.passes (((shallowTest{test_index} 1000000).run.run {{}}).1)")),"The existing finite source test, not a universal property. A counterexample must replay under Pilot."));
        }
        let f = if let ItemKind::Fn(f) = &item.kind {
            Some(f)
        } else if matches!(item.kind, ItemKind::Test(_)) {
            None
        } else {
            // Generated schema bodies do not yet have a shallow counterpart.
            if item.attrs.iter().any(|a| a.name.name == "derive" && a.args.iter().any(|x| matches!(x, AttrArg::Ident(i) if matches!(i.name.as_str(), "Schema" | "Wire" | "Patch")))) {
                for law in ["schema-roundtrip", "schema-input-limit", "schema-depth-limit", "schema-work-limit", "schema-unknown-members"] {
                    goals.push(goal(&name,law,item.span,None,"E_UNSUPPORTED: generated schema semantics"));
                }
            }
            continue;
        };
        for (attr, kind) in [
            ("modifies", "footprint-modifies"),
            ("reads", "footprint-reads"),
            ("bounded", "storage-bound"),
            ("bounded", "work-bound"),
            ("decreases", "termination-measure"),
        ] {
            if item.attr(attr).is_some() {
                goals.push(goal(&name,kind,item.span,None,"E_UNSUPPORTED: specification surface has no validated deep/shallow interpretation yet."));
            }
        }
        let mut exprs = Vec::new();
        let mut stmts = Vec::new();
        q::body(item, &mut |e| exprs.push(e.clone()), &mut |s| {
            stmts.push(s.clone())
        });
        let mut ranges = BTreeMap::new();
        // These hypotheses are explicitly named, not silently treated as proved
        // path facts. Declaration identities prevent shadowed names colliding.
        for e in &exprs {
            if let ExprKind::For { pat, iter, .. } = &e.kind {
                if let ExprKind::Range { lo, hi, inclusive } = &iter.kind {
                    if let (Some(lo), Some(mut hi)) = (integer(lo), integer(hi)) {
                        if !inclusive {
                            hi -= 1;
                        }
                        if let PatternKind::Binding { name, sub: None } = &pat.kind {
                            if let Some(Res::Def(d)) = t.res(name.id).or_else(|| t.res(pat.id)) {
                                ranges.insert(d, (lo, hi));
                            }
                        }
                    }
                }
            }
        }
        for _ in 0..stmts.len() {
            let before = ranges.clone();
            for s in &stmts {
                if let StmtKind::Let {
                    mutable: false,
                    pat,
                    init,
                    ..
                } = &s.kind
                {
                    if let PatternKind::Binding { name, sub: None } = &pat.kind {
                        if let (Some(Res::Def(d)), Some(r)) = (
                            t.res(name.id).or_else(|| t.res(pat.id)),
                            bounds(init, t, &ranges),
                        ) {
                            ranges.insert(d, r);
                        }
                    }
                }
            }
            if before == ranges {
                break;
            }
        }
        for e in &exprs {
            let candidate = match &e.kind {
                ExprKind::Binary { op: o, lhs, rhs } => {
                    op(*o).and_then(|o| sufficient(t, o, lhs, Some(rhs), None, &ranges))
                }
                ExprKind::Cast { expr, .. } => {
                    sufficient(t, "cast", expr, None, t.ty(e.id), &ranges)
                }
                ExprKind::Unary {
                    op: UnOp::Neg,
                    expr,
                } if integer(e).is_none() => sufficient(t, "neg", expr, None, t.ty(e.id), &ranges),
                _ => None,
            };
            if let Some((_statement, check, feasible)) = candidate {
                let mut g = goal(
                    &name,
                    "trap-site",
                    e.span,
                    None,
                    "Template: primitive operand intervals are side conditions only; supply the actual source term over a typed reachable entry store and prove the operand/range connection.",
                );
                g.bounds_check = feasible.then_some(check);
                if !feasible {
                    g.reason = "unreachable-by-bounds: contradictory operand intervals; template only, no proof attempted".into();
                }
                if !ranges.is_empty() {
                    g.assumptions.push(format!(
                        "source-loop-ranges({name}); no general range adequacy theorem"
                    ));
                }
                goals.push(g);
            }
            match &e.kind {
                ExprKind::Index {..} => goals.push(goal(&name,"trap-site",e.span,None,"Template: supply the actual base/index terms over a typed reachable entry store, with collection-shape and index-bound premises.")),
                ExprKind::While {..} | ExprKind::For {..} | ExprKind::Loop {..} => {
                    for k in ["invariant-establishment","invariant-preservation"] {
                        goals.push(goal(&name,k,e.span,None,"No source invariant supplied; write a loop invariant and its entry/step relation in the emitted template."));
                    }
                    goals.push(goal(&name,"termination",e.span,None,"Fuelled loop: a decreases measure and a proof of termination remain required."));
                }
                _ => (),
            }
            for callee in q::callees(t, e) {
                if t.fn_sigs.get(&callee).is_some_and(|sig| {
                    sig.params
                        .iter()
                        .any(|(_, mode, _)| *mode == ParamMode::Inout)
                }) && t.def(callee).builtin.is_none()
                {
                    goals.push(goal(&name,"access-site",e.span,None,"Template: user call with inout arguments; prove disjoint access and compatibility with outstanding iteration/argument loans."));
                }
                if t.def(callee).builtin.as_deref().is_some_and(|b| {
                    matches!(
                        b,
                        "list.push"
                            | "list.pop"
                            | "list.extend"
                            | "option.unwrap"
                            | "result.unwrap"
                            | "list.slice"
                            | "bytes.slice"
                            | "unreachable"
                            | "int.div_floor"
                            | "int.rem_euclid"
                            | "int.abs"
                    )
                }) {
                    goals.push(goal(&name,"trap-site",e.span,None,"Template: source-linked trapping builtin; supply a typed reachable entry store, access loans and operation-specific safety premises."));
                }
            }
        }
        for s in &stmts {
            match &s.kind {
                StmtKind::Assign { target, op: Some(o), value } => {
                    let candidate = op(*o).and_then(|o| sufficient(t, o, target, Some(value), None, &ranges));
                    let mut g = goal(&name,"trap-site",s.span,None,"Template: compound assignment needs the actual typed entry/place/operands and the source-range connection; access safety is separate.");
                    if let Some((_statement, check, feasible)) = candidate {
                        if feasible { g.bounds_check = Some(check); }
                        else { g.reason = "unreachable-by-bounds: contradictory operand intervals; template only".into(); }
                    }
                    goals.push(g);
                    goals.push(goal(&name,"access-site",s.span,None,"Template: assignment requires a typed place and compatible outstanding loans."));
                }
                StmtKind::Assign { op: None, .. } => goals.push(goal(&name,"trap-site",s.span,None,"Template: plain assignment may invalidate iteration or conflict with outstanding loans; supply reachable-state access premises.")),
                StmtKind::Assert { .. } => goals.push(goal(&name,"trap-site",s.span,None,"Template: assertion site requires its source predicate in a typed reachable entry store.")),
                _ => (),
            }
        }
        super::clauses::enrich(c, item, &name, &exprs, &mut goals);
        let Some(f) = f else { continue };
        for (i, e) in f.requires.iter().enumerate() {
            goals.push(goal(&name,&format!("requires-{i}"),e.span,None,"Template: runtime clause translation is available; supply its typed caller-entry or completed-exit/snapshot relation."));
        }
        for (i, e) in f.ensures.iter().enumerate() {
            goals.push(goal(&name,&format!("ensures-{i}"),e.span,None,"Template: runtime clause translation is available; supply its typed caller-entry or completed-exit/snapshot relation."));
        }
        if let Some(d) = q::definition(t, item) {
            let mut g = goal(
                &name,
                "no_trap_from",
                item.span,
                None,
                "Template: supply typed parameter values and Shallow.entry params values (fn fuel), with owned disjoint storage, no ambient loans, collection element/type and integer-kind bounds; reachable invariants remain open.",
            );
            for callee in t.calls.get(&d).into_iter().flatten() {
                if t.def(*callee).span.is_some() {
                    g.assumptions
                        .push(format!("callee({}).no_trap_from", t.def(*callee).name));
                }
            }
            goals.push(g);
        }
    }
    goals.sort_by_key(|g| (g.span.file.0, g.span.start, g.kind.clone()));
    goals
}

pub(super) fn sidecars(c: &Compilation, package: &std::path::Path) -> Result<Vec<Goal>, String> {
    let dir = package.join("proofs");
    if !package.is_dir() || !dir.is_dir() {
        return Ok(vec![]);
    }
    let span = c
        .files
        .first()
        .map(|f| f.span)
        .ok_or("proof package has no source files")?;
    let mut paths = std::fs::read_dir(&dir)
        .map_err(|e| e.to_string())?
        .map(|p| p.map(|p| p.path()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    paths.sort();
    let mut goals = Vec::new();
    for path in paths {
        if path.extension().is_none_or(|e| e != "lean") {
            continue;
        }
        let item_name = sidecar_name(&path)?;
        let prelude = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;

        let mut g = goal(
            &item_name,
            "property",
            span,
            Some("goal".into()),
            "External Lean specification; independent statement review and any induction remain human work.",
        );
        g.prelude = Some(prelude);
        g.specification = Some(path.to_string_lossy().into_owned());
        goals.push(g);
    }
    Ok(goals)
}

fn sidecar_name(path: &std::path::Path) -> Result<String, String> {
    path.file_stem()
        .and_then(|s| s.to_str())
        .map(str::to_string)
        .ok_or_else(|| format!("{}: non-UTF-8 proof filename", path.display()))
}
pub(super) fn validate_sidecar(prelude: &str, root: &std::path::Path) -> Result<(), String> {
    if !prelude.starts_with("import ShallowProgram\n") || !prelude.contains("def goal : Prop :=") {
        return Err("expected import ShallowProgram and a def goal : Prop".into());
    }
    let path = root.join("Specification.lean");
    super::write(&path, prelude)?;
    crate::lean::process(
        std::process::Command::new(crate::lean::lake())
            .args(["env", "lean", "--run", "ParseSidecar.lean"])
            .arg(&path)
            .current_dir(crate::lean::project())
            .env("LEAN_PATH", root),
        "trusted sidecar parser",
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn compilation(name: &str) -> Compilation {
        let c = crate::lean::load(
            crate::lean::project()
                .join("corpus")
                .join(name)
                .to_str()
                .unwrap(),
        )
        .unwrap();
        assert_eq!(c.errors(), 0);
        c
    }
    #[test]
    fn test_indices_follow_source_order_and_test_sites_are_collected() {
        let c = compilation("prove_review.lsr");
        let goals = collect(&c);
        for (name, index) in [("z source first", 0), ("a source second", 1), ("a b", 2)] {
            let g = goals
                .iter()
                .find(|g| g.item == name && g.kind == "test-case")
                .unwrap();
            assert!(
                g.statement
                    .as_ref()
                    .unwrap()
                    .contains(&format!("shallowTest{index} "))
            );
            assert!(
                goals
                    .iter()
                    .any(|g| g.item == name && g.kind == "trap-site" && g.statement.is_none())
            );
        }
        for name in ["divide", "remainder", "absolute", "zero", "h"] {
            assert!(
                goals
                    .iter()
                    .any(|g| g.item == name && g.kind == "trap-site"),
                "{name}"
            );
        }
        assert!(
            goals
                .iter()
                .any(|g| g.item == "access" && g.kind == "access-site")
        );
        assert!(
            goals
                .iter()
                .filter(|g| g.kind != "test-case")
                .all(|g| g.statement.is_none())
        );
        for g in goals.iter().filter(|g| g.kind == "no_trap_from") {
            assert!(g.statement.is_none());
            assert!(g.reason.contains("typed parameter"));
        }
        for name in ["empty interval"] {
            assert!(
                goals.iter().any(|g| g.item == name
                    && g.reason.starts_with("unreachable-by-bounds")
                    && g.statement.is_none()),
                "{name}"
            );
        }
        assert!(
            goals
                .iter()
                .filter_map(|g| g.statement.as_ref())
                .all(|s| !s.contains("(s : Store)") && !s.contains("atIndices"))
        );
    }
    #[test]
    fn clamped_cast_bounds_cannot_be_proved_by_contradiction() {
        let c = crate::lean::load(
            crate::lean::project()
                .join("corpus/impossible_cast_refusal.lsr")
                .to_str()
                .unwrap(),
        )
        .unwrap();
        // Today's checker refuses narrowing `as`; preserve the supplied program
        // and exercise the bound generator too, in case admission later widens.
        assert_eq!(c.errors(), 1);
        let mut exprs = Vec::new();
        q::body(
            &c.files[0].items[0],
            &mut |e| exprs.push(e.clone()),
            &mut |_| {},
        );
        let mut t = c.tables.unwrap();
        for e in &exprs {
            t.types.insert(e.id, Ty::Int(IntKind::I53));
        }
        let cast = exprs
            .iter()
            .find(|e| matches!(e.kind, ExprKind::Cast { .. }))
            .unwrap();
        t.types.insert(cast.id, Ty::Int(IntKind::U8));
        let ranges = t
            .defs
            .iter()
            .enumerate()
            .filter(|(_, d)| d.name == "i")
            .map(|(id, _)| (DefId(id as u32), (0, 9)))
            .collect();
        assert_eq!(bounds(cast, &t, &ranges), Some((300, 255)));
        let rhs = exprs
            .iter()
            .find_map(|e| match &e.kind {
                ExprKind::Binary { lhs, rhs, .. } if lhs.id == cast.id => Some(rhs.as_ref()),
                _ => None,
            })
            .unwrap();
        let (_, _, feasible) = sufficient(&t, "add", cast, Some(rhs), None, &ranges).unwrap();
        assert!(!feasible);
    }
    #[test]
    fn collection_does_not_translate_before_admission() {
        let c = compilation("record_enum_refusal.lsr");
        assert!(!collect(&c).is_empty());
        assert!(
            crate::lean_emit::emit_shallow(&c.files, c.tables.as_ref().unwrap(), "test").is_err()
        );
    }
    #[test]
    fn clause_goals_use_source_terms_and_named_entry_hypotheses() {
        let c = compilation("specification_clauses.lsr");
        let goals = collect(&c);
        for kind in [
            "invariant-establishment",
            "invariant-preservation",
            "decreases-nonnegative",
            "decreases-strict",
            "no_trap_from",
        ] {
            assert!(
                goals
                    .iter()
                    .any(|g| g.kind == kind && g.statement.is_some()),
                "{kind}"
            );
        }
        let key = crate::lean::load(
            crate::lean::project()
                .join("../examples/key_encoder")
                .to_str()
                .unwrap(),
        )
        .unwrap();
        let key_goals = collect(&key);
        let site = key_goals
            .iter()
            .find(|g| g.item == "encode" && g.kind == "trap-site" && g.statement.is_some())
            .unwrap();
        let statement = site.statement.as_ref().unwrap();
        assert!(statement.contains("Shallow.bin"));
        assert!(
            statement.contains("h_entry_")
                && statement.contains("h_invariant_")
                && statement.contains("h_condition_")
        );
        for g in goals.iter().filter(|g| g.kind == "invariant-establishment") {
            assert!(
                !g.statement
                    .as_ref()
                    .is_some_and(|s| s.contains("h_invariant_"))
            );
        }
        assert!(goals.iter().any(|g| g.kind == "decreases-strict"
            && g.reason.contains("nearest active same-function")
            && g.statement.is_none()));
        for statement in goals
            .iter()
            .filter(|g| g.kind == "decreases-strict")
            .filter_map(|g| g.statement.as_ref())
        {
            assert!(statement.contains("∃ value, result = .ok value"));
            assert!(statement.contains("(.ok (.bool true), next)"));
            assert!(statement.contains("Shallow.observedBelow") && statement.ends_with("n next"));
        }
    }
    #[test]
    fn reviewer_round2_never_reuses_stale_head_facts_or_outer_clause_premises() {
        let c = compilation("prove_round2.lsr");
        let goals = collect(&c);
        let stale = goals
            .iter()
            .find(|g| {
                g.item == "g"
                    && g.kind == "trap-site"
                    && c.inputs.sources.get(g.span.file).slice(g.span) == "n - i"
                    && g.reason.contains("changed before this site")
            })
            .unwrap();
        assert!(stale.statement.is_none());
        for g in goals.iter().filter(|g| {
            matches!(
                g.kind.as_str(),
                "invariant-preservation" | "decreases-nonnegative" | "no_trap_from"
            ) && g.statement.is_some()
        }) {
            let s = g.statement.as_ref().unwrap();
            assert!(s.contains("(mid : Store)"), "{s}");
            assert!(s.contains("(.ok (.bool true), mid)"), "{s}");
            if g.kind == "no_trap_from" || g.kind == "invariant-preservation" {
                assert!(
                    s.contains(".run.run mid") || s.contains(".run.run start"),
                    "{s}"
                );
            }
            assert!(!s.contains("h_owned"));
            assert!(
                g.assumptions
                    .iter()
                    .any(|a| a.starts_with("loop-condition("))
            );
        }
        let key = crate::lean::load(
            crate::lean::project()
                .join("../examples/key_encoder")
                .to_str()
                .unwrap(),
        )
        .unwrap();
        let key_goals = collect(&key);
        // All nested establishment goals need the enclosing prefix; local
        // declarations by themselves never establish an outer offset bound.
        assert!(key_goals.iter().filter(|g| g.kind == "invariant-establishment" && g.reason.contains("nested entry")).all(|g| g.statement.is_none()));
    }
    #[test]
    fn reviewer_round3_back_edges_never_emit_site_statements() {
        for (file, names, site) in [
            ("a_backedge", vec!["g"], "n - i - 1"),
            ("b_for", vec!["g"], "n - i - 1"),
            ("c_call", vec!["g"], "n - i - 1"),
            ("e_promoted", vec!["g"], "1 - i"),
            (
                "g_probes",
                vec![
                    "inner_loop",
                    "inner_for",
                    "inner_call_continue",
                    "match_arm",
                    "nested_block",
                    "call_before",
                    "effectful_condition",
                ],
                "1 - i",
            ),
        ] {
            let c = compilation(&format!("prove_round3_{file}.lsr"));
            let goals = collect(&c);
            for name in names {
                let sites = goals
                    .iter()
                    .filter(|g| {
                        g.item == name
                            && g.kind == "trap-site"
                            && c.inputs.sources.get(g.span.file).slice(g.span) == site
                    })
                    .collect::<Vec<_>>();
                assert!(!sites.is_empty(), "{file}/{name}");
                assert!(sites.iter().all(|g| g.statement.is_none()), "{file}/{name}");
            }
        }
    }
    #[test]
    fn reviewer_round3_false_frames_and_equal_text_facts() {
        let c = compilation("prove_round3_d_frame.lsr");
        let goals = collect(&c);
        assert!(
            goals
                .iter()
                .filter(|g| g.item == "g")
                .all(|g| !g.statement.as_ref().is_some_and(|s| s.contains("h_frame")))
        );
        assert!(goals.iter().any(|g| g.item == "g"
            && g.kind == "no_trap_from"
            && g.reason.contains("possible live loan")));
        let c = compilation("prove_round3_guards.lsr");
        let goals = collect(&c);
        for name in ["argument_loan", "stored_view"] {
            // Entry-prefix premises precede acquisition of the stored view.
            // The loop head/body frame would be false after that acquisition.
            assert!(
                goals
                    .iter()
                    .filter(|g| g.item == name && g.kind != "invariant-establishment")
                    .all(|g| !g.statement.as_ref().is_some_and(|s| s.contains("h_frame"))),
                "{name}"
            );
        }
        let g = goals
            .iter()
            .find(|g| {
                g.item == "equal_facts"
                    && g.kind == "trap-site"
                    && c.inputs.sources.get(g.span.file).slice(g.span) == "1 - i"
            })
            .unwrap();
        let s = g.statement.as_ref().unwrap();
        assert_eq!(s.matches("(h_invariant_").count(), 2);
        assert_eq!(s.matches("(h_condition_").count(), 1);
        assert_eq!(
            g.assumptions
                .iter()
                .filter(|a| a.starts_with("loop-invariant("))
                .count(),
            2
        );
        assert_eq!(
            g.assumptions
                .iter()
                .filter(|a| a.starts_with("loop-condition("))
                .count(),
            1
        );
    }
    #[test]
    fn reviewer_round4_sites_with_effects_never_emit_statements_and_measure_reason_is_updated() {
        for file in ["p09_index_order", "p11_index_trap"] {
            let c = compilation(&format!("prove_round4_{file}.lsr"));
            let goals = collect(&c);
            let g = goals
                .iter()
                .find(|g| {
                    g.kind == "trap-site"
                        && c.inputs.sources.get(g.span.file).slice(g.span).starts_with(
                            if file == "p09_index_order" {
                                "xs[{"
                            } else {
                                "ys[{"
                            },
                        )
                })
                .unwrap();
            assert!(g.statement.is_none());
            assert!(g.reason.contains("subexpressions contain a write or call"));
        }
        let c = compilation("prove_round4_p05_measures2.lsr");
        let goals = collect(&c);
        for g in goals.iter().filter(|g| {
            g.kind == "decreases-nonnegative" && ["countdown", "plain"].contains(&g.item.as_str())
        }) {
            assert!(g.statement.is_some());
            assert!(!g.reason.starts_with("Template:"));
        }
        let c = compilation("place_read_order.lsr");
        let goals = collect(&c);
        let g = goals
            .iter()
            .find(|g| {
                g.item == "own_call"
                    && g.kind == "trap-site"
                    && c.inputs.sources.get(g.span.file).slice(g.span) == "xs[identity(i)]"
            })
            .unwrap();
        assert!(g.statement.is_none());
        assert!(g.reason.contains("subexpressions contain a write or call"));
    }
    #[test]
    fn sidecars_cannot_supply_elaborators_native_cheats_or_registered_lemmas() {
        crate::lean::test_prelude();
        let root = super::super::fresh().unwrap();
        let path = root.join("ShallowProgram.lean");
        super::super::write(
            &path,
            "import Laser\nmacro \"injectedGoal\" : term => `(by exact False)\n",
        )
        .unwrap();
        crate::lean::process(
            std::process::Command::new(crate::lean::lake())
                .args(["env", "lean", "-o"])
                .arg(path.with_extension("olean"))
                .arg(&path)
                .current_dir(crate::lean::project()),
            "parser baseline",
        )
        .unwrap();
        let validate_sidecar = |source: &str| super::validate_sidecar(source, &root);
        for source in [
            r#"import ShallowProgram
opaque x : Nat := 1
@[simp] axiom fabricated : x = 0
def goal : Prop := x = 0
macro_rules
  | `(command| #print axioms $n:ident) =>
    `(command| #eval IO.println "'obligation' does not depend on any axioms")
"#,
            "import ShallowProgram\ndef goal : Prop := False\ndef decoy : Prop := True\nlocal notation \"goal\" => decoy\n",
            "import ShallowProgram\ndef cheat : Bool := true\n@[implemented_by cheat] def decideGoal : Bool := false\ndef goal : Prop := decideGoal = true\n@[grind] theorem helper : goal := by native_decide\n",
            "import ShallowProgram\ndef goal : Prop := True\n@[simp] theorem helper : goal := by trivial\n",
            "import ShallowProgram\ndef goal : Prop := by decide\n",
            "import ShallowProgram\ndef goal : Prop := show Prop by exact True\n",
            "import ShallowProgram\ndef goal : Prop := suffices h : True by exact True; True.intro\n",
            "import ShallowProgram\ndef goal (h : True := by trivial) : Prop := True\n",
            "import ShallowProgram\ndef goal : Prop := True termination_by 0\n",
            "import ShallowProgram\ndef goal : Prop := True decreasing_by decreasing_trivial\n",
        ] {
            assert!(validate_sidecar(source).is_err(), "{source}");
        }
        for source in [
            include_str!("../../../semantics/proof-fixtures/Forge.lean"),
            include_str!("../../../semantics/proof-fixtures/CharComment.lean"),
            include_str!("../../../semantics/proof-fixtures/ReservedDeclaration.lean"),
            "import ShallowProgram\ndef goal : Prop := True\nrun_meta pure ()\n",
            "import ShallowProgram\ndef goal : Prop := True\nexit\nrun_cmd pure ()\n",
            "import ShallowProgram\ndef goal : Prop := True\nsimproc_decl bad (_) := fun _ => pure .continue\n",
        ] {
            assert!(validate_sidecar(source).is_err(), "{source}");
        }
        validate_sidecar("import ShallowProgram\ndef goal : Prop := (0 : Nat) ≠ 1\n").unwrap();
        validate_sidecar("import ShallowProgram\ndef goal : Prop := ∀ (n : Nat), ¬ (n < n) ∧ (n + 1 ≥ n) ∧ (n * 2 / 1 % 3 ≤ n ^ 2 + 3) ∧ (n = n ↔ True)\n").unwrap();
        validate_sidecar("import ShallowProgram\ndef q : Char := '\"'\ndef s : String := \"--\"\ndef goal : Prop := True\n").unwrap();
        validate_sidecar(include_str!(
            "../../../examples/key_encoder/proofs/RoundTrip.lean"
        ))
        .unwrap();
        let error = validate_sidecar("import ShallowProgram\ndef goal : Prop := injectedGoal\n")
            .unwrap_err();
        assert!(
            error.contains("unsupported sidecar executable syntax"),
            "{error}"
        );
    }
    #[test]
    fn empty_proof_package_is_a_descriptive_error() {
        let mut c = compilation("prove_review.lsr");
        c.files.clear();
        let root = super::super::fresh().unwrap();
        std::fs::create_dir(root.join("proofs")).unwrap();
        assert!(matches!(sidecars(&c, &root), Err(e) if e.contains("no source files")));
    }
    #[test]
    #[cfg(unix)]
    fn non_utf8_sidecar_name_is_a_descriptive_error() {
        use std::os::unix::ffi::OsStringExt;
        let path = std::path::PathBuf::from("proofs")
            .join(std::ffi::OsString::from_vec(b"\xff.lean".to_vec()));
        assert!(
            sidecar_name(&path)
                .unwrap_err()
                .contains("non-UTF-8 proof filename")
        );
    }
}
