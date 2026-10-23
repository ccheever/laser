//! @ref LLP 0002.000#62-baselines-edits-and-measurements — the larger claim
//! package retains source control flow, absolute cursors, and buffer operations.

use super::*;
use laser_core::NodeId;
use laser_sema::{DefId, Res, types::IntKind};
use std::collections::BTreeSet;

fn resolved(tables: &Tables, node: NodeId) -> R<DefId> {
    match tables.res(node) {
        Some(Res::Def(def)) => Ok(def),
        _ => Err(format!(
            "missing checked binding resolution at node {}",
            node.0
        )),
    }
}

struct Complete<'a> {
    tables: &'a Tables,
    bindings: BTreeMap<DefId, String>,
    active_names: BTreeSet<String>,
    next_binding: usize,
    prefix: &'static str,
    output: Option<DefId>,
    allow_return_none: bool,
}

impl<'a> Complete<'a> {
    fn new(tables: &'a Tables, prefix: &'static str, allow_return_none: bool) -> Self {
        Self {
            tables,
            bindings: BTreeMap::new(),
            active_names: BTreeSet::new(),
            next_binding: 0,
            prefix,
            output: None,
            allow_return_none,
        }
    }

    fn ty(&self, ty: &Ty) -> R<String> {
        match ty {
            Ty::Int(kind)
                if matches!(
                    kind,
                    IntKind::I53 | IntKind::I64 | IntKind::U8 | IntKind::Size
                ) =>
            {
                Ok(kind.name().into())
            }
            Ty::Bool => Ok("bool".into()),
            Ty::Unit => Ok("()".into()),
            Ty::Never => Ok("never".into()),
            Ty::View {
                mutable: false,
                elem,
            } => Ok(format!("[]{}", self.ty(elem)?)),
            Ty::Adt { def, args } => {
                let name = &self.tables.def(*def).name;
                require(
                    matches!(name.as_str(), "List" | "Value"),
                    "unsupported nominal type",
                )?;
                if args.is_empty() {
                    Ok(name.clone())
                } else {
                    Ok(format!(
                        "{}<{}>",
                        name,
                        args.iter()
                            .map(|arg| self.ty(arg))
                            .collect::<R<Vec<_>>>()?
                            .join(",")
                    ))
                }
            }
            _ => Err(format!("unsupported complete expression type {ty:?}")),
        }
    }

    fn node_ty(&self, node: NodeId) -> R<String> {
        self.ty(self.tables.ty(node).ok_or("missing sema expression type")?)
    }

    fn bind(&mut self, name: &Ident, role: Option<&str>) -> R<(String, String, DefId)> {
        require(
            !self.active_names.contains(&name.name),
            "shadowing is unsupported in complete extraction",
        )?;
        let def = resolved(self.tables, name.id)?;
        require(
            !self.bindings.contains_key(&def),
            "binding introduced twice",
        )?;
        let normalized = match role {
            Some(role) => role.to_string(),
            None => {
                let name = format!("{}{}", self.prefix, self.next_binding);
                self.next_binding += 1;
                name
            }
        };
        let ty = self.ty(self
            .tables
            .def_types
            .get(&def)
            .ok_or("missing sema binding type")?)?;
        self.active_names.insert(name.name.clone());
        self.bindings.insert(def, normalized.clone());
        Ok((normalized, ty, def))
    }

    fn bind_pattern(&mut self, pat: &Pattern, role: Option<&str>) -> R<(String, String, DefId)> {
        match &pat.kind {
            PatternKind::Binding { name, sub: None } => self.bind(name, role),
            _ => Err("complete extraction requires a simple binding pattern".into()),
        }
    }

    fn variable(&self, expr: &Expr) -> R<(String, DefId)> {
        let ExprKind::Path(path) = &expr.kind else {
            return Err("expected a checked local variable".into());
        };
        // Sema records simple assignment destinations on the path, while reads
        // also copy that resolution to the enclosing expression.
        let def = resolved(self.tables, expr.id).or_else(|_| resolved(self.tables, path.id))?;
        Ok((
            self.bindings
                .get(&def)
                .ok_or("unbound or out-of-scope selected variable")?
                .clone(),
            def,
        ))
    }

