//! Canonical Laser spelling: two-space indentation, one blank line between
//! items, one attribute per line (`id` first), preserved doc comments, spaces
//! around binary operators, one statement per line, and trailing commas on
//! match arms. Output has no trailing whitespace and ends with a newline.
//! Parentheses preserve precedence and record literals in conditions. Ordinary
//! comments are source trivia; nontrivial placements hoist before a statement/item.
//! @ref LLP 0001.002#2-lexical-structure — one spelling per construct

use crate::ast::*;
use std::cell::RefCell;

mod comments;

pub fn print_file(file: &File) -> String {
    Printer::default().print_file(file)
}

/// Preserve ordinary comments and authored binary continuations.
/// @ref LLP 0001.002#2-lexical-structure — a trailing operator continues on the next line.
pub fn print_file_with_source(file: &File, source: &str) -> String {
    let printer = Printer {
        source: Some(source),
        ..Printer::default()
    };
    let printed = printer.print_file(file);
    comments::preserve(
        file.file,
        source,
        printed,
        &printer.boundaries.into_inner(),
        &printer.item_outputs.into_inner(),
    )
}
pub(crate) fn path_text(path: &Path) -> String {
    Printer::default().path_text(path)
}
pub(crate) fn type_text(ty: &Type) -> String {
    Printer::default().type_text(ty)
}

