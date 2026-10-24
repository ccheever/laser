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
) -> Option<String> {
    let (ka, _, _) = kind(t.ty(a.id))?;
    let (lo, hi) = bounds(a, t, ranges)?;
    let (binders, hypotheses, step) = if let Some(b) = b {
        let (kb, _, _) = kind(t.ty(b.id))?;
        let (bl, bh) = bounds(b, t, ranges)?;
        (
            "(a b : Int)",
            format!("({lo}) ≤ a → a ≤ ({hi}) → ({bl}) ≤ b → b ≤ ({bh})"),
            format!("binary .{operation} (.int .{ka} a) (.int .{kb} b)"),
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
        )
    };
    Some(format!("∀ {binders}, {hypotheses} → Shallow.safe ({step})"))
}
fn goal(item: &str, kind: &str, span: Span, statement: Option<String>, reason: &str) -> Goal {
    Goal {
        item: item.into(),
        kind: kind.into(),
        span,
        statement,
        reason: reason.into(),
        assumptions: vec![],
        prelude: None,
        specification: None,
    }
}

pub(super) fn collect(c: &Compilation) -> Vec<Goal> {
    let t = c.tables.as_ref().unwrap();
    let mut goals = Vec::new();
    let mut test_index = 0;
    for (name, item) in q::items(c) {
        if let ItemKind::Test(test) = &item.kind {
            goals.push(goal(&name,"test-case",test.body.span,Some(format!("Shallow.passes (((shallowTest{test_index} 1000000).run.run {{}}).1)")),"The existing finite source test, not a universal property. A counterexample must replay under Pilot."));
            test_index += 1;
            continue;
        }
        let ItemKind::Fn(f) = &item.kind else {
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
            if let Some(statement) = candidate {
                let mut g = goal(
                    &name,
                    "trap-site",
                    e.span,
                    Some(statement),
                    "Sufficient local primitive safety; typed operand ranges, not path reachability.",
                );
                if !ranges.is_empty() {
                    g.assumptions.push(format!(
                        "source-loop-ranges({name}); no general range adequacy theorem"
                    ));
                }
                goals.push(g);
            }
            match &e.kind {
                ExprKind::Index {..} => goals.push(goal(&name,"trap-site",e.span,Some("∀ (xs : List Value) (i : Nat), Shallow.safe (atIndices (.list xs) [i])".into()),"Index safety requires a reachable-state bound; local type-wide condition is stronger.")),
                ExprKind::While {..} | ExprKind::For {..} | ExprKind::Loop {..} => {
                    for k in ["invariant-establishment","invariant-preservation"] {
                        goals.push(goal(&name,k,e.span,None,"No source invariant supplied; write a loop invariant and its entry/step relation in the emitted template."));
                    }
                    goals.push(goal(&name,"termination",e.span,None,"Fuelled loop: a decreases measure and a proof of termination remain required."));
                }
                _ => (),
            }
            for callee in q::callees(t, e) {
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
                    )
                }) {
                    let statement = crate::lean_emit::shallow_expression(e, t).ok().map(|term| {
                        format!("∀ (fuel : Nat) (s : Store), Shallow.safe ((({term}).run.run s).1)")
                    });
                    goals.push(goal(&name,"trap-site",e.span,statement,"Exact shallow site over every store is a sufficient condition; typed reachable-state/access hypotheses remain to be supplied."));
                }
            }
        }
        for s in &stmts {
            if let StmtKind::Assign {
                target,
                op: Some(o),
                value,
            } = &s.kind
            {
                let statement =
                    op(*o).and_then(|o| sufficient(t, o, target, Some(value), None, &ranges));
                goals.push(goal(&name,"trap-site",s.span,statement,"Compound assignment uses the same checked primitive; no path invariant assumed."));
            }
        }
        for (i, e) in f.requires.iter().enumerate() {
            goals.push(goal(&name,&format!("requires-{i}"),e.span,None,"E_UNSUPPORTED: runtime contract translation/old snapshots are outside the deep validated slice."));
        }
        for (i, e) in f.ensures.iter().enumerate() {
            goals.push(goal(&name,&format!("ensures-{i}"),e.span,None,"E_UNSUPPORTED: runtime contract translation/old snapshots are outside the deep validated slice."));
        }
        if let Some(d) = q::definition(t, item) {
            let mut g = goal(
                &name,
                "no_trap_from",
                item.span,
                Some(format!(
                    "∀ (fuel : Nat) (s : Store), Shallow.safe (((fn{} fuel).run.run s).1)",
                    d.0
                )),
                "Partial safety over every store is sufficient but stronger than typed entry safety; unknown includes fuel exhaustion. Profile status composes every obligation.",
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
        let prelude = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
        if !prelude.starts_with("import ShallowProgram\n")
            || prelude.contains("sorry")
            || !prelude.contains("def goal : Prop :=")
        {
            return Err(format!(
                "{}: expected import ShallowProgram, a def goal : Prop, and no sorry in the statement",
                path.display()
            ));
        }
        let mut g = goal(
            path.file_stem().unwrap().to_str().unwrap(),
            "property",
            c.files[0].span,
            Some("goal".into()),
            "External Lean specification; independent statement review and any induction remain human work.",
        );
        g.prelude = Some(prelude);
        g.specification = Some(path.to_string_lossy().into_owned());
        goals.push(g);
    }
    Ok(goals)
}
