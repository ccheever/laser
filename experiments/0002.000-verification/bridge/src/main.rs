//! @ref LLP 0002.000#62-baselines-edits-and-measurements — retain actual source terms
//! and checked intermediates; extraction remains an explicit trust boundary.

use laser_core::{FileId, Json, Span, diag::Diagnostics};
use laser_sema::{Tables, Ty};
use laser_syntax::ast::*;
use std::{collections::BTreeMap, io::Read};

mod complete;

type R<T> = Result<T, String>;

fn require(ok: bool, message: &str) -> R<()> {
    if ok { Ok(()) } else { Err(message.to_string()) }
}
fn object(entries: Vec<(&str, Json)>) -> Json {
    let mut value = Json::object();
    for (key, entry) in entries {
        value.set(key, entry);
    }
    value
}
fn array(entries: Vec<Json>) -> Json {
    Json::Array(entries)
}
fn string(value: &str) -> Json {
    Json::from(value)
}
fn span(value: Span) -> Json {
    array(vec![value.start.into(), value.end.into()])
}
fn path_name(path: &Path) -> R<String> {
    require(
        path.segments.iter().all(|s| s.args.is_empty()),
        "generic expression paths unsupported",
    )?;
    Ok(path
        .segments
        .iter()
        .map(|s| s.name.name.as_str())
        .collect::<Vec<_>>()
        .join("."))
}
fn expr_name(expr: &Expr) -> R<String> {
    match &expr.kind {
        ExprKind::Path(path) => path_name(path),
        ExprKind::Field { base, name } => Ok(format!("{}.{}", expr_name(base)?, name.name)),
        _ => Err("expected a plain name".into()),
    }
}
fn is_name(expr: &Expr, name: &str) -> bool {
    expr_name(expr).is_ok_and(|p| p == name)
}
fn binding(pattern: &Pattern) -> R<&str> {
    match &pattern.kind {
        PatternKind::Binding { name, sub: None } => Ok(&name.name),
        _ => Err("expected a single unqualified binding".into()),
    }
}
fn variant<'a>(pattern: &'a Pattern, expected: &str, fields: usize) -> R<Vec<&'a str>> {
    match &pattern.kind {
        PatternKind::Path(path) if fields == 0 => {
            require(path_name(path)? == expected, "unexpected enum arm pattern")?;
            Ok(vec![])
        }
        PatternKind::TupleStruct { path, fields: pats } => {
            require(
                path_name(path)? == expected && pats.len() == fields,
                "unexpected enum arm pattern",
            )?;
            pats.iter().map(binding).collect()
        }
        _ => Err("unexpected enum arm pattern".into()),
    }
}
fn type_name(ty: &Type) -> R<String> {
    match &ty.kind {
        TypeKind::Path(path) => {
            let mut parts = vec![];
            for part in &path.segments {
                let mut name = part.name.name.clone();
                if !part.args.is_empty() {
                    name.push('<');
                    name.push_str(
                        &part
                            .args
                            .iter()
                            .map(type_name)
                            .collect::<R<Vec<_>>>()?
                            .join(","),
                    );
                    name.push('>');
                }
                parts.push(name);
            }
            Ok(parts.join("."))
        }
        TypeKind::View {
            mutable: false,
            elem,
        } => Ok(format!("[]{}", type_name(elem)?)),
        TypeKind::Tuple(types) if types.is_empty() => Ok("()".into()),
        _ => Err("unsupported runtime type syntax".into()),
    }
}
fn block(expr: &Expr) -> R<&Block> {
    match &expr.kind {
        ExprKind::Block(body) => Ok(body),
        _ => Err("expected block".into()),
    }
}
fn expression(stmt: &Stmt) -> R<&Expr> {
    match &stmt.kind {
        StmtKind::Expr(expr) => Ok(expr),
        _ => Err("expected expression statement".into()),
    }
}
fn one_expression(body: &Block) -> R<&Expr> {
    require(
        body.stmts.len() == 1,
        "extra/missing statement in expression block",
    )?;
    expression(&body.stmts[0])
}
fn let_binding<'a>(
    stmt: &'a Stmt,
    mutable: bool,
    annotation: Option<&str>,
) -> R<(&'a str, &'a Expr)> {
    match &stmt.kind {
        StmtKind::Let {
            mutable: actual,
            pat,
            ty,
            init,
        } => {
            require(*actual == mutable, "unexpected binding mutability")?;
            require(
                ty.as_ref().map(type_name).transpose()?.as_deref() == annotation,
                "unexpected binding type annotation",
            )?;
            Ok((binding(pat)?, init))
        }
        _ => Err("expected let binding".into()),
    }
}
fn literal(expr: &Expr) -> R<u32> {
    match &expr.kind {
        ExprKind::Lit(Lit::Int(value)) => u32::try_from(*value)
            .map_err(|_| "literal outside bridge's u32 literal fragment".into()),
        _ => Err("expected integer literal".into()),
    }
}
fn push<'a>(expr: &'a Expr, receiver_name: &str) -> R<&'a Expr> {
    match &expr.kind {
        ExprKind::MethodCall {
            receiver,
            method,
            turbofish,
            args,
        } => {
            require(
                is_name(receiver, receiver_name)
                    && method.name == "push"
                    && turbofish.is_empty()
                    && args.len() == 1,
                "expected one ordinary push to the selected output",
            )?;
            Ok(&args[0])
        }
        _ => Err("expected push statement".into()),
    }
}
fn call<'a>(expr: &'a Expr, expected: &str, count: usize) -> R<&'a [Expr]> {
    match &expr.kind {
        ExprKind::Call { callee, args } if is_name(callee, expected) && args.len() == count => {
            Ok(args)
        }
        _ => Err(format!("expected {expected} call with {count} arguments")),
    }
}
fn for_loop(expr: &Expr) -> R<(&str, &Expr, &Block)> {
    match &expr.kind {
        ExprKind::For {
            label: None,
            pat,
            iter,
            body,
        } => Ok((binding(pat)?, iter, body)),
        _ => Err("expected unlabeled for loop".into()),
    }
}
fn match_arms(expr: &Expr) -> R<(&Expr, &[Arm])> {
    match &expr.kind {
        ExprKind::Match { scrutinee, arms } => {
            require(
                arms.iter().all(|arm| arm.guard.is_none()),
                "match guards unsupported",
            )?;
            Ok((scrutinee, arms))
        }
        _ => Err("expected match".into()),
    }
}
fn add_assign<'a>(stmt: &'a Stmt, target_name: &str) -> R<&'a Expr> {
    match &stmt.kind {
        StmtKind::Assign {
            target,
            op: Some(BinOp::Add),
            value,
        } if is_name(target, target_name) => Ok(value),
        _ => Err("expected selected cursor += expression".into()),
    }
}
fn empty_call(expr: &Expr, name: &str) -> R<()> {
    if call(expr, name, 0).is_ok() {
        return Ok(());
    }
    match &expr.kind {
        ExprKind::MethodCall {
            receiver,
            method,
            turbofish,
            args,
        } => require(
            format!("{}.{}", expr_name(receiver)?, method.name) == name
                && turbofish.is_empty()
                && args.is_empty(),
            "expected empty constructor",
        ),
        _ => Err("expected empty constructor".into()),
    }
}
fn return_none(expr: &Expr) -> R<()> {
    match &expr.kind {
        ExprKind::Return(Some(value)) => require(is_name(value, "None"), "expected return None"),
        _ => Err("expected return None".into()),
    }
}

