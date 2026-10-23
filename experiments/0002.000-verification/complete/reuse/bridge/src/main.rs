//! @ref LLP 0002.000#62-baselines-edits-and-measurements — typed AST extraction for the real range consumer
use laser_core::{FileId, Json, diag::Diagnostics};
use laser_sema::{Res, Tables};
use laser_syntax::ast::*;

type R<T> = Result<T, String>;
fn obj(entries: Vec<(&str, Json)>) -> Json {
    let mut out = Json::object();
    for (key, value) in entries {
        out.set(key, value);
    }
    out
}
fn arr(values: Vec<Json>) -> Json {
    Json::Array(values)
}
fn list(tag: &str, mut values: Vec<Json>) -> Json {
    values.insert(0, tag.into());
    arr(values)
}
fn path(p: &Path) -> R<String> {
    if p.segments.iter().any(|s| !s.args.is_empty()) {
        return Err("generic path".into());
    }
    Ok(p.segments
        .iter()
        .map(|s| s.name.name.as_str())
        .collect::<Vec<_>>()
        .join("."))
}
fn ty(t: &Type) -> R<String> {
    Ok(match &t.kind {
        TypeKind::Path(p) => p
            .segments
            .iter()
            .map(|s| {
                if s.args.is_empty() {
                    Ok(s.name.name.clone())
                } else {
                    Ok(format!(
                        "{}<{}>",
                        s.name.name,
                        s.args.iter().map(ty).collect::<R<Vec<_>>>()?.join(",")
                    ))
                }
            })
            .collect::<R<Vec<_>>>()?
            .join("."),
        TypeKind::View {
            mutable: false,
            elem,
        } => format!("[]{}", ty(elem)?),
        TypeKind::Tuple(xs) => format!("({})", xs.iter().map(ty).collect::<R<Vec<_>>>()?.join(",")),
        _ => return Err("unsupported type".into()),
    })
}
fn pat(p: &Pattern) -> R<Json> {
    Ok(match &p.kind {
        PatternKind::Binding { name, sub: None } => list("bind", vec![name.name.as_str().into()]),
        PatternKind::Path(p) => list("variant", vec![path(p)?.into()]),
        PatternKind::Tuple(xs) => list("tuple", xs.iter().map(pat).collect::<R<_>>()?),
        PatternKind::TupleStruct { path: p, fields } => list(
            "variant",
            vec![
                path(p)?.into(),
                arr(fields.iter().map(pat).collect::<R<_>>()?),
            ],
        ),
        _ => return Err("unsupported pattern".into()),
    })
}
// Option dispatch is a closed two-case split, not a general ordered-pattern
// interpreter. Refuse duplicates before any arm body can enter the proof model.
fn check_option_arms(arms: &[Arm]) -> R<()> {
    if arms.len() != 2 {
        return Err("exactly one Some and one None arm required".into());
    }
    let mut some = false;
    let mut none = false;
    for arm in arms {
        if arm.guard.is_some() {
            return Err("match guards unsupported".into());
        }
        match &arm.pat.kind {
            PatternKind::Path(p) if path(p)? == "None" && !none => none = true,
            PatternKind::TupleStruct { path: p, fields } if path(p)? == "Some" && !some => {
                let [payload] = fields.as_slice() else {
                    return Err("Some requires one tuple payload".into());
                };
                let PatternKind::Tuple(bindings) = &payload.kind else {
                    return Err("Some requires a two-binding tuple".into());
                };
                if bindings.len() != 2
                    || bindings
                        .iter()
                        .any(|p| !matches!(&p.kind, PatternKind::Binding { sub: None, .. }))
                {
                    return Err("Some requires a two-binding tuple".into());
                }
                some = true;
            }
            _ => {
                return Err(
                    "exactly one Some and one None arm required; other selectors unsupported"
                        .into(),
                );
            }
        }
    }
    if !some || !none {
        return Err("exactly one Some and one None arm required".into());
    }
    Ok(())
}
struct Extract<'a> {
    tables: &'a Tables,
}
impl Extract<'_> {
    fn expr(&self, e: &Expr) -> R<Json> {
        let t = self.tables.types.get(&e.id).ok_or("untyped expression")?;
        let node = match &e.kind {
            ExprKind::Path(p) => {
                let resolution = self
                    .tables
                    .resolutions
                    .get(&p.id)
                    .or_else(|| self.tables.resolutions.get(&e.id))
                    .ok_or_else(|| format!("unresolved path {}", path(p).unwrap_or_default()))?;
                let Res::Def(id) = resolution else {
                    return Err("non-definition path".into());
                };
                let d = self.tables.def(*id);
                list(
                    "name",
                    vec![
                        path(p)?.into(),
                        format!("{:?}", d.kind).into(),
                        d.name.as_str().into(),
                        d.parent
                            .map(|p| self.tables.def(p).name.as_str())
                            .unwrap_or("")
                            .into(),
                    ],
                )
            }
            ExprKind::Lit(Lit::Int(n)) if *n < 256 => list("int", vec![(*n as u32).into()]),
            ExprKind::Lit(Lit::Bool(b)) => list("bool", vec![(*b).into()]),
            ExprKind::Call { callee, args } => list(
                "call",
                vec![
                    self.expr(callee)?,
                    arr(args.iter().map(|x| self.expr(x)).collect::<R<_>>()?),
                ],
            ),
            ExprKind::MethodCall {
                receiver,
                method,
                turbofish,
                args,
            } if turbofish.is_empty() => {
                let method_res = self.tables.methods.get(&e.id).ok_or("unresolved method")?;
                let d = self.tables.def(method_res.fn_def);
                list(
                    "method",
                    vec![
                        self.expr(receiver)?,
                        method.name.as_str().into(),
                        d.builtin.as_deref().unwrap_or("").into(),
                        arr(args.iter().map(|x| self.expr(x)).collect::<R<_>>()?),
                    ],
                )
            }
            ExprKind::List(xs) => list("list", xs.iter().map(|x| self.expr(x)).collect::<R<_>>()?),
            ExprKind::Tuple(xs) => {
                list("tuple", xs.iter().map(|x| self.expr(x)).collect::<R<_>>()?)
            }
            ExprKind::Unary {
                op: UnOp::Not,
                expr,
            } => list("not", vec![self.expr(expr)?]),
            ExprKind::Binary { op, lhs, rhs }
                if matches!(op, BinOp::Lt | BinOp::Ge | BinOp::And) =>
            {
                list(
                    "binary",
                    vec![op.symbol().into(), self.expr(lhs)?, self.expr(rhs)?],
                )
            }
            ExprKind::If { cond, then, else_ } => list(
                "if",
                vec![
                    self.expr(cond)?,
                    self.block(then)?,
                    else_
                        .as_ref()
                        .map(|x| self.expr(x))
                        .transpose()?
                        .unwrap_or(Json::Null),
                ],
            ),
            ExprKind::Block(b) => list("block", vec![self.block(b)?]),
            ExprKind::Match { scrutinee, arms } => {
                check_option_arms(arms)?;
                list(
                    "match",
                    vec![
                        self.expr(scrutinee)?,
                        arr(arms
                            .iter()
                            .map(|a| Ok(arr(vec![pat(&a.pat)?, self.expr(&a.body)?])))
                            .collect::<R<_>>()?),
                    ],
                )
            }
            ExprKind::For {
                label: None,
                pat: p,
                iter,
                body,
            } => list("for", vec![pat(p)?, self.expr(iter)?, self.block(body)?]),
            ExprKind::Return(Some(x)) => list("return", vec![self.expr(x)?]),
            _ => return Err(format!("unsupported expression at {}", e.span.start)),
        };
        Ok(obj(vec![("type", format!("{t:?}").into()), ("node", node)]))
    }
    fn block(&self, b: &Block) -> R<Json> {
        Ok(arr(b
            .stmts
            .iter()
            .map(|s| {
                Ok(match &s.kind {
                    StmtKind::Let {
                        mutable,
                        pat: p,
                        ty: None,
                        init,
                    } => list("let", vec![(*mutable).into(), pat(p)?, self.expr(init)?]),
                    StmtKind::Assign {
                        target,
                        op: None,
                        value,
                    } => list("assign", vec![self.expr(target)?, self.expr(value)?]),
                    StmtKind::Expr(e) => list("expr", vec![self.expr(e)?]),
                    _ => return Err("unsupported statement".into()),
                })
            })
            .collect::<R<_>>()?))
    }
}
// The admitted fragment uses spelling-keyed environments. Reject shadowing
// globally within each function instead of pretending nested names are identical.
fn check_bindings(value: &Json, seen: &mut std::collections::BTreeSet<String>) -> R<()> {
    match value {
        Json::Array(xs) => {
            if xs.first().and_then(Json::as_str) == Some("bind") && xs.len() == 2 {
                let name = xs[1].as_str().ok_or("malformed binder")?;
                if !seen.insert(name.to_string()) {
                    return Err(format!("duplicate or shadowed binder {name}"));
                }
            }
            if xs.first().and_then(Json::as_str) == Some("let") && xs.len() == 4 {
                if let Some(Json::Array(node)) = xs[3].get("node") {
                    if node.first().and_then(Json::as_str) == Some("name")
                        && matches!(node.get(2).and_then(Json::as_str), Some("Local" | "Param"))
                    {
                        return Err("direct-name let aliases are outside the reuse fragment".into());
                    }
                }
            }
            for child in xs {
                check_bindings(child, seen)?;
            }
        }
        Json::Object(xs) => {
            for (_, child) in xs {
                check_bindings(child, seen)?;
            }
        }
        _ => {}
    }
    Ok(())
}
// This bounded experiment admits tail expressions only. Reject every explicit
// return, including returns hidden in operand/argument blocks, before proving.
fn reject_returns(value: &Json) -> R<()> {
    match value {
        Json::Object(xs) => {
            if let Some(Json::Array(node)) = value.get("node") {
                if node.first().and_then(Json::as_str) == Some("return") {
                    return Err("all explicit returns are outside the reuse fragment".into());
                }
            }
            for (_, child) in xs {
                reject_returns(child)?;
            }
        }
        Json::Array(xs) => {
            for child in xs {
                reject_returns(child)?;
            }
        }
        _ => {}
    }
    Ok(())
}
fn extract(codec: &str, source: &str) -> R<Json> {
    let mut diagnostics = Diagnostics::new();
    let (c, next) = laser_syntax::parse_file(FileId(0), codec, 0, &mut diagnostics);
    let (s, _) = laser_syntax::parse_file(FileId(1), source, next, &mut diagnostics);
    if !diagnostics.items.is_empty() {
        return Err(format!("parse: {:?}", diagnostics.items));
    }
    if c.items.len() != 3 || s.items.len() != 2 {
        return Err("exactly codec enum/two functions and two consumer functions required".into());
    }
    let files = vec![c, s];
    let tables = laser_sema::check_package(&files, &mut diagnostics);
    if diagnostics.has_errors() {
        return Err(format!("sema: {:?}", diagnostics.items));
    }
    let ex = Extract { tables: &tables };
    let mut functions = vec![];
    for (item, expected) in files[1]
        .items
        .iter()
        .zip(["scan_range_gte_lt", "scan_contains"])
    {
        let ItemKind::Fn(f) = &item.kind else {
            return Err("function required".into());
        };
        if !item.attrs.is_empty()
            || !item.is_pub
            || f.name.name != expected
            || f.is_async
            || !f.generics.is_empty()
            || f.self_param.is_some()
            || !f.uses.is_empty()
            || !f.requires.is_empty()
            || !f.ensures.is_empty()
        {
            return Err("unsupported function envelope".into());
        }
        let FnBody::Block(body) = &f.body else {
            return Err("body required".into());
        };
        let params = f
            .params
            .iter()
            .map(|p| {
                if p.mode != ParamMode::Default || !p.attrs.is_empty() {
                    return Err("unsupported param envelope".into());
                }
                Ok(arr(vec![p.name.name.as_str().into(), ty(&p.ty)?.into()]))
            })
            .collect::<R<Vec<_>>>()?;
        let effects = f.effects.as_ref().ok_or("explicit effects required")?;
        if !effects.plus.is_empty()
            || effects
                .effects
                .iter()
                .map(|e| e.name.as_str())
                .collect::<Vec<_>>()
                != ["alloc", "trap"]
        {
            return Err("effects changed".into());
        }
        let serialized_body = ex.block(body)?;
        let mut seen = std::collections::BTreeSet::new();
        for param in &f.params {
            if !seen.insert(param.name.name.clone()) {
                return Err("duplicate parameter".into());
            }
        }
        check_bindings(&serialized_body, &mut seen)?;
        reject_returns(&serialized_body)?;
        functions.push(obj(vec![
            ("name", expected.into()),
            ("params", arr(params)),
            (
                "return",
                ty(f.ret.as_ref().ok_or("return required")?)?.into(),
            ),
            ("body", serialized_body),
        ]));
    }
    Ok(obj(vec![
        ("schema", "laser-real-reuse-v1".into()),
        ("functions", arr(functions)),
    ]))
}
fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let result = (|| {
        if args.len() != 2 {
            return Err("usage: reuse-bridge CODEC SOURCE".into());
        }
        extract(
            &std::fs::read_to_string(&args[0]).map_err(|e| e.to_string())?,
            &std::fs::read_to_string(&args[1]).map_err(|e| e.to_string())?,
        )
    })();
    match result {
        Ok(ir) => println!("{}", ir.to_string_compact()),
        Err(e) => {
            eprintln!("unsupported extraction: {e}");
            std::process::exit(2);
        }
    }
}
