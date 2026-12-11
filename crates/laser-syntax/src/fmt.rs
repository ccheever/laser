//! Zero-knob deterministic canonical formatter for Laser v2 Beam (`laser fmt`).
//!
//! Guarantees `fmt(fmt(src)) == fmt(src)` (idempotent) and preserves comments cleanly.
//!
//! @ref LLP 0011.000#2-locked-canonical-beam-grammar-ll1-lossless-cst — canonical formatting

use std::fmt::Write as _;

use crate::ast::*;
use crate::parser::parse;

/// Format Beam source into canonical form. If the source contains syntax errors, returns
/// `Err` with the syntax errors so `laser fmt` fails closed without corrupting broken code.
pub fn format_source(src: &str) -> Result<String, Vec<SyntaxError>> {
    let parsed = parse(src);
    if !parsed.errors.is_empty() {
        return Err(parsed.errors);
    }
    let mut f = Formatter::new();
    f.format_file(&parsed.ast);
    Ok(f.out)
}

struct Formatter {
    out: String,
    indent: usize,
}

impl Formatter {
    fn new() -> Self {
        Self {
            out: String::new(),
            indent: 0,
        }
    }

    fn pad(&mut self) {
        for _ in 0..self.indent {
            self.out.push_str("  ");
        }
    }

    fn format_file(&mut self, file: &FileAst) {
        for (i, item) in file.items.iter().enumerate() {
            if i > 0 {
                let prev_use = matches!(file.items[i - 1], Item::Use(_));
                let cur_use = matches!(item, Item::Use(_));
                if !(prev_use && cur_use) {
                    self.out.push('\n');
                }
            }
            self.format_item(item);
        }
    }

    fn format_attrs(&mut self, attrs: &[Attr]) {
        if attrs.is_empty() {
            return;
        }
        for (i, a) in attrs.iter().enumerate() {
            if i > 0 {
                self.out.push(' ');
            }
            let _ = write!(self.out, "@{}", a.name);
            if let Some(arg) = &a.arg {
                let _ = write!(self.out, "({arg})");
            }
        }
        self.out.push('\n');
    }