fn validate_payload_reads(expr: &Json) -> R<()> {
    let parts = expr.as_array().ok_or("expected selected expression tree")?;
    if parts.first().and_then(Json::as_str) == Some("index") {
        let canonical = array(vec![
            string("index"),
            array(vec![string("var"), string("input")]),
            array(vec![string("var"), string("offset")]),
        ]);
        return require(
            expr == &canonical,
            "selected decoder numeric reads require exactly input[offset]",
        );
    }
    if parts.first().and_then(Json::as_str) == Some("var") {
        require(
            !matches!(
                parts.get(1).and_then(Json::as_str),
                Some("input" | "offset")
            ),
            "selected decoder numeric expressions cannot observe input/offset outside input[offset]",
        )?;
    }
    for operand in parts.iter().skip(1) {
        if matches!(operand, Json::Array(_)) {
            validate_payload_reads(operand)?;
        }
    }
    Ok(())
}

struct Extractor<'a> {
    tables: &'a Tables,
    names: BTreeMap<String, String>,
    nodes: Vec<Json>,
}
impl<'a> Extractor<'a> {
    fn new(tables: &'a Tables) -> Self {
        Self {
            tables,
            names: BTreeMap::new(),
            nodes: vec![],
        }
    }
    fn bind(&mut self, source: &str, normalized: &str) -> R<()> {
        require(
            !self.names.contains_key(source),
            "shadowing/duplicate selected bindings unsupported",
        )?;
        self.names.insert(source.into(), normalized.into());
        Ok(())
    }
    fn unbind(&mut self, source: &str) {
        self.names.remove(source);
    }
    fn ty(&self, expr: &Expr) -> R<String> {
        match self.tables.ty(expr.id) {
            Some(Ty::Int(kind)) => Ok(kind.name().into()),
            Some(Ty::Bool) => Ok("bool".into()),
            Some(Ty::View { .. }) => Ok("[]u8".into()),
            other => Err(format!("non-numeric selected expression type: {other:?}")),
        }
    }
    fn expr(&mut self, expr: &Expr, role: &str) -> R<Json> {
        let ir = self.expr_at(expr, role, vec![])?;
        // The proof term rebases the payload cursor. Absolute cursor observations
        // have no faithful interpretation in that deliberately smaller model.
        if matches!(role, "decode.high" | "decode.init" | "decode.step") {
            validate_payload_reads(&ir)?;
        }
        Ok(ir)
    }
    fn child(&mut self, expr: &Expr, role: &str, path: &[usize], index: usize) -> R<Json> {
        let mut child = path.to_vec();
        child.push(index);
        self.expr_at(expr, role, child)
    }
    fn expr_at(&mut self, expr: &Expr, role: &str, path: Vec<usize>) -> R<Json> {
        let ty = self.ty(expr)?;
        self.nodes.push(object(vec![
            ("role", role.into()),
            ("path", array(path.iter().map(|i| (*i).into()).collect())),
            ("ast_node_id", expr.id.0.into()),
            ("type", ty.into()),
            ("span", span(expr.span)),
        ]));
        match &expr.kind {
            ExprKind::Lit(Lit::Int(_)) => Ok(array(vec![string("int"), literal(expr)?.into()])),
            ExprKind::Path(path_expr) => {
                let source_name = path_name(path_expr)?;
                let normalized = self
                    .names
                    .get(&source_name)
                    .ok_or_else(|| format!("unbound selected name {source_name}"))?;
                Ok(array(vec![string("var"), normalized.as_str().into()]))
            }
            ExprKind::Binary { op, lhs, rhs }
                if matches!(
                    op,
                    BinOp::Add
                        | BinOp::Sub
                        | BinOp::Mul
                        | BinOp::Shr
                        | BinOp::BitAnd
                        | BinOp::BitXor
                        | BinOp::Eq
                        | BinOp::Ne
                        | BinOp::Lt
                        | BinOp::Le
                        | BinOp::Gt
                        | BinOp::Ge
                ) =>
            {
                Ok(array(vec![
                    string("binary"),
                    op.symbol().into(),
                    self.child(lhs, role, &path, 2)?,
                    self.child(rhs, role, &path, 3)?,
                ]))
            }
            ExprKind::Cast { expr: inner, ty } => {
                let dest = type_name(ty)?;
                require(
                    matches!(dest.as_str(), "i64" | "u8"),
                    "unsupported selected cast target",
                )?;
                Ok(array(vec![
                    string("cast"),
                    dest.into(),
                    self.child(inner, role, &path, 2)?,
                ]))
            }
            ExprKind::If {
                cond,
                then,
                else_: Some(other),
            } => Ok(array(vec![
                string("if"),
                self.child(cond, role, &path, 1)?,
                self.child(one_expression(then)?, role, &path, 2)?,
                self.child(one_expression(block(other)?)?, role, &path, 3)?,
            ])),
            ExprKind::Index { base, index } => {
                let base_name = expr_name(base)?;
                require(
                    self.names.get(&base_name).map(String::as_str) == Some("input"),
                    "only input indexing is supported",
                )?;
                Ok(array(vec![
                    string("index"),
                    self.child(base, role, &path, 1)?,
                    self.child(index, role, &path, 2)?,
                ]))
            }
            ExprKind::MethodCall {
                receiver,
                method,
                turbofish,
                args,
            } => {
                let receiver_name = expr_name(receiver)?;
                require(
                    self.names.get(&receiver_name).map(String::as_str) == Some("input")
                        && method.name == "len"
                        && args.is_empty()
                        && turbofish.is_empty(),
                    "effectful/unknown selected method call unsupported",
                )?;
                Ok(array(vec![
                    string("len"),
                    self.child(receiver, role, &path, 1)?,
                ]))
            }
            _ => Err(format!(
                "unsupported selected expression at byte {}",
                expr.span.start
            )),
        }
    }
    fn range(&mut self, iter: &Expr, role: &str) -> R<Json> {
        match &iter.kind {
            ExprKind::Range { lo, hi, inclusive } => Ok(object(vec![
                ("start", literal(lo)?.into()),
                ("end", literal(hi)?.into()),
                ("inclusive", (*inclusive).into()),
                ("var", "i".into()),
                ("bound_type", self.ty(lo)?.into()),
                ("start_expr", self.expr(lo, &format!("{role}.start"))?),
                ("end_expr", self.expr(hi, &format!("{role}.end"))?),
            ])),
            _ => Err("selected loop requires literal bounded range".into()),
        }
    }
}