    fn expr(&mut self, expr: &Expr) -> R<Json> {
        let mut node = object(vec![
            ("type", self.node_ty(expr.id)?.into()),
            ("span", span(expr.span)),
        ]);
        match &expr.kind {
            ExprKind::Lit(Lit::Int(value)) => {
                node.set("kind", "int");
                node.set("value", value.to_string());
            }
            ExprKind::Lit(Lit::Bool(value)) => {
                node.set("kind", "bool");
                node.set("value", *value);
            }
            ExprKind::Path(_) => {
                let (binding, _) = self.variable(expr)?;
                node.set("kind", "var");
                node.set("binding", binding);
            }
            ExprKind::Binary { op, lhs, rhs } => {
                require(
                    !matches!(op, BinOp::Div | BinOp::Rem),
                    "division/remainder unsupported in complete extraction",
                )?;
                node.set("kind", "binary");
                node.set("op", op.symbol());
                node.set("left", self.expr(lhs)?);
                node.set("right", self.expr(rhs)?);
            }
            ExprKind::Unary { op, expr: value } => {
                if let (UnOp::Neg, ExprKind::Lit(Lit::Int(raw))) = (op, &value.kind) {
                    // Pilot checks the signed literal directly: evaluating the
                    // positive magnitude first would falsely reject i64::MIN.
                    node.set("kind", "int");
                    node.set("value", format!("-{raw}"));
                    node.set("source_form", "negative_literal");
                } else {
                    node.set("kind", "unary");
                    node.set(
                        "op",
                        match op {
                            UnOp::Neg => "-",
                            UnOp::Not => "!",
                        },
                    );
                    node.set("value", self.expr(value)?);
                }
            }
            ExprKind::Cast { expr: value, ty } => {
                let target = type_name(ty)?;
                require(
                    matches!(target.as_str(), "i53" | "i64" | "u8" | "size"),
                    "unsupported complete cast target",
                )?;
                node.set("kind", "cast");
                node.set("to", target);
                node.set("value", self.expr(value)?);
            }
            ExprKind::If {
                cond,
                then,
                else_: Some(other),
            } => {
                node.set("kind", "if");
                node.set("condition", self.expr(cond)?);
                node.set("then", self.expr(one_expression(then)?)?);
                node.set("else", self.expr(one_expression(block(other)?)?)?);
            }
            ExprKind::Index { base, index } => {
                require(
                    matches!(self.node_ty(base.id)?.as_str(), "[]u8" | "List<u8>"),
                    "only byte-buffer indexing is supported",
                )?;
                self.variable(base)?;
                node.set("kind", "index");
                node.set("buffer", self.expr(base)?);
                node.set("index", self.expr(index)?);
            }
            ExprKind::MethodCall {
                receiver,
                method,
                turbofish,
                args,
            } if method.name == "len" && turbofish.is_empty() && args.is_empty() => {
                self.variable(receiver)?;
                let receiver_type = self.node_ty(receiver.id)?;
                require(
                    matches!(receiver_type.as_str(), "[]u8" | "List<u8>" | "List<Value>"),
                    "unsupported length receiver",
                )?;
                let method = self
                    .tables
                    .methods
                    .get(&expr.id)
                    .ok_or("missing checked len method")?;
                let expected = if receiver_type == "[]u8" {
                    "view.len"
                } else {
                    "list.len"
                };
                require(
                    self.tables.def(method.fn_def).builtin.as_deref() == Some(expected),
                    "length call did not resolve to the expected buffer primitive",
                )?;
                node.set("kind", "len");
                node.set("buffer", self.expr(receiver)?);
            }
            ExprKind::Call { callee, args } if is_name(callee, "Value.Int") && args.len() == 1 => {
                let def = resolved(self.tables, callee.id)?;
                require(
                    self.tables.def(def).kind == laser_sema::DefKind::Variant
                        && self.tables.def(def).name == "Int",
                    "selected constructor resolution changed",
                )?;
                node.set("kind", "value_int");
                node.set("value", self.expr(&args[0])?);
            }
            _ => {
                return Err(format!(
                    "unsupported complete expression at byte {}",
                    expr.span.start
                ));
            }
        }
        Ok(node)
    }