#[derive(Default)]
struct Printer<'a> {
    source: Option<&'a str>,
    boundaries: RefCell<Vec<comments::Boundary>>,
    item_outputs: RefCell<Vec<comments::ItemOutput>>,
}
impl Printer<'_> {
    fn print_file(&self, file: &File) -> String {
        let mut out = String::new();
        if let Some(profile) = &file.profile {
            out.push_str(&self.attribute(profile));
            self.item_outputs.borrow_mut().push(comments::ItemOutput {
                source: profile.span,
                printed: 0..out.len(),
            });
        }
        for item in &file.items {
            if !out.is_empty() {
                out.push_str("\n\n");
            }
            let start = out.len();
            out.push_str(&self.item(item, 0, start));
        }
        out.push('\n');
        out
    }

    fn indent(&self, depth: usize) -> String {
        "  ".repeat(depth)
    }
    fn joined<T>(&self, xs: &[T], f: impl Fn(&T) -> String) -> String {
        xs.iter().map(f).collect::<Vec<_>>().join(", ")
    }
    fn mode(&self, mode: ParamMode) -> &'static str {
        match mode {
            ParamMode::Default => "",
            ParamMode::Inout => "inout ",
            ParamMode::Own => "own ",
            ParamMode::Read => "read ",
        }
    }
    fn attribute(&self, a: &Attr) -> String {
        let args = if a.args.is_empty() {
            String::new()
        } else {
            format!(
                "({})",
                self.joined(&a.args, |arg| match arg {
                    AttrArg::Ident(i) => i.name.clone(),
                    AttrArg::Str(_, s) => self.quoted(s),
                    AttrArg::Int(_, n) => n.to_string(),
                })
            )
        };
        format!("#[{}{args}]", a.name.name)
    }
    fn generic_params(&self, gs: &[GenericParam]) -> String {
        if gs.is_empty() {
            return String::new();
        }
        format!(
            "<{}>",
            self.joined(gs, |g| {
                let bounds = if g.bounds.is_empty() {
                    String::new()
                } else {
                    format!(
                        ": {}",
                        g.bounds
                            .iter()
                            .map(|value| self.path_text(value))
                            .collect::<Vec<_>>()
                            .join(" + ")
                    )
                };
                format!("{}{bounds}", g.name.name)
            })
        )
    }
    fn type_args(&self, ts: &[Type]) -> String {
        if ts.is_empty() {
            String::new()
        } else {
            format!("<{}>", self.joined(ts, |value| self.list_type_text(value)))
        }
    }
    fn path_text(&self, p: &Path) -> String {
        p.segments
            .iter()
            .map(|s| format!("{}{}", s.name.name, self.type_args(&s.args)))
            .collect::<Vec<_>>()
            .join(".")
    }
    fn effect_text(&self, e: &EffectRow) -> String {
        let mut out = format!("! {{{}}}", self.joined(&e.effects, |i| i.name.clone()));
        for p in &e.plus {
            out.push_str(&format!(" + {}", p.name));
        }
        out
    }
    fn type_text(&self, t: &Type) -> String {
        match &t.kind {
            TypeKind::Path(p) => self.path_text(p),
            TypeKind::View { mutable, elem } => format!(
                "[]{}{}",
                if *mutable { "mut " } else { "" },
                self.type_operand_text(elem)
            ),
            TypeKind::Array { len, elem } => format!("[{len}]{}", self.type_operand_text(elem)),
            TypeKind::Tuple(ts) => format!(
                "({}{})",
                self.joined(ts, |value| self.list_type_text(value)),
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
                        .map(|(ty, m)| format!("{}{}", self.mode(*m), self.list_type_text(ty)))
                        .collect::<Vec<_>>()
                        .join(", ")
                );
                if let Some(t) = ret {
                    out.push_str(&format!(" -> {}", self.return_type_text(t)));
                }
                if let Some(e) = effects {
                    out.push_str(&format!(" {}", self.effect_text(e)));
                }
                if let Some(uses) = uses {
                    out.push_str(" uses ");
                    out.push_str(&if uses.is_empty() {
                        "{}".into()
                    } else {
                        self.joined(uses, |cap| cap.name.clone())
                    });
                }
                out
            }
            TypeKind::At { inner, name } => {
                let inner = if matches!(inner.kind, TypeKind::View { .. } | TypeKind::Array { .. })
                {
                    self.type_text(inner)
                } else {
                    self.type_operand_text(inner)
                };
                format!("{inner} @{}", name.name)
            }
            TypeKind::Region { inner, region } => {
                format!("{} @{}", self.type_operand_text(inner), region.name)
            }
            TypeKind::Refined { inner, pred } => {
                format!(
                    "{} where ({})",
                    self.type_operand_text(inner),
                    self.expression(pred, 0, 0)
                )
            }
            TypeKind::Newtype(t) => format!("{} as newtype", self.type_operand_text(t)),
        }
    }
    fn type_operand_text(&self, t: &Type) -> String {
        // @ref LLP 0001.002#16-grammar-sketch — recursive types can absorb an outer suffix.
        let text = self.type_text(t);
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
    fn list_type_text(&self, t: &Type) -> String {
        let text = self.type_text(t);
        if self.type_has_uses(t) {
            format!("({text})")
        } else {
            text
        }
    }
    fn type_has_uses(&self, t: &Type) -> bool {
        match &t.kind {
            TypeKind::Fn { uses, .. } => uses.is_some(),
            TypeKind::View { elem, .. }
            | TypeKind::Array { elem, .. }
            | TypeKind::Newtype(elem)
            | TypeKind::At { inner: elem, .. }
            | TypeKind::Region { inner: elem, .. }
            | TypeKind::Refined { inner: elem, .. } => self.type_has_uses(elem),
            _ => false,
        }
    }
    fn return_type_text(&self, t: &Type) -> String {
        let text = self.type_text(t);
        if self.return_type_has_effects(t) {
            format!("({text})")
        } else {
            text
        }
    }
    fn return_type_has_effects(&self, t: &Type) -> bool {
        match &t.kind {
            TypeKind::Fn { effects, uses, .. } => effects.is_some() || uses.is_some(),
            TypeKind::View { elem, .. }
            | TypeKind::Array { elem, .. }
            | TypeKind::Newtype(elem) => self.return_type_has_effects(elem),
            TypeKind::Region { inner, .. }
            | TypeKind::At { inner, .. }
            | TypeKind::Refined { inner, .. } => self.return_type_has_effects(inner),
            _ => false,
        }
    }
    fn record_fields(&self, fs: &[Field], depth: usize) -> String {
        if fs.is_empty() {
            return "{}".into();
        }
        let mut out = "{\n".to_string();
        for f in fs {
            out.push_str(&format!(
                "{}{}: {},\n",
                self.indent(depth + 1),
                f.name.name,
                self.type_text(&f.ty)
            ));
        }
        out.push_str(&format!("{}}}", self.indent(depth)));
        out
    }
    fn item(&self, i: &Item, depth: usize, offset: usize) -> String {
        self.boundaries
            .borrow_mut()
            .push(comments::Boundary::Item(i.span));
        let pad = self.indent(depth);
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
            out.push_str(&format!("{pad}{}\n", self.attribute(a)));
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
                    self.generic_params(&f.generics)
                ));
                let mut params = Vec::new();
                if let Some(s) = &f.self_param {
                    params.push(format!("{}self", self.mode(s.mode)));
                }
                params.extend(f.params.iter().map(|p| {
                    let mut out = String::new();
                    for a in &p.attrs {
                        out.push_str(&self.attribute(a));
                        out.push(' ');
                    }
                    out.push_str(&format!(
                        "{}{}: {}",
                        self.mode(p.mode),
                        p.name.name,
                        self.type_text(&p.ty)
                    ));
                    out
                }));
                out.push_str(&params.join(", "));
                out.push(')');
                if let Some(t) = &f.ret {
                    out.push_str(&format!(" -> {}", self.return_type_text(t)));
                }
                if let Some(e) = &f.effects {
                    out.push_str(&format!(" {}", self.effect_text(e)));
                }
                if !f.uses.is_empty() {
                    out.push_str(&format!(
                        " uses {}",
                        self.joined(&f.uses, |i| i.name.clone())
                    ));
                }
                for e in &f.requires {
                    out.push_str(&format!(" requires {}", self.condition(e, depth)));
                }
                for e in &f.ensures {
                    out.push_str(&format!(" ensures {}", self.condition(e, depth)));
                }
                if let Some(e) = &f.decreases {
                    out.push_str(&format!(" decreases {}", self.condition(e, depth)));
                }
                match &f.body {
                    FnBody::Block(b) => out.push_str(&format!(" {}", self.block(b, depth))),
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
                    self.generic_params(&t.generics)
                ));
                match &t.def {
                    TypeDef::Record(fs) => {
                        out.push_str(&format!(" = {}", self.record_fields(fs, depth)))
                    }
                    TypeDef::Alias(t) => out.push_str(&format!(" = {}", self.type_text(t))),
                    TypeDef::Opaque => {}
                    TypeDef::Projection { source, fields } | TypeDef::Patch { source, fields } => {
                        let suffix = if matches!(t.def, TypeDef::Patch { .. }) {
                            ".patch "
                        } else {
                            "."
                        };
                        let selection = |f: &ShapeField| match &f.target {
                            Some(target) => format!("{}: {}", f.name.name, target.name),
                            None => f.name.name.clone(),
                        };
                        let fields = if fields.is_empty() {
                            "{}".into()
                        } else {
                            format!("{{ {} }}", self.joined(fields, selection))
                        };
                        out.push_str(&format!(" = {}{suffix}{fields}", self.path_text(source)));
                    }
                }
            }
            ItemKind::Enum(e) => {
                out.push_str(&format!(
                    "enum {}{} {{",
                    e.name.name,
                    self.generic_params(&e.generics)
                ));
                for v in &e.variants {
                    out.push_str(&format!("\n{}{}", self.indent(depth + 1), v.name.name));
                    match &v.payload {
                        VariantPayload::Unit => {}
                        VariantPayload::Tuple(ts) => out.push_str(&format!(
                            "({})",
                            self.joined(ts, |value| self.list_type_text(value))
                        )),
                        VariantPayload::Record(fs) => {
                            out.push_str(&format!(" {}", self.record_fields(fs, depth + 1)))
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
                    self.generic_params(&t.generics)
                ));
                if !t.supertraits.is_empty() {
                    out.push_str(&format!(
                        ": {}",
                        t.supertraits
                            .iter()
                            .map(|value| self.path_text(value))
                            .collect::<Vec<_>>()
                            .join(" + ")
                    ));
                }
                out.push_str(" {");
                for (index, member) in t.items.iter().enumerate() {
                    out.push_str(if index == 0 { "\n" } else { "\n\n" });
                    let start = offset + out.len();
                    match member {
                        TraitItem::Fn(i) | TraitItem::Type(i) => {
                            out.push_str(&self.item(i, depth + 1, start));
                        }
                        TraitItem::AssocType(n) => {
                            out.push_str(&format!("{}type {}", self.indent(depth + 1), n.name));
                            self.item_outputs.borrow_mut().push(comments::ItemOutput {
                                source: n.span,
                                printed: start..offset + out.len(),
                            });
                        }
                    }
                }
                if !t.items.is_empty() {
                    out.push_str(&format!("\n{pad}"));
                }
                out.push('}');
            }
            ItemKind::Impl(i) => {
                out.push_str(&format!("impl{} ", self.generic_params(&i.generics)));
                if let Some(p) = &i.trait_ {
                    out.push_str(&format!("{} for ", self.path_text(p)));
                }
                out.push_str(&self.type_text(&i.for_type));
                out.push_str(" {");
                for (index, member) in i.items.iter().enumerate() {
                    out.push_str(if index == 0 { "\n" } else { "\n\n" });
                    let start = offset + out.len();
                    match member {
                        ImplItem::Fn(i) | ImplItem::Type(i) => {
                            out.push_str(&self.item(i, depth + 1, start));
                        }
                        ImplItem::AssocType(n, t) => {
                            out.push_str(&format!(
                                "{}type {} = {}",
                                self.indent(depth + 1),
                                n.name,
                                self.type_text(t)
                            ));
                            self.item_outputs.borrow_mut().push(comments::ItemOutput {
                                source: n.span.to(t.span),
                                printed: start..offset + out.len(),
                            });
                        }
                    }
                }
                if !i.items.is_empty() {
                    out.push_str(&format!("\n{pad}"));
                }
                out.push('}');
            }
            ItemKind::Resource(r) => {
                out.push_str(&format!(
                    "resource {}{} {{",
                    r.name.name,
                    self.generic_params(&r.generics)
                ));
                for f in &r.fields {
                    out.push('\n');
                    let start = offset + out.len();
                    out.push_str(&format!(
                        "{}{}: {}",
                        self.indent(depth + 1),
                        f.name.name,
                        self.type_text(&f.ty)
                    ));
                    self.item_outputs.borrow_mut().push(comments::ItemOutput {
                        source: f.span,
                        printed: start..offset + out.len(),
                    });
                }
                for (index, member) in r.signatures.iter().enumerate() {
                    out.push_str(if index == 0 && r.fields.is_empty() {
                        "\n"
                    } else {
                        "\n\n"
                    });
                    out.push_str(&self.item(member, depth + 1, offset + out.len()));
                }
                if !r.fields.is_empty() || !r.signatures.is_empty() {
                    out.push_str(&format!("\n{pad}"));
                }
                out.push('}');
            }
            ItemKind::Const(c) => {
                out.push_str(&format!("const {}", c.name.name));
                if let Some(t) = &c.ty {
                    out.push_str(&format!(": {}", self.type_text(t)));
                }
                out.push_str(&format!(" = {}", self.expression(&c.value, 0, depth)));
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
                        out.push_str(&format!(".{{{}}}", self.joined(ns, |i| i.name.clone())))
                    }
                    ImportKind::Alias(n) => out.push_str(&format!(" as {}", n.name)),
                }
            }
            ItemKind::Test(t) => out.push_str(&format!(
                "{} {} {}",
                if t.is_property { "property" } else { "test" },
                self.quoted(&t.name),
                self.block(&t.body, depth)
            )),
        }
        self.item_outputs.borrow_mut().push(comments::ItemOutput {
            source: i.span,
            printed: offset..offset + out.len(),
        });
        out
    }
    fn block(&self, b: &Block, depth: usize) -> String {
        if b.stmts.is_empty() {
            return "{}".into();
        }
        let mut out = "{\n".to_string();
        for s in &b.stmts {
            out.push_str(&format!(
                "{}{}\n",
                self.indent(depth + 1),
                self.statement(s, depth + 1)
            ));
        }
        out.push_str(&format!("{}}}", self.indent(depth)));
        out
    }
    fn statement(&self, s: &Stmt, depth: usize) -> String {
        self.boundaries
            .borrow_mut()
            .push(comments::Boundary::Statement(s.span));
        match &s.kind {
            StmtKind::Let {
                ghost,
                mutable,
                pat,
                ty,
                init,
            } => format!(
                "{}let {}{}{} = {}",
                if *ghost { "ghost " } else { "" },
                if *mutable { "mut " } else { "" },
                self.pattern(pat),
                ty.as_ref()
                    .map_or(String::new(), |t| format!(": {}", self.type_text(t))),
                self.expression(init, 0, depth)
            ),
            StmtKind::Using { name, init } => {
                format!("using {} = {}", name.name, self.expression(init, 0, depth))
            }
            StmtKind::Region { name, body } => {
                format!("region {} {}", name.name, self.block(body, depth))
            }
            StmtKind::Provide { bindings, body } => format!(
                "provide {} {}",
                self.joined(bindings, |b| {
                    // Casts and record braces are ambiguous with the binding's `as`
                    // and body unless the value enables them through grouping.
                    let value = self.expression(&b.value, 0, depth);
                    let value = if self.contains_cast(&b.value) || self.condition_record(&b.value) {
                        format!("({value})")
                    } else {
                        value
                    };
                    format!("{value} as {}", b.name.name)
                }),
                self.block(body, depth)
            ),
            StmtKind::Assign { target, op, value } => format!(
                "{} {}= {}",
                self.expression(target, 0, depth),
                op.map_or("", BinOp::symbol),
                self.expression(value, 0, depth)
            ),
            StmtKind::Assert { cond, message } => format!(
                "assert {}{}",
                self.expression(cond, 0, depth),
                message.as_ref().map_or(String::new(), |e| format!(
                    ", {}",
                    self.expression(e, 0, depth)
                ))
            ),
            StmtKind::Expr(e) => self.expression(e, 0, depth),
        }
    }
    fn open_refinement(&self, t: &Type) -> bool {
        match &t.kind {
            TypeKind::Refined { .. } => true,
            TypeKind::View { elem, .. }
            | TypeKind::Array { elem, .. }
            | TypeKind::Newtype(elem) => self.open_refinement(elem),
            TypeKind::Region { inner, .. } => self.open_refinement(inner),
            TypeKind::Fn {
                ret: Some(ret),
                effects: None,
                ..
            } => self.open_refinement(ret),
            _ => false,
        }
    }
    fn precedence(&self, e: &Expr) -> u8 {
        match &e.kind {
            ExprKind::Binary { op, .. } => op.precedence() * 2,
            ExprKind::Range { .. } => 1,
            ExprKind::Cast { ty, .. } if self.open_refinement(ty) => 0,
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
    fn expression(&self, e: &Expr, min: u8, depth: usize) -> String {
        let out = match &e.kind {
            ExprKind::Lit(l) => self.literal(l),
            ExprKind::Template(parts) => {
                let mut out = "`".to_string();
                for p in parts {
                    match p {
                        TemplatePart::Str(s) => out.push_str(&self.escaped(s, true)),
                        TemplatePart::Expr(e) => {
                            out.push_str(&format!("${{{}}}", self.expression(e, 0, depth)))
                        }
                    }
                }
                out.push('`');
                out
            }
            ExprKind::Path(p) => self.path_text(p),
            ExprKind::Field { base, name } => {
                format!("{}.{}", self.expression(base, 24, depth), name.name)
            }
            ExprKind::Index { base, index } => format!(
                "{}[{}]",
                self.expression(base, 24, depth),
                self.expression(index, 0, depth)
            ),
            ExprKind::Call { callee, args } => format!(
                "{}({})",
                self.expression(callee, 24, depth),
                self.joined(args, |e| self.expression(e, 0, depth))
            ),
            ExprKind::MethodCall {
                receiver,
                method,
                turbofish,
                args,
            } => format!(
                "{}.{}{}({})",
                self.expression(receiver, 24, depth),
                method.name,
                self.type_args(turbofish),
                self.joined(args, |e| self.expression(e, 0, depth))
            ),
            ExprKind::Record { path, fields } => format!(
                "{} {{{}}}",
                self.path_text(path),
                self.joined(fields, |f| {
                    format!(
                        "{}{}",
                        f.name.name,
                        f.value.as_ref().map_or(String::new(), |e| format!(
                            ": {}",
                            self.expression(e, 0, depth)
                        ))
                    )
                })
            ),
            ExprKind::RecordUpdate { base, fields } => {
                let mut out = format!("{{ ..{}", self.expression(base, 0, depth));
                for f in fields {
                    out.push_str(&format!(", {}", f.name.name));
                    if let Some(value) = &f.value {
                        out.push_str(&format!(": {}", self.expression(value, 0, depth)));
                    }
                }
                out.push_str(" }");
                out
            }
            ExprKind::Tuple(es) => format!(
                "({}{})",
                self.joined(es, |e| self.expression(e, 0, depth)),
                if es.len() == 1 { "," } else { "" }
            ),
            ExprKind::List(es) => {
                format!("[{}]", self.joined(es, |e| self.expression(e, 0, depth)))
            }
            ExprKind::Unary { op, expr } => format!(
                "{}{}",
                match op {
                    UnOp::Neg => "-",
                    UnOp::Not => "!",
                },
                self.expression(expr, 21, depth)
            ),
            ExprKind::Binary { op, lhs, rhs } => format!(
                "{} {}{}{}",
                self.expression(
                    lhs,
                    op.precedence() * 2 + u8::from(op.precedence() == 3),
                    depth
                ),
                op.symbol(),
                if self
                    .source
                    .and_then(|source| source.get(lhs.span.end as usize..rhs.span.start as usize))
                    .is_some_and(|gap| gap.contains('\n'))
                {
                    format!("\n{}", self.indent(depth + 1))
                } else {
                    " ".into()
                },
                self.expression(rhs, op.precedence() * 2 + 1, depth)
            ),
            ExprKind::Range { lo, hi, inclusive } => format!(
                "{}..{}{}",
                self.expression(lo, 2, depth),
                if *inclusive { "=" } else { "" },
                self.expression(hi, 2, depth)
            ),
            ExprKind::Try(e) => format!("{}?", self.expression(e, 22, depth)),
            ExprKind::Cast { expr, ty } => {
                format!(
                    "{} as {}",
                    self.expression(expr, 20, depth),
                    self.type_text(ty)
                )
            }
            ExprKind::Block(b) => self.block(b, depth),
            ExprKind::If { cond, then, else_ } => {
                let mut out = format!(
                    "if {} {}",
                    self.condition(cond, depth),
                    self.block(then, depth)
                );
                if let Some(e) = else_ {
                    out.push_str(&format!(" else {}", self.expression(e, 0, depth)));
                }
                out
            }
            ExprKind::Match { scrutinee, arms } => {
                let mut out = format!("match {} {{", self.condition(scrutinee, depth));
                for a in arms {
                    out.push_str(&format!(
                        "\n{}{}{} => {},",
                        self.indent(depth + 1),
                        self.pattern(&a.pat),
                        a.guard.as_ref().map_or(String::new(), |e| format!(
                            " if {}",
                            self.condition(e, depth + 1)
                        )),
                        self.expression(&a.body, 0, depth + 1)
                    ));
                }
                if !arms.is_empty() {
                    out.push_str(&format!("\n{}", self.indent(depth)));
                }
                out.push('}');
                out
            }
            ExprKind::For {
                label,
                pat,
                iter,
                spec,
                body,
            } => format!(
                "{}for {} in {}{} {}",
                self.loop_label(label),
                self.pattern(pat),
                self.condition(iter, depth),
                self.loop_spec(spec, depth),
                self.block(body, depth)
            ),
            ExprKind::While {
                label,
                cond,
                spec,
                body,
            } => format!(
                "{}while {}{} {}",
                self.loop_label(label),
                self.condition(cond, depth),
                self.loop_spec(spec, depth),
                self.block(body, depth)
            ),
            ExprKind::Loop { label, body } => {
                format!("{}loop {}", self.loop_label(label), self.block(body, depth))
            }
            ExprKind::Closure { params, body } => format!(
                "|{}| {}",
                self.joined(params, |p| format!(
                    "{}{}",
                    p.name.name,
                    p.ty.as_ref()
                        .map_or(String::new(), |t| format!(": {}", self.type_text(t)))
                )),
                self.expression(body, 0, depth)
            ),
            ExprKind::Await(e) => format!("await {}", self.expression(e, 23, depth)),
            ExprKind::Async(b) => format!("async {}", self.block(b, depth)),
            ExprKind::Unsafe(b) => format!("unsafe {}", self.block(b, depth)),
            ExprKind::Return(e) => format!(
                "return{}",
                e.as_ref().map_or(String::new(), |e| format!(
                    " {}",
                    self.expression(e, 0, depth)
                ))
            ),
            ExprKind::Break { label, value } => format!(
                "break{}{}",
                label
                    .as_ref()
                    .map_or(String::new(), |i| format!(" '{}", i.name)),
                value.as_ref().map_or(String::new(), |e| format!(
                    " {}",
                    self.expression(e, 0, depth)
                ))
            ),
            ExprKind::Continue { label } => format!(
                "continue{}",
                label
                    .as_ref()
                    .map_or(String::new(), |i| format!(" '{}", i.name))
            ),
        };
        if self.precedence(e) < min {
            format!("({out})")
        } else {
            out
        }
    }
    fn loop_spec(&self, spec: &LoopSpec, depth: usize) -> String {
        let mut out = String::new();
        for e in &spec.invariants {
            out.push_str(&format!(" invariant {}", self.condition(e, depth)));
        }
        if let Some(e) = &spec.decreases {
            out.push_str(&format!(" decreases {}", self.condition(e, depth)));
        }
        out
    }
    fn loop_label(&self, label: &Option<Ident>) -> String {
        label
            .as_ref()
            .map_or(String::new(), |i| format!("'{}: ", i.name))
    }
    fn condition(&self, e: &Expr, depth: usize) -> String {
        let out = self.expression(e, 0, depth);
        if self.condition_record(e) {
            format!("({out})")
        } else {
            out
        }
    }
    fn condition_record(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Record { .. } | ExprKind::RecordUpdate { .. } => true,
            ExprKind::Binary { lhs, rhs, .. } => {
                self.condition_record(lhs) || self.condition_record(rhs)
            }
            ExprKind::Range { lo, hi, .. } => {
                self.condition_record(lo) || self.condition_record(hi)
            }
            ExprKind::Unary { expr, .. }
            | ExprKind::Cast { expr, .. }
            | ExprKind::Try(expr)
            | ExprKind::Await(expr)
            | ExprKind::Return(Some(expr))
            | ExprKind::Break {
                value: Some(expr), ..
            } => self.condition_record(expr),
            ExprKind::Field { base, .. } | ExprKind::Index { base, .. } => {
                self.condition_record(base)
            }
            ExprKind::Call { callee, .. } => self.condition_record(callee),
            ExprKind::MethodCall { receiver, .. } => self.condition_record(receiver),
            ExprKind::Closure { body, .. } => self.condition_record(body),
            _ => false,
        }
    }
    fn contains_cast(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Cast { .. } => true,
            ExprKind::Binary { lhs, rhs, .. } => self.contains_cast(lhs) || self.contains_cast(rhs),
            ExprKind::Range { lo, hi, .. } => self.contains_cast(lo) || self.contains_cast(hi),
            ExprKind::Unary { expr, .. }
            | ExprKind::Try(expr)
            | ExprKind::Await(expr)
            | ExprKind::Return(Some(expr))
            | ExprKind::Break {
                value: Some(expr), ..
            } => self.contains_cast(expr),
            _ => false,
        }
    }
    fn pattern(&self, p: &Pattern) -> String {
        match &p.kind {
            PatternKind::Wild => "_".into(),
            PatternKind::Binding { name, sub } => format!(
                "{}{}",
                name.name,
                sub.as_ref()
                    .map_or(String::new(), |p| format!(" @ {}", self.pattern(p)))
            ),
            PatternKind::Lit(l) => self.literal(l),
            PatternKind::NegativeInt(n) => format!("-{n}"),
            PatternKind::Range { lo, hi, inclusive } => {
                format!("{lo}..{}{hi}", if *inclusive { "=" } else { "" })
            }
            PatternKind::Tuple(ps) => format!(
                "({}{})",
                self.joined(ps, |value| self.pattern(value)),
                if ps.len() == 1 { "," } else { "" }
            ),
            PatternKind::Path(p) => self.path_text(p),
            PatternKind::TupleStruct { path, fields } => {
                format!(
                    "{}({})",
                    self.path_text(path),
                    self.joined(fields, |value| self.pattern(value))
                )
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
                                .map_or(String::new(), |p| format!(": {}", self.pattern(p)))
                        )
                    })
                    .collect::<Vec<_>>();
                if *rest {
                    fs.push("..".into());
                }
                format!(
                    "{}{{{}}}",
                    path.as_ref()
                        .map_or(String::new(), |p| format!("{} ", self.path_text(p))),
                    fs.join(", ")
                )
            }
        }
    }
    fn literal(&self, l: &Lit) -> String {
        match l {
            Lit::Int(n) => n.to_string(),
            Lit::Float(f) => f.text.clone(),
            Lit::Str(s) => self.quoted(s),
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
    fn quoted(&self, s: &str) -> String {
        format!("\"{}\"", self.escaped(s, false))
    }
    fn escaped(&self, s: &str, template: bool) -> String {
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
}

#[cfg(test)]
mod tests;