fn validate_attrs(item: &Item, enum_item: bool) -> R<()> {
    for attr in &item.attrs {
        match attr.name.name.as_str() {
            "id" => require(
                matches!(attr.args.as_slice(), [AttrArg::Str(_, _)]),
                "malformed id attribute",
            )?,
            "derive" if enum_item => {
                let names = attr
                    .args
                    .iter()
                    .map(|arg| match arg {
                        AttrArg::Ident(i) => Ok(i.name.as_str()),
                        _ => Err("unsupported derive argument".to_string()),
                    })
                    .collect::<R<Vec<_>>>()?;
                require(names == ["Eq", "Ord", "Clone"], "unexpected enum derives")?;
            }
            _ => return Err("unsupported attribute may alter runtime meaning".into()),
        }
    }
    Ok(())
}
fn validate_function<'a>(
    item: &'a Item,
    types: &[(&str, ParamMode)],
    ret: Option<&str>,
) -> R<&'a FnDecl> {
    validate_attrs(item, false)?;
    let ItemKind::Fn(function) = &item.kind else {
        return Err("expected function".into());
    };
    require(
        item.is_pub
            && !function.is_async
            && function.generics.is_empty()
            && function.self_param.is_none()
            && function.uses.is_empty()
            && function.requires.is_empty()
            && function.ensures.is_empty(),
        "unsupported function envelope",
    )?;
    require(
        function.params.len() == types.len(),
        "unexpected function parameter count",
    )?;
    for (param, (ty, mode)) in function.params.iter().zip(types) {
        require(
            param.mode == *mode && type_name(&param.ty)? == *ty && param.attrs.is_empty(),
            "unexpected function parameter type/mode",
        )?;
    }
    require(
        function.ret.as_ref().map(type_name).transpose()?.as_deref() == ret,
        "unexpected function return type",
    )?;
    let effects = function
        .effects
        .as_ref()
        .ok_or("explicit effects required")?;
    require(
        effects.plus.is_empty()
            && effects
                .effects
                .iter()
                .map(|x| x.name.as_str())
                .collect::<Vec<_>>()
                == ["alloc", "trap"],
        "unexpected declared effects",
    )?;
    Ok(function)
}
fn function_body(function: &FnDecl) -> R<&Block> {
    match &function.body {
        FnBody::Block(body) => Ok(body),
        _ => Err("function body unavailable".into()),
    }
}
fn encode(item: &Item, tables: &Tables) -> R<(Json, Vec<Json>)> {
    let f = validate_function(
        item,
        &[
            ("[]Value", ParamMode::Default),
            ("List<u8>", ParamMode::Inout),
        ],
        None,
    )?;
    let input = &f.params[0].name.name;
    let out = &f.params[1].name.name;
    let (value, iter, outer) = for_loop(one_expression(function_body(f)?)?)?;
    require(is_name(iter, input), "encoder outer iteration changed")?;
    let (scrutinee, arms) = match_arms(one_expression(outer)?)?;
    require(
        is_name(scrutinee, value) && arms.len() == 4,
        "encoder outer dispatch changed",
    )?;
    variant(&arms[0].pat, "Value.Null", 0)?;
    variant(&arms[1].pat, "Value.Bool", 1)?;
    let integer = variant(&arms[2].pat, "Value.Int", 1)?[0];
    variant(&arms[3].pat, "Value.String", 1)?;
    let body = block(&arms[2].body)?;
    require(
        body.stmts.len() == 2,
        "extra/missing statement in integer encoder branch",
    )?;
    let tag_expr = push(expression(&body.stmts[0])?, out)?;
    let tag = literal(tag_expr)?;
    let (index, iter, kernel) = for_loop(expression(&body.stmts[1])?)?;
    require(
        kernel.stmts.len() == 3,
        "extra/missing statement in encoder loop",
    )?;
    let mut ex = Extractor::new(tables);
    ex.bind(input, "values")?;
    ex.bind(out, "out")?;
    ex.bind(value, "value")?;
    ex.bind(integer, "n")?;
    let tag_ir = ex.expr(tag_expr, "encode.tag")?;
    let loop_ir = ex.range(iter, "encode.loop")?;
    ex.bind(index, "i")?;
    let (shift_name, shift_expr) = let_binding(&kernel.stmts[0], false, None)?;
    let shift = ex.expr(shift_expr, "encode.shift")?;
    require(ex.ty(shift_expr)? == "i64", "encoder shift must be i64")?;
    ex.bind(shift_name, "shift")?;
    let (byte_name, byte_expr) = let_binding(&kernel.stmts[1], false, None)?;
    let byte = ex.expr(byte_expr, "encode.byte")?;
    require(
        ex.ty(byte_expr)? == "i64",
        "encoder byte intermediate must be i64",
    )?;
    ex.bind(byte_name, "byte")?;
    let emit_expr = push(expression(&kernel.stmts[2])?, out)?;
    require(ex.ty(emit_expr)? == "u8", "encoder emission must be u8")?;
    let emit = ex.expr(emit_expr, "encode.emit")?;
    Ok((
        object(vec![
            ("tag", tag.into()),
            ("tag_expr", tag_ir),
            ("loop", loop_ir),
            ("shift", shift),
            ("byte", byte),
            ("emit", emit),
            (
                "operation_order",
                array(
                    ["tag", "loop:shift", "loop:byte", "loop:emit"]
                        .map(string)
                        .to_vec(),
                ),
            ),
            ("selected_span", span(body.span)),
            (
                "parameters",
                object(vec![
                    ("values", "[]Value".into()),
                    ("out", "inout List<u8>".into()),
                    ("n", "i64".into()),
                ]),
            ),
        ]),
        ex.nodes,
    ))
}
fn decode(item: &Item, tables: &Tables) -> R<(Json, Vec<Json>)> {
    let f = validate_function(
        item,
        &[("[]u8", ParamMode::Default)],
        Some("Option<List<Value>>"),
    )?;
    let input = &f.params[0].name.name;
    let outer = function_body(f)?;
    require(
        outer.stmts.len() == 4,
        "extra/missing statement in decoder envelope",
    )?;
    let (values, values_init) = let_binding(&outer.stmts[0], true, Some("List<Value>"))?;
    empty_call(values_init, "List.empty")?;
    let (offset, offset_init) = let_binding(&outer.stmts[1], true, Some("size"))?;
    let (condition, while_body) = match &expression(&outer.stmts[2])?.kind {
        ExprKind::While {
            label: None,
            cond,
            body,
        } => (cond.as_ref(), body),
        _ => return Err("expected decoder while loop".into()),
    };
    require(
        while_body.stmts.len() == 3,
        "extra/missing statement in decoder dispatch",
    )?;
    let (tag_name, tag_read) = let_binding(&while_body.stmts[0], false, None)?;
    let after_tag = add_assign(&while_body.stmts[1], offset)?;
    let (tag_expr, arms) = match_arms(expression(&while_body.stmts[2])?)?;
    require(
        is_name(tag_expr, tag_name) && arms.len() == 5,
        "decoder dispatch changed",
    )?;
    for (arm, expected) in arms[..4].iter().zip(0..4u128) {
        require(
            matches!(arm.pat.kind, PatternKind::Lit(Lit::Int(value)) if value == expected),
            "decoder tag arms changed",
        )?;
    }
    require(
        matches!(arms[4].pat.kind, PatternKind::Wild),
        "decoder fallback changed",
    )?;
    return_none(&arms[4].body)?;
    let tail_args = call(expression(&outer.stmts[3])?, "Some", 1)?;
    require(is_name(&tail_args[0], values), "decoder completion changed")?;
    let mut ex = Extractor::new(tables);
    ex.bind(input, "input")?;
    ex.bind(values, "values")?;
    ex.bind(offset, "offset")?;
    let condition_ir = ex.expr(condition, "decode.envelope.while")?;
    let expected_cond = array(vec![
        string("binary"),
        string("<"),
        array(vec![string("var"), string("offset")]),
        array(vec![
            string("len"),
            array(vec![string("var"), string("input")]),
        ]),
    ]);
    require(
        condition_ir == expected_cond,
        "decoder while condition changed",
    )?;
    let tag_read_ir = ex.expr(tag_read, "decode.envelope.tag_read")?;
    require(
        tag_read_ir
            == array(vec![
                string("index"),
                array(vec![string("var"), string("input")]),
                array(vec![string("var"), string("offset")]),
            ]),
        "decoder tag read changed",
    )?;
    let offset_init_ir = ex.expr(offset_init, "decode.envelope.offset_init")?;
    require(
        literal(offset_init)? == 0 && literal(after_tag)? == 1,
        "decoder initial cursor/tag advance changed",
    )?;
    let after_tag_ir = ex.expr(after_tag, "decode.envelope.offset_after_tag")?;
    let PatternKind::Lit(Lit::Int(tag_value)) = &arms[2].pat.kind else {
        return Err("expected literal selected tag".into());
    };
    let tag_value = u32::try_from(*tag_value).map_err(|_| "selected tag out of range")?;
    let body = block(&arms[2].body)?;
    require(
        body.stmts.len() == 6,
        "extra/missing statement in integer decoder branch",
    )?;
    let guard = expression(&body.stmts[0])?;
    let guard_condition = match &guard.kind {
        ExprKind::If {
            cond,
            then,
            else_: None,
        } => {
            return_none(one_expression(then)?)?;
            cond.as_ref()
        }
        _ => return Err("expected fail-closed truncation check".into()),
    };
    let required_remaining = match &guard_condition.kind {
        ExprKind::Binary {
            op: BinOp::Lt,
            lhs,
            rhs,
        } => {
            let ExprKind::Binary {
                op: BinOp::Sub,
                lhs: len,
                rhs: cursor,
            } = &lhs.kind
            else {
                return Err("truncation check shape changed".into());
            };
            require(is_name(cursor, offset), "truncation cursor changed")?;
            let len_ir = ex.expr(len, "decode.remaining_length")?;
            require(
                len_ir
                    == array(vec![
                        string("len"),
                        array(vec![string("var"), string("input")]),
                    ]),
                "truncation length changed",
            )?;
            literal(rhs)?
        }
        _ => return Err("truncation comparison changed".into()),
    };
    let check = ex.expr(guard_condition, "decode.check")?;
    let (high_name, high_expr) = let_binding(&body.stmts[1], false, None)?;
    require(ex.ty(high_expr)? == "i64", "decoder high must be i64")?;
    let high = ex.expr(high_expr, "decode.high")?;
    ex.bind(high_name, "high")?;
    let (n_name, init_expr) = let_binding(&body.stmts[2], true, Some("i64"))?;
    let init = ex.expr(init_expr, "decode.init")?;
    ex.bind(n_name, "n")?;
    let after_high_expr = add_assign(&body.stmts[3], offset)?;
    let offset_after_high = literal(after_high_expr)?;
    let offset_after_high_ir = ex.expr(after_high_expr, "decode.offset_after_high")?;
    let (index, iter, kernel) = for_loop(expression(&body.stmts[4])?)?;
    let loop_ir = ex.range(iter, "decode.loop")?;
    ex.bind(index, "i")?;
    require(
        kernel.stmts.len() == 2,
        "extra/missing statement in decoder loop",
    )?;
    let step_expr = match &kernel.stmts[0].kind {
        StmtKind::Assign {
            target,
            op: None,
            value,
        } if is_name(target, n_name) => value,
        _ => return Err("decoder accumulator assignment changed".into()),
    };
    let step = ex.expr(step_expr, "decode.step")?;
    let per_step_expr = add_assign(&kernel.stmts[1], offset)?;
    let offset_per_step = literal(per_step_expr)?;
    let per_step_ir = ex.expr(per_step_expr, "decode.offset_per_step")?;
    ex.unbind(index);
    let output = push(expression(&body.stmts[5])?, values)?;
    let payload = call(output, "Value.Int", 1)?;
    require(
        is_name(&payload[0], n_name),
        "decoder result payload changed",
    )?;
    Ok((
        object(vec![
            ("tag", tag_value.into()),
            ("required_remaining", required_remaining.into()),
            ("check", check),
            ("high", high),
            ("init", init),
            ("offset_after_high", offset_after_high.into()),
            ("loop", loop_ir),
            ("step", step),
            ("offset_per_step", offset_per_step.into()),
            ("offset_after_high_expr", offset_after_high_ir),
            ("offset_per_step_expr", per_step_ir),
            (
                "operation_order",
                array(
                    [
                        "check:return_None_if_true",
                        "high",
                        "init",
                        "offset_after_high",
                        "loop:step",
                        "loop:offset_per_step",
                        "push:Value.Int(n)",
                    ]
                    .map(string)
                    .to_vec(),
                ),
            ),
            (
                "envelope",
                object(vec![
                    ("offset_init", offset_init_ir),
                    ("while", condition_ir),
                    ("tag_read", tag_read_ir),
                    ("offset_after_tag", after_tag_ir),
                    ("completion", "Some(values)".into()),
                ]),
            ),
            ("selected_span", span(body.span)),
            (
                "parameters",
                object(vec![
                    ("input", "[]u8".into()),
                    ("offset", "size".into()),
                    ("n", "i64".into()),
                ]),
            ),
        ]),
        ex.nodes,
    ))
}