    fn scoped_block(&mut self, body: &Block) -> R<Vec<Json>> {
        let bindings = self.bindings.clone();
        let names = self.active_names.clone();
        let result = self.statements(body);
        self.bindings = bindings;
        self.active_names = names;
        result
    }

    fn statements(&mut self, body: &Block) -> R<Vec<Json>> {
        body.stmts.iter().map(|stmt| self.stmt(stmt)).collect()
    }

    fn stmt(&mut self, stmt: &Stmt) -> R<Json> {
        let mut node = object(vec![("span", span(stmt.span))]);
        match &stmt.kind {
            StmtKind::Let {
                mutable, pat, init, ..
            } => {
                let value = self.expr(init)?;
                let (binding, ty, _) = self.bind_pattern(pat, None)?;
                require(
                    !ty.starts_with('[') && !ty.starts_with("List<"),
                    "buffer aliases are unsupported",
                )?;
                node.set("kind", "let");
                node.set("binding", binding);
                node.set("type", ty);
                node.set("mutable", *mutable);
                node.set("value", value);
            }
            StmtKind::Assign { target, op, value } => {
                let (binding, def) = self.variable(target)?;
                require(
                    self.tables.def(def).mutable,
                    "assignment to immutable selected binding",
                )?;
                require(
                    op.is_none_or(|op| !matches!(op, BinOp::Div | BinOp::Rem)),
                    "unsupported compound assignment operator",
                )?;
                node.set("kind", "assign");
                node.set("binding", binding);
                node.set("type", self.node_ty(target.id)?);
                node.set("op", op.map_or(Json::Null, |op| op.symbol().into()));
                node.set("value", self.expr(value)?);
            }
            StmtKind::Expr(expr) => match &expr.kind {
                ExprKind::If { cond, then, else_ } => {
                    node.set("kind", "if");
                    node.set("condition", self.expr(cond)?);
                    node.set("then", array(self.scoped_block(then)?));
                    node.set(
                        "else",
                        match else_ {
                            Some(other) => array(self.scoped_block(block(other)?)?),
                            None => array(vec![]),
                        },
                    );
                }
                ExprKind::For {
                    label: None,
                    pat,
                    iter,
                    body,
                } => {
                    let ExprKind::Range { lo, hi, inclusive } = &iter.kind else {
                        return Err("selected for loop requires a numeric range".into());
                    };
                    let start = self.expr(lo)?;
                    let end = self.expr(hi)?;
                    let bindings = self.bindings.clone();
                    let names = self.active_names.clone();
                    let (binding, ty, _) = self.bind_pattern(pat, None)?;
                    require(
                        matches!(ty.as_str(), "i53" | "i64" | "u8" | "size"),
                        "unsupported range binder type",
                    )?;
                    let body_ir = self.scoped_block(body)?;
                    self.bindings = bindings;
                    self.active_names = names;
                    node.set("kind", "for");
                    node.set("binding", binding);
                    node.set("type", ty);
                    node.set("start", start);
                    node.set("end", end);
                    node.set("inclusive", *inclusive);
                    node.set("body", array(body_ir));
                }
                ExprKind::Return(_) => {
                    require(
                        self.allow_return_none,
                        "return None is unavailable in encoder",
                    )?;
                    return_none(expr)?;
                    node.set("kind", "return_none");
                }
                ExprKind::MethodCall {
                    receiver,
                    method,
                    turbofish,
                    args,
                } if method.name == "push" && turbofish.is_empty() && args.len() == 1 => {
                    let (_, def) = self.variable(receiver)?;
                    require(
                        Some(def) == self.output,
                        "only the selected output may be pushed",
                    )?;
                    let method = self
                        .tables
                        .methods
                        .get(&expr.id)
                        .ok_or("missing checked push method")?;
                    require(
                        self.tables.def(method.fn_def).builtin.as_deref() == Some("list.push"),
                        "push call did not resolve to list.push",
                    )?;
                    node.set("kind", "push");
                    node.set("buffer", self.expr(receiver)?);
                    node.set("value", self.expr(&args[0])?);
                }
                _ => {
                    return Err(format!(
                        "unsupported complete statement expression at byte {}",
                        expr.span.start
                    ));
                }
            },
            _ => {
                return Err(format!(
                    "unsupported complete statement at byte {}",
                    stmt.span.start
                ));
            }
        }
        Ok(node)
    }

