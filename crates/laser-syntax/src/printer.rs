//! Canonical Laser spelling: two-space indentation, one blank line between
//! items, one attribute per line (`id` first), preserved doc comments, spaces
//! around binary operators, one statement per line, and trailing commas on
//! match arms. Argument lists never wrap; output has no trailing whitespace
//! and ends with a newline. Parentheses preserve precedence and record literals
//! in conditions. Ordinary comments are deliberately absent from the AST.
//! @ref LLP 0001.002#2-lexical-structure — one spelling per construct

use crate::ast::*;

pub fn print_file(file: &File) -> String {
    let mut pieces = Vec::new();
    if let Some(profile) = &file.profile {
        pieces.push(attribute(profile));
    }
    pieces.extend(file.items.iter().map(|i| item(i, 0)));
    let mut out = pieces.join("\n\n");
    out.push('\n');
    out
}

fn indent(depth: usize) -> String {
    "  ".repeat(depth)
}
fn joined<T>(xs: &[T], f: impl Fn(&T) -> String) -> String {
    xs.iter().map(f).collect::<Vec<_>>().join(", ")
}
fn mode(mode: ParamMode) -> &'static str {
    match mode {
        ParamMode::Default => "",
        ParamMode::Inout => "inout ",
        ParamMode::Own => "own ",
        ParamMode::Read => "read ",
    }
}
fn attribute(a: &Attr) -> String {
    let args = if a.args.is_empty() {
        String::new()
    } else {
        format!(
            "({})",
            joined(&a.args, |arg| match arg {
                AttrArg::Ident(i) => i.name.clone(),
                AttrArg::Str(_, s) => quoted(s),
                AttrArg::Int(_, n) => n.to_string(),
            })
        )
    };
    format!("#[{}{args}]", a.name.name)
}
fn generic_params(gs: &[GenericParam]) -> String {
    if gs.is_empty() {
        return String::new();
    }
    format!(
        "<{}>",
        joined(gs, |g| {
            let bounds = if g.bounds.is_empty() {
                String::new()
            } else {
                format!(
                    ": {}",
                    g.bounds
                        .iter()
                        .map(path_text)
                        .collect::<Vec<_>>()
                        .join(" + ")
                )
            };
            format!("{}{bounds}", g.name.name)
        })
    )
}
fn type_args(ts: &[Type]) -> String {
    if ts.is_empty() {
        String::new()
    } else {
        format!("<{}>", joined(ts, list_type_text))
    }
}
pub(crate) fn path_text(p: &Path) -> String {
    p.segments
        .iter()
        .map(|s| format!("{}{}", s.name.name, type_args(&s.args)))
        .collect::<Vec<_>>()
        .join(".")
}
fn effect_text(e: &EffectRow) -> String {
    let mut out = format!("! {{{}}}", joined(&e.effects, |i| i.name.clone()));
    for p in &e.plus {
        out.push_str(&format!(" + {}", p.name));
    }
    out
}
pub(crate) fn type_text(t: &Type) -> String {
    match &t.kind {
        TypeKind::Path(p) => path_text(p),
        TypeKind::View { mutable, elem } => format!(
            "[]{}{}",
            if *mutable { "mut " } else { "" },
            type_operand_text(elem)
        ),
        TypeKind::Array { len, elem } => format!("[{len}]{}", type_operand_text(elem)),
        TypeKind::Tuple(ts) => format!(
            "({}{})",
            joined(ts, list_type_text),
            if ts.len() == 1 { "," } else { "" }
        ),
        TypeKind::Fn {
            is_async,
            params,
            param_modes,
            ret,
            effects,
            uses,
        } => {
            let mut out = format!(
                "{}fn({})",
                if *is_async { "async " } else { "" },
                params
                    .iter()
                    .zip(param_modes)
                    .map(|(ty, m)| { format!("{}{}", mode(*m), list_type_text(ty)) })
                    .collect::<Vec<_>>()
                    .join(", ")
            );
            if let Some(t) = ret {
                out.push_str(&format!(" -> {}", return_type_text(t)));
            }
            if let Some(e) = effects {
                out.push_str(&format!(" {}", effect_text(e)));
            }
            if let Some(uses) = uses {
                out.push_str(" uses ");
                out.push_str(&if uses.is_empty() {
                    "{}".into()
                } else {
                    joined(uses, |cap| cap.name.clone())
                });
            }
            out
        }
        TypeKind::At { inner, name } => {
            let inner = if matches!(inner.kind, TypeKind::View { .. } | TypeKind::Array { .. }) {
                type_text(inner)
            } else {
                type_operand_text(inner)
            };
            format!("{inner} @{}", name.name)
        }
        TypeKind::Region { inner, region } => {
            format!("{} @{}", type_operand_text(inner), region.name)
        }
        TypeKind::Refined { inner, pred } => {
            format!(
                "{} where ({})",
                type_operand_text(inner),
                expression(pred, 0, 0)
            )
        }
        TypeKind::Newtype(t) => format!("{} as newtype", type_operand_text(t)),
    }
}
fn type_operand_text(t: &Type) -> String {
    // @ref LLP 0001.002#16-grammar-sketch — recursive types can absorb an outer suffix.
    let text = type_text(t);
    if matches!(
        t.kind,
        TypeKind::Fn { .. }
            | TypeKind::View { .. }
            | TypeKind::Array { .. }
            | TypeKind::Refined { .. }
            | TypeKind::At { .. }
    ) {
        format!("({text})")
    } else {
        text
    }
}
fn list_type_text(t: &Type) -> String {
    let text = type_text(t);
    if type_has_uses(t) {
        format!("({text})")
    } else {
        text
    }
}
fn type_has_uses(t: &Type) -> bool {
    match &t.kind {
        TypeKind::Fn { uses, .. } => uses.is_some(),
        TypeKind::View { elem, .. }
        | TypeKind::Array { elem, .. }
        | TypeKind::Newtype(elem)
        | TypeKind::At { inner: elem, .. }
        | TypeKind::Region { inner: elem, .. }
        | TypeKind::Refined { inner: elem, .. } => type_has_uses(elem),
        _ => false,
    }
}
fn return_type_text(t: &Type) -> String {
    let text = type_text(t);
    if return_type_has_effects(t) {
        format!("({text})")
    } else {
        text
    }
}
fn return_type_has_effects(t: &Type) -> bool {
    match &t.kind {
        TypeKind::Fn { effects, uses, .. } => effects.is_some() || uses.is_some(),
        TypeKind::View { elem, .. } | TypeKind::Array { elem, .. } | TypeKind::Newtype(elem) => {
            return_type_has_effects(elem)
        }
        TypeKind::Region { inner, .. }
        | TypeKind::At { inner, .. }
        | TypeKind::Refined { inner, .. } => return_type_has_effects(inner),
        _ => false,
    }
}
fn record_fields(fs: &[Field], depth: usize) -> String {
    if fs.is_empty() {
        return "{}".into();
    }
    let mut out = "{\n".to_string();
    for f in fs {
        out.push_str(&format!(
            "{}{}: {},\n",
            indent(depth + 1),
            f.name.name,
            type_text(&f.ty)
        ));
    }
    out.push_str(&format!("{}}}", indent(depth)));
    out
}
fn item(i: &Item, depth: usize) -> String {
    let pad = indent(depth);
    let mut out = String::new();
    for doc in &i.docs {
        out.push_str(&format!(
            "{pad}///{}{}\n",
            if doc.is_empty() { "" } else { " " },
            doc
        ));
    }
    for a in i
        .attrs
        .iter()
        .filter(|a| a.name.name == "id")
        .chain(i.attrs.iter().filter(|a| a.name.name != "id"))
    {
        out.push_str(&format!("{pad}{}\n", attribute(a)));
    }
    out.push_str(&pad);
    if i.is_pub {
        out.push_str("pub ");
    }
    match &i.kind {
        ItemKind::Fn(f) => {
            if f.is_async {
                out.push_str("async ");
            }
            out.push_str(&format!(
                "fn {}{}(",
                f.name.name,
                generic_params(&f.generics)
            ));
            let mut params = Vec::new();
            if let Some(s) = &f.self_param {
                params.push(format!("{}self", mode(s.mode)));
            }
            params.extend(f.params.iter().map(|p| {
                let mut out = String::new();
                for a in &p.attrs {
                    out.push_str(&format!("{} ", attribute(a)));
                }
                out.push_str(&format!(
                    "{}{}: {}",
                    mode(p.mode),
                    p.name.name,
                    type_text(&p.ty)
                ));
                out
            }));
            out.push_str(&params.join(", "));
            out.push(')');
            if let Some(t) = &f.ret {
                out.push_str(&format!(" -> {}", return_type_text(t)));
            }
            if let Some(e) = &f.effects {
                out.push_str(&format!(" {}", effect_text(e)));
            }
            if !f.uses.is_empty() {
                out.push_str(&format!(" uses {}", joined(&f.uses, |i| i.name.clone())));
            }
            for e in &f.requires {
                out.push_str(&format!(" requires {}", condition(e, depth)));
            }
            for e in &f.ensures {
                out.push_str(&format!(" ensures {}", condition(e, depth)));
            }
            match &f.body {
                FnBody::Block(b) => out.push_str(&format!(" {}", block(b, depth))),
                FnBody::Todo(_) => out.push_str(" todo"),
                FnBody::None => {}
            }
        }
        ItemKind::Type(t) => {
            if let Some(form) = t.form {
                out.push_str(match form {
                    Form::Value => "value ",
                    Form::Object => "object ",
                    Form::Frozen => "frozen ",
                });
            }
            out.push_str(&format!(
                "type {}{}",
                t.name.name,
                generic_params(&t.generics)
            ));
            match &t.def {
                TypeDef::Record(fs) => out.push_str(&format!(" = {}", record_fields(fs, depth))),
                TypeDef::Alias(t) => out.push_str(&format!(" = {}", type_text(t))),
                TypeDef::Opaque => {}
                TypeDef::Projection { source, fields } | TypeDef::Patch { source, fields } => {
                    let suffix = if matches!(t.def, TypeDef::Patch { .. }) {
                        ".patch "
                    } else {
                        "."
                    };
                    let fields = joined(fields, |f| match &f.target {
                        Some(target) => format!("{}: {}", f.name.name, target.name),
                        None => f.name.name.clone(),
                    });
                    let fields = if fields.is_empty() {
                        "{}".into()
                    } else {
                        format!("{{ {fields} }}")
                    };
                    out.push_str(&format!(" = {}{suffix}{fields}", path_text(source)));
                }
            }
        }
        ItemKind::Enum(e) => {
            out.push_str(&format!(
                "enum {}{} {{",
                e.name.name,
                generic_params(&e.generics)
            ));
            for v in &e.variants {
                out.push_str(&format!("\n{}{}", indent(depth + 1), v.name.name));
                match &v.payload {
                    VariantPayload::Unit => {}
                    VariantPayload::Tuple(ts) => {
                        out.push_str(&format!("({})", joined(ts, type_text)))
                    }
                    VariantPayload::Record(fs) => {
                        out.push_str(&format!(" {}", record_fields(fs, depth + 1)))
                    }
                }
                out.push(',');
            }
            if !e.variants.is_empty() {
                out.push_str(&format!("\n{pad}"));
            }
            out.push('}');
        }
        ItemKind::Trait(t) => {
            out.push_str(&format!(
                "trait {}{}",
                t.name.name,
                generic_params(&t.generics)
            ));
            if !t.supertraits.is_empty() {
                out.push_str(&format!(
                    ": {}",
                    t.supertraits
                        .iter()
                        .map(path_text)
                        .collect::<Vec<_>>()
                        .join(" + ")
                ));
            }
            let members = t
                .items
                .iter()
                .map(|i| match i {
                    TraitItem::Fn(i) | TraitItem::Type(i) => item(i, depth + 1),
                    TraitItem::AssocType(n) => format!("{}type {}", indent(depth + 1), n.name),
                })
                .collect::<Vec<_>>();
            out.push_str(&item_body(&members, depth));
        }
        ItemKind::Impl(i) => {
            out.push_str(&format!("impl{} ", generic_params(&i.generics)));
            if let Some(p) = &i.trait_ {
                out.push_str(&format!("{} for ", path_text(p)));
            }
            out.push_str(&type_text(&i.for_type));
            let members = i
                .items
                .iter()
                .map(|i| match i {
                    ImplItem::Fn(i) | ImplItem::Type(i) => item(i, depth + 1),
                    ImplItem::AssocType(n, t) => {
                        format!("{}type {} = {}", indent(depth + 1), n.name, type_text(t))
                    }
                })
                .collect::<Vec<_>>();
            out.push_str(&item_body(&members, depth));
        }
        ItemKind::Resource(r) => {
            out.push_str(&format!(
                "resource {}{} {{",
                r.name.name,
                generic_params(&r.generics)
            ));
            let mut parts = Vec::new();
            if !r.fields.is_empty() {
                parts.push(
                    r.fields
                        .iter()
                        .map(|f| {
                            format!("{}{}: {}", indent(depth + 1), f.name.name, type_text(&f.ty))
                        })
                        .collect::<Vec<_>>()
                        .join("\n"),
                );
            }
            parts.extend(r.signatures.iter().map(|i| item(i, depth + 1)));
            if !parts.is_empty() {
                out.push_str(&format!("\n{}\n{pad}", parts.join("\n\n")));
            }
            out.push('}');
        }
        ItemKind::Const(c) => {
            out.push_str(&format!("const {}", c.name.name));
            if let Some(t) = &c.ty {
                out.push_str(&format!(": {}", type_text(t)));
            }
            out.push_str(&format!(" = {}", expression(&c.value, 0, depth)));
        }
        ItemKind::Import(i) => {
            out.push_str(&format!(
                "import {}",
                i.module
                    .iter()
                    .map(|i| i.name.as_str())
                    .collect::<Vec<_>>()
                    .join(".")
            ));
            match &i.kind {
                ImportKind::Names(ns) => {
                    out.push_str(&format!(".{{{}}}", joined(ns, |i| i.name.clone())))
                }
                ImportKind::Alias(n) => out.push_str(&format!(" as {}", n.name)),
            }
        }
        ItemKind::Test(t) => out.push_str(&format!(
            "test {} {}",
            quoted(&t.name),
            block(&t.body, depth)
        )),
    }
    out
}
fn item_body(members: &[String], depth: usize) -> String {
    if members.is_empty() {
        " {}".into()
    } else {
        format!(" {{\n{}\n{}}}", members.join("\n\n"), indent(depth))
    }
}
fn block(b: &Block, depth: usize) -> String {
    if b.stmts.is_empty() {
        return "{}".into();
    }
    let mut out = "{\n".to_string();
    for s in &b.stmts {
        out.push_str(&format!(
            "{}{}\n",
            indent(depth + 1),
            statement(s, depth + 1)
        ));
    }
    out.push_str(&format!("{}}}", indent(depth)));
    out
}
fn statement(s: &Stmt, depth: usize) -> String {
    match &s.kind {
        StmtKind::Let {
            mutable,
            pat,
            ty,
            init,
        } => format!(
            "let {}{}{} = {}",
            if *mutable { "mut " } else { "" },
            pattern(pat),
            ty.as_ref()
                .map_or(String::new(), |t| format!(": {}", type_text(t))),
            expression(init, 0, depth)
        ),
        StmtKind::Using { name, init } => {
            format!("using {} = {}", name.name, expression(init, 0, depth))
        }
        StmtKind::Region { name, body } => format!("region {} {}", name.name, block(body, depth)),
        StmtKind::Provide { bindings, body } => format!(
            "provide {} {}",
            joined(bindings, |b| {
                // Casts and record braces are ambiguous with the binding's `as`
                // and body unless the value enables them through grouping.
                let value = expression(&b.value, 0, depth);
                let value = if contains_cast(&b.value) || condition_record(&b.value) {
                    format!("({value})")
                } else {
                    value
                };
                format!("{value} as {}", b.name.name)
            }),
            block(body, depth)
        ),
        StmtKind::Assign { target, op, value } => format!(
            "{} {}= {}",
            expression(target, 0, depth),
            op.map_or("", BinOp::symbol),
            expression(value, 0, depth)
        ),
        StmtKind::Assert { cond, message } => format!(
            "assert {}{}",
            expression(cond, 0, depth),
            message
                .as_ref()
                .map_or(String::new(), |e| format!(", {}", expression(e, 0, depth)))
        ),
        StmtKind::Expr(e) => expression(e, 0, depth),
    }
}
fn open_refinement(t: &Type) -> bool {
    match &t.kind {
        TypeKind::Refined { .. } => true,
        TypeKind::View { elem, .. } | TypeKind::Array { elem, .. } | TypeKind::Newtype(elem) => {
            open_refinement(elem)
        }
        TypeKind::Region { inner, .. } => open_refinement(inner),
        TypeKind::Fn {
            ret: Some(ret),
            effects: None,
            ..
        } => open_refinement(ret),
        _ => false,
    }
}
fn precedence(e: &Expr) -> u8 {
    match &e.kind {
        ExprKind::Binary { op, .. } => op.precedence() * 2,
        ExprKind::Range { .. } => 1,
        ExprKind::Cast { ty, .. } if open_refinement(ty) => 0,
        ExprKind::Cast { .. } => 20,
        ExprKind::Unary { .. } => 21,
        ExprKind::Try(_) => 22,
        ExprKind::Await(_) => 23,
        ExprKind::Field { .. }
        | ExprKind::Index { .. }
        | ExprKind::Call { .. }
        | ExprKind::MethodCall { .. } => 24,
        ExprKind::Closure { .. } | ExprKind::Return(_) | ExprKind::Break { .. } => 0,
        _ => 25,
    }
}
fn expression(e: &Expr, min: u8, depth: usize) -> String {
    let out = match &e.kind {
        ExprKind::Lit(l) => literal(l),
        ExprKind::Template(parts) => {
            let mut out = "`".to_string();
            for p in parts {
                match p {
                    TemplatePart::Str(s) => out.push_str(&escaped(s, true)),
                    TemplatePart::Expr(e) => {
                        out.push_str(&format!("${{{}}}", expression(e, 0, depth)))
                    }
                }
            }
            out.push('`');
            out
        }
        ExprKind::Path(p) => path_text(p),
        ExprKind::Field { base, name } => format!("{}.{}", expression(base, 24, depth), name.name),
        ExprKind::Index { base, index } => format!(
            "{}[{}]",
            expression(base, 24, depth),
            expression(index, 0, depth)
        ),
        ExprKind::Call { callee, args } => format!(
            "{}({})",
            expression(callee, 24, depth),
            joined(args, |e| expression(e, 0, depth))
        ),
        ExprKind::MethodCall {
            receiver,
            method,
            turbofish,
            args,
        } => format!(
            "{}.{}{}({})",
            expression(receiver, 24, depth),
            method.name,
            type_args(turbofish),
            joined(args, |e| expression(e, 0, depth))
        ),
        ExprKind::Record { path, fields } => format!(
            "{} {{{}}}",
            path_text(path),
            joined(fields, |f| {
                format!(
                    "{}{}",
                    f.name.name,
                    f.value
                        .as_ref()
                        .map_or(String::new(), |e| format!(": {}", expression(e, 0, depth)))
                )
            })
        ),
        ExprKind::RecordUpdate { base, fields } => {
            let mut out = format!("{{ ..{}", expression(base, 0, depth));
            for f in fields {
                out.push_str(&format!(", {}", f.name.name));
                if let Some(value) = &f.value {
                    out.push_str(&format!(": {}", expression(value, 0, depth)));
                }
            }
            out.push_str(" }");
            out
        }
        ExprKind::Tuple(es) => format!(
            "({}{})",
            joined(es, |e| expression(e, 0, depth)),
            if es.len() == 1 { "," } else { "" }
        ),
        ExprKind::List(es) => format!("[{}]", joined(es, |e| expression(e, 0, depth))),
        ExprKind::Unary { op, expr } => format!(
            "{}{}",
            match op {
                UnOp::Neg => "-",
                UnOp::Not => "!",
            },
            expression(expr, 21, depth)
        ),
        ExprKind::Binary { op, lhs, rhs } => format!(
            "{} {} {}",
            expression(
                lhs,
                op.precedence() * 2 + u8::from(op.precedence() == 3),
                depth
            ),
            op.symbol(),
            expression(rhs, op.precedence() * 2 + 1, depth)
        ),
        ExprKind::Range { lo, hi, inclusive } => format!(
            "{}..{}{}",
            expression(lo, 2, depth),
            if *inclusive { "=" } else { "" },
            expression(hi, 2, depth)
        ),
        ExprKind::Try(e) => format!("{}?", expression(e, 22, depth)),
        ExprKind::Cast { expr, ty } => {
            format!("{} as {}", expression(expr, 20, depth), type_text(ty))
        }
        ExprKind::Block(b) => block(b, depth),
        ExprKind::If { cond, then, else_ } => {
            let mut out = format!("if {} {}", condition(cond, depth), block(then, depth));
            if let Some(e) = else_ {
                out.push_str(&format!(" else {}", expression(e, 0, depth)));
            }
            out
        }
        ExprKind::Match { scrutinee, arms } => {
            let mut out = format!("match {} {{", condition(scrutinee, depth));
            for a in arms {
                out.push_str(&format!(
                    "\n{}{}{} => {},",
                    indent(depth + 1),
                    pattern(&a.pat),
                    a.guard.as_ref().map_or(String::new(), |e| format!(
                        " if {}",
                        condition(e, depth + 1)
                    )),
                    expression(&a.body, 0, depth + 1)
                ));
            }
            if !arms.is_empty() {
                out.push_str(&format!("\n{}", indent(depth)));
            }
            out.push('}');
            out
        }
        ExprKind::For {
            label,
            pat,
            iter,
            body,
        } => format!(
            "{}for {} in {} {}",
            loop_label(label),
            pattern(pat),
            condition(iter, depth),
            block(body, depth)
        ),
        ExprKind::While { label, cond, body } => format!(
            "{}while {} {}",
            loop_label(label),
            condition(cond, depth),
            block(body, depth)
        ),
        ExprKind::Loop { label, body } => {
            format!("{}loop {}", loop_label(label), block(body, depth))
        }
        ExprKind::Closure { params, body } => format!(
            "|{}| {}",
            joined(params, |p| format!(
                "{}{}",
                p.name.name,
                p.ty.as_ref()
                    .map_or(String::new(), |t| format!(": {}", type_text(t)))
            )),
            expression(body, 0, depth)
        ),
        ExprKind::Await(e) => format!("await {}", expression(e, 23, depth)),
        ExprKind::Async(b) => format!("async {}", block(b, depth)),
        ExprKind::Unsafe(b) => format!("unsafe {}", block(b, depth)),
        ExprKind::Return(e) => format!(
            "return{}",
            e.as_ref()
                .map_or(String::new(), |e| format!(" {}", expression(e, 0, depth)))
        ),
        ExprKind::Break { label, value } => format!(
            "break{}{}",
            label
                .as_ref()
                .map_or(String::new(), |i| format!(" '{}", i.name)),
            value
                .as_ref()
                .map_or(String::new(), |e| format!(" {}", expression(e, 0, depth)))
        ),
        ExprKind::Continue { label } => format!(
            "continue{}",
            label
                .as_ref()
                .map_or(String::new(), |i| format!(" '{}", i.name))
        ),
    };
    if precedence(e) < min {
        format!("({out})")
    } else {
        out
    }
}
fn loop_label(label: &Option<Ident>) -> String {
    label
        .as_ref()
        .map_or(String::new(), |i| format!("'{}: ", i.name))
}
fn condition(e: &Expr, depth: usize) -> String {
    let out = expression(e, 0, depth);
    if condition_record(e) {
        format!("({out})")
    } else {
        out
    }
}
fn condition_record(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Record { .. } | ExprKind::RecordUpdate { .. } => true,
        ExprKind::Binary { lhs, rhs, .. } => condition_record(lhs) || condition_record(rhs),
        ExprKind::Range { lo, hi, .. } => condition_record(lo) || condition_record(hi),
        ExprKind::Unary { expr, .. }
        | ExprKind::Cast { expr, .. }
        | ExprKind::Try(expr)
        | ExprKind::Await(expr)
        | ExprKind::Return(Some(expr))
        | ExprKind::Break {
            value: Some(expr), ..
        } => condition_record(expr),
        ExprKind::Field { base, .. } | ExprKind::Index { base, .. } => condition_record(base),
        ExprKind::Call { callee, .. } => condition_record(callee),
        ExprKind::MethodCall { receiver, .. } => condition_record(receiver),
        ExprKind::Closure { body, .. } => condition_record(body),
        _ => false,
    }
}
fn contains_cast(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Cast { .. } => true,
        ExprKind::Binary { lhs, rhs, .. } => contains_cast(lhs) || contains_cast(rhs),
        ExprKind::Range { lo, hi, .. } => contains_cast(lo) || contains_cast(hi),
        ExprKind::Unary { expr, .. }
        | ExprKind::Try(expr)
        | ExprKind::Await(expr)
        | ExprKind::Return(Some(expr))
        | ExprKind::Break {
            value: Some(expr), ..
        } => contains_cast(expr),
        _ => false,
    }
}
fn pattern(p: &Pattern) -> String {
    match &p.kind {
        PatternKind::Wild => "_".into(),
        PatternKind::Binding { name, sub } => format!(
            "{}{}",
            name.name,
            sub.as_ref()
                .map_or(String::new(), |p| format!(" @ {}", pattern(p)))
        ),
        PatternKind::Lit(l) => literal(l),
        PatternKind::NegativeInt(n) => format!("-{n}"),
        PatternKind::Range { lo, hi, inclusive } => {
            format!("{lo}..{}{hi}", if *inclusive { "=" } else { "" })
        }
        PatternKind::Tuple(ps) => format!(
            "({}{})",
            joined(ps, pattern),
            if ps.len() == 1 { "," } else { "" }
        ),
        PatternKind::Path(p) => path_text(p),
        PatternKind::TupleStruct { path, fields } => {
            format!("{}({})", path_text(path), joined(fields, pattern))
        }
        PatternKind::Record { path, fields, rest } => {
            let mut fs = fields
                .iter()
                .map(|f| {
                    format!(
                        "{}{}",
                        f.name.name,
                        f.pat
                            .as_ref()
                            .map_or(String::new(), |p| format!(": {}", pattern(p)))
                    )
                })
                .collect::<Vec<_>>();
            if *rest {
                fs.push("..".into());
            }
            format!(
                "{}{{{}}}",
                path.as_ref()
                    .map_or(String::new(), |p| format!("{} ", path_text(p))),
                fs.join(", ")
            )
        }
    }
}
fn literal(l: &Lit) -> String {
    match l {
        Lit::Int(n) => n.to_string(),
        Lit::Float(f) => f.text.clone(),
        Lit::Str(s) => quoted(s),
        Lit::Bool(b) => b.to_string(),
        Lit::Unit => "()".into(),
        Lit::Bytes(bs) => {
            let mut out = "b\"".to_string();
            for b in bs {
                match b {
                    b'\n' => out.push_str("\\n"),
                    b'\r' => out.push_str("\\r"),
                    b'\t' => out.push_str("\\t"),
                    0 => out.push_str("\\0"),
                    b'\\' => out.push_str("\\\\"),
                    b'"' => out.push_str("\\\""),
                    32..=126 => out.push(*b as char),
                    _ => out.push_str(&format!("\\x{b:02X}")),
                }
            }
            out.push('"');
            out
        }
    }
}
fn quoted(s: &str) -> String {
    format!("\"{}\"", escaped(s, false))
}
fn escaped(s: &str, template: bool) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\0' => out.push_str("\\0"),
            '\\' => out.push_str("\\\\"),
            '"' if !template => out.push_str("\\\""),
            '`' if template => out.push_str("\\`"),
            '$' if template => out.push_str("\\$"),
            c if c.is_control() => out.push_str(&format!("\\u{{{:X}}}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use laser_core::{FileId, diag::Diagnostics};

    #[test]
    fn canonical_layout_and_identity_order() {
        let src = "/// documentation  \n#[derive(Eq)] #[id(\"x\")] pub fn f(a:i53)->i53{\nmatch a{0=>1,_=>a+1}\n}\nconst X=0xFF\n";
        let mut d = Diagnostics::new();
        let (file, _) = crate::parse_file(FileId(0), src, 0, &mut d);
        assert!(d.items.is_empty());
        assert_eq!(
            print_file(&file),
            "/// documentation\n#[id(\"x\")]\n#[derive(Eq)]\npub fn f(a: i53) -> i53 {\n  match a {\n    0 => 1,\n    _ => a + 1,\n  }\n}\n\nconst X = 255\n"
        );
    }
}