fn extract(path: &str, source: &str) -> R<Json> {
    let mut diagnostics = Diagnostics::new();
    let (file, _) = laser_syntax::parse_file(FileId(0), source, 0, &mut diagnostics);
    require(
        diagnostics.items.is_empty(),
        &format!("parser diagnostics: {:?}", diagnostics.items),
    )?;
    let profile = file.profile.as_ref().ok_or("systems profile required")?;
    require(
        profile.name.name == "profile"
            && matches!(profile.args.as_slice(), [AttrArg::Ident(i)] if i.name == "systems"),
        "unexpected source profile",
    )?;
    require(
        file.items.len() == 3,
        "only the original enum and two functions are supported; extra items may shadow primitive names",
    )?;
    let enum_item = &file.items[0];
    validate_attrs(enum_item, true)?;
    let ItemKind::Enum(value_enum) = &enum_item.kind else {
        return Err("expected Value enum first".into());
    };
    require(
        enum_item.is_pub
            && value_enum.name.name == "Value"
            && value_enum.generics.is_empty()
            && value_enum.variants.len() == 4,
        "Value enum changed",
    )?;
    for (variant, (name, expected_type)) in value_enum.variants.iter().zip([
        ("Null", None),
        ("Bool", Some("bool")),
        ("Int", Some("i64")),
        ("String", Some("string")),
    ]) {
        require(
            variant.name.name == name,
            "Value variant names/order changed",
        )?;
        match (&variant.payload, expected_type) {
            (VariantPayload::Unit, None) => {}
            (VariantPayload::Tuple(types), Some(expected)) if types.len() == 1 => require(
                type_name(&types[0])? == expected,
                "Value payload runtime type changed",
            )?,
            _ => return Err("Value payload shape changed".into()),
        }
    }
    require(
        file.items[1].name().is_some_and(|n| n.name == "encode")
            && file.items[2].name().is_some_and(|n| n.name == "decode"),
        "expected unique encode and decode declarations",
    )?;
    let tables = laser_sema::check_package(std::slice::from_ref(&file), &mut diagnostics);
    require(
        !diagnostics.has_errors(),
        &format!("semantic diagnostics: {:?}", diagnostics.items),
    )?;
    let (encode, mut nodes) =
        encode(&file.items[1], &tables).map_err(|e| format!("encode: {e}"))?;
    let (decode, decode_nodes) =
        decode(&file.items[2], &tables).map_err(|e| format!("decode: {e}"))?;
    nodes.extend(decode_nodes);
    Ok(object(vec![
        ("schema", "laser-codec-integer-ir-v1".into()),
        ("source", object(vec![("path", path.into()), ("bytes", source.len().into()), ("hash_bound_externally", true.into())])),
        ("encode", encode), ("decode", decode), ("expression_nodes", array(nodes)),
        ("scope", array([
            "G01-G04 numeric integer-payload claims only, conditional on valid buffer offsets and successful allocation",
            "Integer encode branch and decode tag-2 branch statements/order checked exhaustively; function signatures and dispatch envelopes checked",
            "Other Null/Bool/String/tag arm bodies typechecked but not translated or claimed; input-list/whole-decoder traversal not modeled",
            "No general heap, prefix frame, cursor safety, allocation failure, or truncated-input theorem (G05-G08 not run)",
        ].map(string).to_vec())),
        ("trust", array([
            "This JSON is a trusted source-to-model translation, not a proved correspondence theorem",
            "laser-syntax parser, laser-sema types, bridge validation/serialization, Python SHA256 binding, Pilot primitive model remain trusted",
            "Checked arithmetic and casts follow crates/laser-pilot/src/numbers.rs and eval/expr.rs; exact source AST expression order retained",
            "Mathematical proof interpretation must preserve every checked intermediate and typed operation, including cast and shift guards",
        ].map(string).to_vec())),
    ]))
}
fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let result = (|| {
        let complete = args.iter().any(|arg| arg == "--complete");
        let args = args
            .iter()
            .filter(|arg| *arg != "--complete")
            .collect::<Vec<_>>();
        require(
            args.len() == 1 || (args.len() == 2 && args[1] == "--stdin"),
            "usage: codec-bridge SOURCE.lsr [--stdin] [--complete]",
        )?;
        let mut source = String::new();
        if args.len() == 2 {
            std::io::stdin()
                .read_to_string(&mut source)
                .map_err(|e| e.to_string())?;
        } else {
            source = std::fs::read_to_string(&args[0]).map_err(|e| e.to_string())?;
        }
        if complete {
            complete::extract(&args[0], &source)
        } else {
            extract(&args[0], &source)
        }
    })();
    match result {
        Ok(ir) => println!("{}", ir.to_string_compact()),
        Err(error) => {
            eprintln!("unsupported extraction: {error}");
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests;