    fn parameter(&mut self, param: &Param, role: &str) -> R<Json> {
        let (binding, ty, def) = self.bind(&param.name, Some(role))?;
        if role == "out" {
            self.output = Some(def);
        }
        Ok(object(vec![
            ("binding", binding.into()),
            ("type", ty.into()),
            (
                "mode",
                match param.mode {
                    ParamMode::Default => "default",
                    ParamMode::Inout => "inout",
                    _ => return Err("unsupported parameter mode".into()),
                }
                .into(),
            ),
        ]))
    }
}

fn encode(item: &Item, tables: &Tables) -> R<Json> {
    let function = validate_function(
        item,
        &[
            ("[]Value", ParamMode::Default),
            ("List<u8>", ParamMode::Inout),
        ],
        None,
    )?;
    let input = &function.params[0].name.name;
    let (value, iter, outer) = for_loop(one_expression(function_body(function)?)?)?;
    require(is_name(iter, input), "encoder outer iteration changed")?;
    let (scrutinee, arms) = match_arms(one_expression(outer)?)?;
    require(
        is_name(scrutinee, value) && arms.len() == 4,
        "encoder dispatch changed",
    )?;
    variant(&arms[0].pat, "Value.Null", 0)?;
    variant(&arms[1].pat, "Value.Bool", 1)?;
    variant(&arms[2].pat, "Value.Int", 1)?;
    variant(&arms[3].pat, "Value.String", 1)?;
    let PatternKind::TupleStruct { fields, .. } = &arms[2].pat.kind else {
        return Err("expected integer payload binding".into());
    };
    let mut ex = Complete::new(tables, "e", false);
    let parameters = array(vec![
        ex.parameter(&function.params[0], "values")?,
        ex.parameter(&function.params[1], "out")?,
    ]);
    let (_, ty, _) = ex.bind_pattern(&fields[0], Some("n"))?;
    require(ty == "i64", "integer branch payload type changed")?;
    let body = block(&arms[2].body)?;
    let body_ir = ex.statements(body)?;
    Ok(object(vec![
        ("parameters", parameters),
        (
            "entry",
            object(vec![
                ("integer", "n".into()),
                ("output", "out".into()),
                ("input", "values".into()),
                ("selected_variant", "Value.Int".into()),
                (
                    "outer_iteration",
                    "for value in values; one selected element with payload n".into(),
                ),
            ]),
        ),
        ("body", array(body_ir)),
        ("selected_span", span(body.span)),
    ]))
}