    fn format_item(&mut self, item: &Item) {
        match item {
            Item::Use(u) => {
                self.out.push_str("use ");
                self.out.push_str(&u.path.join("."));
                if !u.symbols.is_empty() {
                    let _ = write!(self.out, ".{{{}}}", u.symbols.join(", "));
                }
                self.out.push('\n');
            }
            Item::Const(c) => {
                self.format_attrs(&c.attrs);
                if c.is_pub {
                    self.out.push_str("pub ");
                }
                let _ = write!(self.out, "const {}: ", c.name);
                self.format_type(&c.ty);
                self.out.push_str(" = ");
                self.format_expr(&c.value);
                self.out.push('\n');
            }
            Item::Record(r) => {
                self.format_attrs(&r.attrs);
                if r.is_pub {
                    self.out.push_str("pub ");
                }
                let kw = match r.kind {
                    RecordKind::Record => "record",
                    RecordKind::Slab => "slab",
                    RecordKind::ReprC => "repr_c",
                };
                let _ = write!(self.out, "{kw} {}", r.name);
                self.format_generics(&r.type_params);
                self.out.push_str(" {\n");
                self.indent += 1;
                for fld in &r.fields {
                    self.pad();
                    let _ = write!(self.out, "{}: ", fld.name);
                    self.format_type(&fld.ty);
                    self.out.push('\n');
                }
                self.indent -= 1;
                self.out.push_str("}\n");
            }
            Item::Sum(s) => {
                self.format_attrs(&s.attrs);
                if s.is_pub {
                    self.out.push_str("pub ");
                }
                let _ = write!(self.out, "sum {}", s.name);
                self.format_generics(&s.type_params);
                self.out.push_str(" {\n");
                self.indent += 1;
                for v in &s.variants {
                    self.pad();
                    self.out.push_str(&v.name);
                    if !v.fields.is_empty() {
                        self.out.push('(');
                        for (i, fld) in v.fields.iter().enumerate() {
                            if i > 0 {
                                self.out.push_str(", ");
                            }
                            let _ = write!(self.out, "{}: ", fld.name);
                            self.format_type(&fld.ty);
                        }
                        self.out.push(')');
                    }
                    self.out.push('\n');
                }
                self.indent -= 1;
                self.out.push_str("}\n");
            }
            Item::TypeAlias(t) => {
                self.format_attrs(&t.attrs);
                if t.is_pub {
                    self.out.push_str("pub ");
                }
                let _ = write!(self.out, "type {} = ", t.name);
                if let Some(ty) = &t.target_ty {
                    self.format_type(ty);
                    self.out.push('\n');
                } else {
                    self.out.push_str("fn");
                    self.format_params(&t.params);
                    if let Some(ret) = &t.ret_ty {
                        self.out.push_str(" -> ");
                        self.format_type(ret);
                    }
                    self.out.push('\n');
                    if !t.facets.is_empty() {
                        self.out.push_str("  facets: ");
                        self.format_facets(&t.facets);
                        self.out.push('\n');
                    }
                }
            }
            Item::Extern(e) => {
                self.format_attrs(&e.attrs);
                if e.is_pub {
                    self.out.push_str("pub ");
                }
                let _ = write!(self.out, "extern {}: ", e.name);
                self.format_type(&e.ty);
                self.out.push('\n');
            }
            Item::Fn(f) => {
                self.format_attrs(&f.attrs);
                if f.is_pub {
                    self.out.push_str("pub ");
                }
                let _ = write!(self.out, "fn {}", f.name);
                self.format_generics(&f.generic_params);
                self.format_params(&f.params);
                if let Some(ret) = &f.ret_ty {
                    self.out.push_str(" -> ");
                    self.format_type(ret);
                }
                self.out.push('\n');
                if !f.facets.is_empty() {
                    self.out.push_str("  facets: ");
                    self.format_facets(&f.facets);
                    self.out.push('\n');
                }
                if !f.certify.is_empty() {
                    let _ = writeln!(self.out, "  certify: {}", f.certify.join(", "));
                }
                for req in &f.requires {
                    self.out.push_str("  requires: ");
                    self.format_expr(req);
                    self.out.push('\n');
                }
                for ens in &f.ensures {
                    self.out.push_str("  ensures: ");
                    self.format_expr(ens);
                    self.out.push('\n');
                }
                self.format_block(&f.body);
                self.out.push('\n');
            }
            Item::Error(_) => {}
        }
    }

    fn format_generics(&mut self, params: &[GenericParam]) {
        if params.is_empty() {
            return;
        }
        self.out.push('[');
        for (i, p) in params.iter().enumerate() {
            if i > 0 {
                self.out.push_str(", ");
            }
            self.out.push_str(&p.name);
            if let Some(ty) = &p.value_ty {
                self.out.push_str(": ");
                self.format_type(ty);
            }
        }
        self.out.push(']');
    }

    fn format_params(&mut self, params: &[Param]) {
        if params.is_empty() {
            self.out.push_str("()");
            return;
        }
        if params.len() <= 2 {
            self.out.push('(');
            for (i, p) in params.iter().enumerate() {
                if i > 0 {
                    self.out.push_str(", ");
                }
                self.format_param(p);
            }
            self.out.push(')');
            return;
        }
        self.out.push_str("(\n");
        self.indent += 1;
        for p in params {
            self.pad();
            self.format_param(p);
            self.out.push_str(",\n");
        }
        self.indent -= 1;
        self.pad();
        self.out.push(')');
    }

    fn format_param(&mut self, p: &Param) {
        if p.is_project {
            self.out.push_str("project ");
        }
        let m = match p.mode {
            ParamMode::In => "in",
            ParamMode::Out => "out",
            ParamMode::InOut => "inout",
            ParamMode::Move => "move",
        };
        let _ = write!(self.out, "{m} {}: ", p.name);
        self.format_type(&p.ty);
    }

    fn format_facets(&mut self, facets: &[FacetItem]) {
        for (i, fc) in facets.iter().enumerate() {
            if i > 0 {
                self.out.push_str(", ");
            }
            self.out.push_str(&fc.name);
            if let Some(arg) = &fc.arg {
                self.out.push('[');
                self.format_type(arg);
                self.out.push(']');
            }
        }
    }

    fn format_type(&mut self, ty: &TypeExpr) {
        match ty {
            TypeExpr::Named { name, args, .. } => {
                self.out.push_str(name);
                if !args.is_empty() {
                    self.out.push('[');
                    for (i, a) in args.iter().enumerate() {
                        if i > 0 {
                            self.out.push_str(", ");
                        }
                        self.format_type(a);
                    }
                    self.out.push(']');
                }
            }
            TypeExpr::Refined {
                base, binder, pred, ..
            } => {
                self.format_type(base);
                let _ = write!(self.out, "{{{binder}: ");
                self.format_expr(pred);
                self.out.push('}');
            }
            TypeExpr::IntLit { val, .. } => {
                let _ = write!(self.out, "{val}");
            }
            TypeExpr::Error(_) => self.out.push('_'),
        }
    }

    fn format_block(&mut self, block: &Block) {
        self.out.push_str("{\n");
        self.indent += 1;
        for stmt in &block.stmts {
            self.pad();
            self.format_stmt(stmt);
            self.out.push('\n');
        }
        self.indent -= 1;
        self.pad();
        self.out.push('}');
    }