fn decode(item: &Item, tables: &Tables) -> R<Json> {
    let function = validate_function(
        item,
        &[("[]u8", ParamMode::Default)],
        Some("Option<List<Value>>"),
    )?;
    let outer = function_body(function)?;
    require(
        outer.stmts.len() == 4,
        "decoder envelope statement count changed",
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
        _ => return Err("expected canonical decoder while envelope".into()),
    };
    require(
        while_body.stmts.len() == 3,
        "decoder dispatch statement count changed",
    )?;
    let (tag_name, tag_read) = let_binding(&while_body.stmts[0], false, None)?;
    let advance = add_assign(&while_body.stmts[1], offset)?;
    let (tag_expr, arms) = match_arms(expression(&while_body.stmts[2])?)?;
    require(
        is_name(tag_expr, tag_name) && arms.len() == 5,
        "decoder tag dispatch changed",
    )?;
    for (arm, expected) in arms[..4].iter().zip(0..4u128) {
        require(
            matches!(arm.pat.kind, PatternKind::Lit(Lit::Int(value)) if value == expected),
            "decoder tag selector changed",
        )?;
    }
    require(
        matches!(arms[4].pat.kind, PatternKind::Wild),
        "decoder fallback changed",
    )?;
    return_none(&arms[4].body)?;
    let tail = call(expression(&outer.stmts[3])?, "Some", 1)?;
    require(is_name(&tail[0], values), "decoder completion changed")?;
    require(
        literal(offset_init)? == 0 && literal(advance)? == 1,
        "decoder initial cursor/tag advance changed",
    )?;
    let ExprKind::Binary {
        op: BinOp::Lt,
        lhs,
        rhs,
    } = &condition.kind
    else {
        return Err("decoder while condition changed".into());
    };
    require(is_name(lhs, offset), "decoder while cursor changed")?;
    let input = &function.params[0].name.name;
    match &rhs.kind {
        ExprKind::MethodCall {
            receiver,
            method,
            turbofish,
            args,
        } => require(
            is_name(receiver, input)
                && method.name == "len"
                && turbofish.is_empty()
                && args.is_empty(),
            "decoder while length changed",
        )?,
        _ => return Err("decoder while length changed".into()),
    }
    match &tag_read.kind {
        ExprKind::Index { base, index } => require(
            is_name(base, input) && is_name(index, offset),
            "decoder tag read changed",
        )?,
        _ => return Err("decoder tag read changed".into()),
    }
    let mut ex = Complete::new(tables, "d", true);
    let parameters = array(vec![ex.parameter(&function.params[0], "input")?]);
    let StmtKind::Let {
        pat: values_pat, ..
    } = &outer.stmts[0].kind
    else {
        unreachable!()
    };
    let (value_binding, value_type, value_def) = ex.bind_pattern(values_pat, Some("values"))?;
    ex.output = Some(value_def);
    let empty = object(vec![
        ("kind", "empty_list".into()),
        ("type", value_type.clone().into()),
        ("span", span(values_init.span)),
    ]);
    let initial_values = object(vec![
        ("kind", "let".into()),
        ("span", span(outer.stmts[0].span)),
        ("binding", value_binding.into()),
        ("type", value_type.into()),
        ("mutable", true.into()),
        ("value", empty),
    ]);
    let init_expr = ex.expr(offset_init)?;
    let StmtKind::Let {
        pat: offset_pat, ..
    } = &outer.stmts[1].kind
    else {
        unreachable!()
    };
    let (offset_binding, offset_type, _) = ex.bind_pattern(offset_pat, Some("offset"))?;
    let initial_offset = object(vec![
        ("kind", "let".into()),
        ("span", span(outer.stmts[1].span)),
        ("binding", offset_binding.into()),
        ("type", offset_type.into()),
        ("mutable", true.into()),
        ("value", init_expr),
    ]);
    let condition_ir = ex.expr(condition)?;
    let tag_ir = ex.expr(tag_read)?;
    let StmtKind::Let { pat: tag_pat, .. } = &while_body.stmts[0].kind else {
        unreachable!()
    };
    let (tag_binding, tag_type, _) = ex.bind_pattern(tag_pat, Some("tag"))?;
    let tag_stmt = object(vec![
        ("kind", "let".into()),
        ("span", span(while_body.stmts[0].span)),
        ("binding", tag_binding.into()),
        ("type", tag_type.into()),
        ("mutable", false.into()),
        ("value", tag_ir),
    ]);
    let advance_stmt = ex.stmt(&while_body.stmts[1])?;
    let body = block(&arms[2].body)?;
    let body_ir = ex.statements(body)?;
    Ok(object(vec![
        ("parameters", parameters),
        ("entry", object(vec![
            ("input", "input".into()), ("output", "values".into()), ("cursor", "offset".into()), ("tag", "tag".into()),
            ("selected_tag", 2u32.into()),
            ("cursor_position", "after tag advance; absolute in input".into()),
            ("relation", "1 <= offset <= input.len(); input[offset - 1] == 2; values is the prior output prefix".into()),
        ])),
        ("envelope", object(vec![
            ("initial", array(vec![initial_values, initial_offset])),
            ("condition", condition_ir),
            ("dispatch_prefix", array(vec![tag_stmt, advance_stmt])),
            ("completion", "Some(values)".into()),
        ])),
        ("body", array(body_ir)),
        ("selected_span", span(body.span)),
    ]))
}

fn checked_source(source: &str) -> R<(File, Tables)> {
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
        "only Value, encode, decode are supported; extra declarations could shadow primitives",
    )?;
    let item = &file.items[0];
    validate_attrs(item, true)?;
    let ItemKind::Enum(value) = &item.kind else {
        return Err("expected Value enum first".into());
    };
    require(
        item.is_pub
            && value.name.name == "Value"
            && value.generics.is_empty()
            && value.variants.len() == 4,
        "Value enum changed",
    )?;
    for (variant, (name, expected)) in value.variants.iter().zip([
        ("Null", None),
        ("Bool", Some("bool")),
        ("Int", Some("i64")),
        ("String", Some("string")),
    ]) {
        require(variant.name.name == name, "Value variants changed")?;
        match (&variant.payload, expected) {
            (VariantPayload::Unit, None) => {}
            (VariantPayload::Tuple(types), Some(expected)) if types.len() == 1 => require(
                type_name(&types[0])? == expected,
                "Value payload type changed",
            )?,
            _ => return Err("Value payload shape changed".into()),
        }
    }
    require(
        file.items[1].name().is_some_and(|n| n.name == "encode")
            && file.items[2].name().is_some_and(|n| n.name == "decode"),
        "expected unique encode/decode functions",
    )?;
    let tables = laser_sema::check_package(std::slice::from_ref(&file), &mut diagnostics);
    require(
        !diagnostics.has_errors(),
        &format!("semantic diagnostics: {:?}", diagnostics.items),
    )?;
    Ok((file, tables))
}

pub(super) fn extract(path: &str, source: &str) -> R<Json> {
    let (file, tables) = checked_source(source)?;
    let mut ranges = Json::object();
    for kind in [IntKind::I53, IntKind::I64, IntKind::U8, IntKind::Size] {
        let (low, high) = kind.range();
        ranges.set(
            kind.name(),
            object(vec![
                ("minimum", low.to_string().into()),
                ("maximum", high.to_string().into()),
            ]),
        );
    }
    Ok(object(vec![
        ("schema", "laser-codec-integer-complete-ir-v1".into()),
        ("source", object(vec![("path", path.into()), ("bytes", source.len().into()), ("hash_bound_externally", true.into())])),
        ("integer_ranges", ranges),
        ("encode", encode(&file.items[1], &tables).map_err(|e| format!("complete encode: {e}"))?),
        ("decode", decode(&file.items[2], &tables).map_err(|e| format!("complete decode: {e}"))?),
        ("scope", array([
            "All selected Value.Int encoder and tag-2 decoder branch statements, including guards, checked intermediates, absolute indices, cursor writes, early None, and output pushes are represented in source order",
            "Decoder entry is one whole-function while iteration after its validated tag read/advance, with arbitrary prior values and absolute cursor; outer traversal and other arm bodies are not translated",
            "Input storage is valid and disjoint from exclusively writable output; consumer must state host admission and fatal HostAbort outcomes explicitly; no general heap or whole heterogeneous decoder theorem",
        ].map(string).to_vec())),
        ("trust", array([
            "Trusted source translation, not a proved compiler correspondence: laser-syntax, laser-sema, this bridge, Python SHA256 binding, and primitive interpretation remain trusted",
            "Expression and statement spans identify exact source syntax; normalized bindings use checked sema DefIds and lexical scope; unsupported forms fail extraction",
            "Every arithmetic/cast/shift intermediate requires actual typed Pilot checks, and every absolute read requires bounds checks before observation",
        ].map(string).to_vec())),
    ]))
}

#[cfg(test)]
mod tests;