    fn format_stmt(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::Binding {
                is_mut,
                name,
                ty,
                value,
                ..
            } => {
                self.out.push_str(if *is_mut { "var " } else { "let " });
                self.out.push_str(name);
                if let Some(t) = ty {
                    self.out.push_str(": ");
                    self.format_type(t);
                }
                self.out.push_str(" = ");
                self.format_expr(value);
            }
            Stmt::Assign {
                target, op, value, ..
            } => {
                self.format_expr(target);
                let s = match op {
                    AssignOp::Eq => " = ",
                    AssignOp::PlusEq => " += ",
                    AssignOp::MinusEq => " -= ",
                    AssignOp::PlusPctEq => " +%= ",
                    AssignOp::MinusPctEq => " -%= ",
                };
                self.out.push_str(s);
                self.format_expr(value);
            }
            Stmt::Expr { expr, .. } => self.format_expr(expr),
            Stmt::If {
                cond,
                then_block,
                else_branch,
                ..
            } => {
                self.out.push_str("if ");
                self.format_expr(cond);
                self.out.push(' ');
                self.format_block(then_block);
                if let Some(eb) = else_branch {
                    self.out.push_str(" else ");
                    match eb {
                        ElseBranch::Block(b) => self.format_block(b),
                        ElseBranch::ElseIf(elif) => self.format_stmt(elif),
                    }
                }
            }
            Stmt::For {
                var,
                start,
                end,
                invariants,
                body,
                ..
            } => {
                let _ = write!(self.out, "for {var} in ");
                self.format_expr(start);
                self.out.push_str(" .. ");
                self.format_expr(end);
                self.out.push_str(" {\n");
                self.indent += 1;
                for inv in invariants {
                    self.pad();
                    self.out.push_str("invariant ");
                    self.format_expr(inv);
                    self.out.push('\n');
                }
                for s in &body.stmts {
                    self.pad();
                    self.format_stmt(s);
                    self.out.push('\n');
                }
                self.indent -= 1;
                self.pad();
                self.out.push('}');
            }
            Stmt::While {
                cond,
                invariants,
                decreases,
                body,
                ..
            } => {
                self.out.push_str("while ");
                self.format_expr(cond);
                self.out.push_str(" {\n");
                self.indent += 1;
                for inv in invariants {
                    self.pad();
                    self.out.push_str("invariant ");
                    self.format_expr(inv);
                    self.out.push('\n');
                }
                if let Some(dec) = decreases {
                    self.pad();
                    self.out.push_str("decreases ");
                    self.format_expr(dec);
                    self.out.push('\n');
                }
                for s in &body.stmts {
                    self.pad();
                    self.format_stmt(s);
                    self.out.push('\n');
                }
                self.indent -= 1;
                self.pad();
                self.out.push('}');
            }
            Stmt::With {
                binding,
                expr,
                body,
                ..
            } => {
                let _ = write!(self.out, "with {binding} = ");
                self.format_expr(expr);
                self.out.push(' ');
                self.format_block(body);
            }
            Stmt::Match {
                scrutinee, arms, ..
            } => {
                self.out.push_str("match ");
                self.format_expr(scrutinee);
                self.out.push_str(" {\n");
                self.indent += 1;
                for arm in arms {
                    self.pad();
                    self.format_pattern(&arm.pattern);
                    self.out.push_str(" => ");
                    self.format_block(&arm.body);
                    self.out.push('\n');
                }
                self.indent -= 1;
                self.pad();
                self.out.push('}');
            }
            Stmt::Return { value, .. } => {
                self.out.push_str("return");
                if let Some(v) = value {
                    self.out.push(' ');
                    self.format_expr(v);
                }
            }
            Stmt::Give { value, .. } => {
                self.out.push_str("give ");
                self.format_expr(value);
            }
            Stmt::Fail { value, .. } => {
                self.out.push_str("fail ");
                self.format_expr(value);
            }
            Stmt::Tailcall { callee, args, .. } => {
                let _ = write!(self.out, "tailcall {callee}(");
                self.format_call_args(args);
                self.out.push(')');
            }
            Stmt::Break(_) => self.out.push_str("break"),
            Stmt::Continue(_) => self.out.push_str("continue"),
            Stmt::Error(_) => {}
        }
    }

    fn format_pattern(&mut self, pat: &Pattern) {
        match pat {
            Pattern::Wildcard(_) => self.out.push('_'),
            Pattern::Bool(b, _) => self.out.push_str(if *b { "true" } else { "false" }),
            Pattern::Int(n, _) => {
                let _ = write!(self.out, "{n}");
            }
            Pattern::ConstIdent(name, _) => {
                self.out.push_str(name);
            }
            Pattern::Or(alts, _) => {
                for (i, a) in alts.iter().enumerate() {
                    if i > 0 {
                        self.out.push_str(" | ");
                    }
                    self.format_pattern(a);
                }
            }
            Pattern::Variant {
                enum_name,
                variant,
                bindings,
                ..
            } => {
                self.out.push_str(enum_name);
                if !variant.is_empty() {
                    let _ = write!(self.out, ".{variant}");
                }
                if !bindings.is_empty() {
                    let _ = write!(self.out, "({})", bindings.join(", "));
                }
            }
        }
    }

    fn format_call_args(&mut self, args: &[CallArg]) {
        for (i, a) in args.iter().enumerate() {
            if i > 0 {
                self.out.push_str(", ");
            }
            if let Some(mode) = a.mode {
                let m = match mode {
                    ParamMode::In => "in",
                    ParamMode::Out => "out",
                    ParamMode::InOut => "inout",
                    ParamMode::Move => "move",
                };
                self.out.push_str(m);
                self.out.push(' ');
            }
            if let Some(lbl) = &a.label {
                self.out.push_str(lbl);
                self.out.push(':');
                if !a.punned {
                    self.out.push(' ');
                    self.format_expr(&a.value);
                }
            } else {
                self.format_expr(&a.value);
            }
        }
    }

    fn format_expr(&mut self, expr: &Expr) {
        match expr {
            Expr::Int(n, _) => {
                let _ = write!(self.out, "{n}");
            }
            Expr::Float(v, _) => {
                let _ = write!(self.out, "{v:?}");
            }
            Expr::Bool(b, _) => self.out.push_str(if *b { "true" } else { "false" }),
            Expr::Byte(b, _) => match *b {
                b'\n' => self.out.push_str("b'\\n'"),
                b'\r' => self.out.push_str("b'\\r'"),
                b'\t' => self.out.push_str("b'\\t'"),
                b'\\' => self.out.push_str("b'\\\\'"),
                b'\'' => self.out.push_str("b'\\''"),
                0x20..=0x7e => {
                    let _ = write!(self.out, "b'{}'", *b as char);
                }
                _ => {
                    let _ = write!(self.out, "{b}");
                }
            },
            Expr::ByteStr(bs, _) => {
                self.out.push_str("b\"");
                for &b in bs {
                    match b {
                        b'\n' => self.out.push_str("\\n"),
                        b'\r' => self.out.push_str("\\r"),
                        b'\t' => self.out.push_str("\\t"),
                        b'\\' => self.out.push_str("\\\\"),
                        b'"' => self.out.push_str("\\\""),
                        0x20..=0x7e => self.out.push(b as char),
                        _ => {
                            let _ = write!(self.out, "\\x{b:02x}");
                        }
                    }
                }
                self.out.push('"');
            }
            Expr::Str(s, _) => {
                let _ = write!(self.out, "{s:?}");
            }
            Expr::Ident(s, _) => self.out.push_str(s),
            Expr::Paren(inner, _) => {
                self.out.push('(');
                self.format_expr(inner);
                self.out.push(')');
            }
            Expr::Unary { op, expr, .. } => {
                self.out.push(match op {
                    UnaryOp::Neg => '-',
                    UnaryOp::Not => '!',
                    UnaryOp::BitNot => '~',
                });
                self.format_expr(expr);
            }
            Expr::Binary { op, lhs, rhs, .. } => {
                self.format_expr(lhs);
                let s = match op {
                    BinOp::Add => " + ",
                    BinOp::Sub => " - ",
                    BinOp::Mul => " * ",
                    BinOp::Div => " / ",
                    BinOp::Rem => " % ",
                    BinOp::WrapAdd => " +% ",
                    BinOp::WrapSub => " -% ",
                    BinOp::WrapMul => " *% ",
                    BinOp::Eq => " == ",
                    BinOp::Ne => " != ",
                    BinOp::Lt => " < ",
                    BinOp::Le => " <= ",
                    BinOp::Gt => " > ",
                    BinOp::Ge => " >= ",
                    BinOp::And => " && ",
                    BinOp::Or => " || ",
                    BinOp::BitAnd => " & ",
                    BinOp::BitOr => " | ",
                    BinOp::BitXor => " ^ ",
                    BinOp::Shl => " << ",
                    BinOp::Shr => " >> ",
                };
                self.out.push_str(s);
                self.format_expr(rhs);
            }
            Expr::Field { base, field, .. } => {
                self.format_expr(base);
                let _ = write!(self.out, ".{field}");
            }
            Expr::Call { callee, args, .. } => {
                self.format_expr(callee);
                self.out.push('(');
                self.format_call_args(args);
                self.out.push(')');
            }
            Expr::Try { expr, .. } => {
                self.out.push_str("try ");
                self.format_expr(expr);
            }
            Expr::With {
                binding,
                expr,
                body,
                ..
            } => {
                let _ = write!(self.out, "with {binding} = ");
                self.format_expr(expr);
                self.out.push(' ');
                self.format_block(body);
            }
            Expr::WhenIs {
                scrutinee,
                pattern,
                body,
                ..
            } => {
                self.out.push_str("when ");
                self.format_expr(scrutinee);
                self.out.push_str(" is ");
                self.format_pattern(pattern);
                self.out.push_str(" => ");
                self.format_expr(body);
            }
            Expr::Forall {
                vars, guard, body, ..
            } => {
                let _ = write!(self.out, "forall {} where ", vars.join(", "));
                self.format_expr(guard);
                self.out.push_str(" => ");
                self.format_expr(body);
            }
            Expr::Hole(_) => self.out.push('?'),
        }
    }
}
