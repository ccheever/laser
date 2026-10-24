//! Source locations for semantic query lookup; no syntax or type inference lives here.
use laser_core::{NodeId, Span};
use laser_syntax::ast::*;

pub(crate) fn locations(files: &[File]) -> Vec<(NodeId, Span)> {
    let mut out = Vec::new();
    for file in files {
        for i in &file.items {
            item(i, &mut out);
        }
    }
    out
}
fn item(i: &Item, out: &mut Vec<(NodeId, Span)>) {
    match &i.kind {
        ItemKind::Fn(f) => {
            if let Some(p) = &f.self_param {
                out.push((p.id, p.span));
            }
            for p in &f.params {
                out.push((p.id, p.span));
                ty(&p.ty, out);
            }
            if let Some(t) = &f.ret {
                ty(t, out);
            }
            for e in f
                .requires
                .iter()
                .chain(&f.ensures)
                .chain(f.decreases.iter())
            {
                expr(e, out);
            }
            if let FnBody::Block(b) = &f.body {
                block(b, out);
            }
        }
        ItemKind::Type(t) => match &t.def {
            TypeDef::Record(fs) => fields(fs, out),
            TypeDef::Alias(t) => ty(t, out),
            TypeDef::Opaque => {}
            TypeDef::Projection { source, fields } | TypeDef::Patch { source, fields } => {
                path(source, out);
                for field in fields {
                    out.push((field.id, field.span));
                    out.push((field.name.id, field.name.span));
                    if let Some(target) = &field.target {
                        out.push((target.id, target.span));
                    }
                }
            }
        },
        ItemKind::Enum(e) => {
            for v in &e.variants {
                match &v.payload {
                    VariantPayload::Tuple(ts) => {
                        for t in ts {
                            ty(t, out);
                        }
                    }
                    VariantPayload::Record(fs) => fields(fs, out),
                    VariantPayload::Unit => {}
                }
            }
        }
        ItemKind::Trait(t) => {
            for member in &t.items {
                if let TraitItem::Fn(i) | TraitItem::Type(i) = member {
                    item(i, out);
                }
            }
        }
        ItemKind::Impl(i) => {
            ty(&i.for_type, out);
            for member in &i.items {
                match member {
                    ImplItem::Fn(i) | ImplItem::Type(i) => item(i, out),
                    ImplItem::AssocType(_, t) => ty(t, out),
                }
            }
        }
        ItemKind::Resource(r) => {
            fields(&r.fields, out);
            for i in &r.signatures {
                item(i, out);
            }
        }
        ItemKind::Const(c) => {
            if let Some(t) = &c.ty {
                ty(t, out);
            }
            expr(&c.value, out);
        }
        ItemKind::Test(t) => block(&t.body, out),
        ItemKind::Import(_) => {}
    }
}
fn fields(fs: &[Field], out: &mut Vec<(NodeId, Span)>) {
    for f in fs {
        out.push((f.id, f.span));
        ty(&f.ty, out);
    }
}
fn path(p: &Path, out: &mut Vec<(NodeId, Span)>) {
    out.push((p.id, p.span));
    for s in &p.segments {
        out.push((s.name.id, s.name.span));
        for t in &s.args {
            ty(t, out);
        }
    }
}
fn ty(t: &Type, out: &mut Vec<(NodeId, Span)>) {
    out.push((t.id, t.span));
    match &t.kind {
        TypeKind::Path(p) => path(p, out),
        TypeKind::View { elem, .. }
        | TypeKind::Array { elem, .. }
        | TypeKind::Region { inner: elem, .. }
        | TypeKind::Newtype(elem) => ty(elem, out),
        TypeKind::Tuple(ts) => {
            for t in ts {
                ty(t, out);
            }
        }
        TypeKind::At { inner, name } => {
            ty(inner, out);
            out.push((name.id, name.span));
        }
        TypeKind::Fn {
            params, ret, uses, ..
        } => {
            if let Some(uses) = uses {
                out.extend(uses.iter().map(|i| (i.id, i.span)));
            }
            for t in params {
                ty(t, out);
            }
            if let Some(t) = ret {
                ty(t, out);
            }
        }
        TypeKind::Refined { inner, pred } => {
            ty(inner, out);
            expr(pred, out);
        }
    }
}
fn pattern(p: &Pattern, out: &mut Vec<(NodeId, Span)>) {
    out.push((p.id, p.span));
    match &p.kind {
        PatternKind::Binding { sub: Some(p), .. } => pattern(p, out),
        PatternKind::Tuple(ps) | PatternKind::TupleStruct { fields: ps, .. } => {
            for p in ps {
                pattern(p, out);
            }
        }
        PatternKind::Record { fields, .. } => {
            for f in fields {
                if let Some(p) = &f.pat {
                    pattern(p, out);
                }
            }
        }
        _ => {}
    }
}
fn block(b: &Block, out: &mut Vec<(NodeId, Span)>) {
    for s in &b.stmts {
        match &s.kind {
            StmtKind::Let {
                pat, ty: t, init, ..
            } => {
                pattern(pat, out);
                if let Some(t) = t {
                    ty(t, out);
                }
                expr(init, out);
            }
            StmtKind::Using { init, .. } | StmtKind::Expr(init) => expr(init, out),
            StmtKind::Provide { bindings, body } => {
                for b in bindings {
                    expr(&b.value, out);
                }
                block(body, out);
            }
            StmtKind::Region { body, .. } => block(body, out),
            StmtKind::Assign { target, value, .. } => {
                expr(target, out);
                expr(value, out);
            }
            StmtKind::Assert { cond, message } => {
                expr(cond, out);
                if let Some(e) = message {
                    expr(e, out);
                }
            }
        }
    }
}
fn expr(e: &Expr, out: &mut Vec<(NodeId, Span)>) {
    out.push((e.id, e.span));
    match &e.kind {
        ExprKind::Template(parts) => {
            for p in parts {
                if let TemplatePart::Expr(e) = p {
                    expr(e, out);
                }
            }
        }
        ExprKind::Path(p) => path(p, out),
        ExprKind::Field { base, .. }
        | ExprKind::Unary { expr: base, .. }
        | ExprKind::Try(base)
        | ExprKind::Await(base) => expr(base, out),
        ExprKind::Index { base, index } => {
            expr(base, out);
            expr(index, out);
        }
        ExprKind::Call { callee, args } => {
            expr(callee, out);
            for e in args {
                expr(e, out);
            }
        }
        ExprKind::MethodCall {
            receiver,
            turbofish,
            args,
            ..
        } => {
            expr(receiver, out);
            for t in turbofish {
                ty(t, out);
            }
            for e in args {
                expr(e, out);
            }
        }
        ExprKind::Record { path: p, fields } => {
            path(p, out);
            for f in fields {
                if let Some(e) = &f.value {
                    expr(e, out);
                }
            }
        }
        ExprKind::Tuple(es) | ExprKind::List(es) => {
            for e in es {
                expr(e, out);
            }
        }
        ExprKind::Binary { lhs, rhs, .. }
        | ExprKind::Range {
            lo: lhs, hi: rhs, ..
        } => {
            expr(lhs, out);
            expr(rhs, out);
        }
        ExprKind::Cast { expr: e, ty: t } => {
            expr(e, out);
            ty(t, out);
        }
        ExprKind::Block(b)
        | ExprKind::Async(b)
        | ExprKind::Unsafe(b)
        | ExprKind::Loop { body: b, .. } => block(b, out),
        ExprKind::If { cond, then, else_ } => {
            expr(cond, out);
            block(then, out);
            if let Some(e) = else_ {
                expr(e, out);
            }
        }
        ExprKind::Match { scrutinee, arms } => {
            expr(scrutinee, out);
            for a in arms {
                pattern(&a.pat, out);
                if let Some(e) = &a.guard {
                    expr(e, out);
                }
                expr(&a.body, out);
            }
        }
        ExprKind::For {
            pat,
            iter,
            spec,
            body,
            ..
        } => {
            pattern(pat, out);
            expr(iter, out);
            for e in spec.invariants.iter().chain(spec.decreases.as_deref()) {
                expr(e, out);
            }
            block(body, out);
        }
        ExprKind::While {
            cond, spec, body, ..
        } => {
            expr(cond, out);
            for e in spec.invariants.iter().chain(spec.decreases.as_deref()) {
                expr(e, out);
            }
            block(body, out);
        }
        ExprKind::Closure { params, body } => {
            for p in params {
                out.push((p.id, p.span));
                if let Some(t) = &p.ty {
                    ty(t, out);
                }
            }
            expr(body, out);
        }
        ExprKind::Return(Some(e)) | ExprKind::Break { value: Some(e), .. } => expr(e, out),
        ExprKind::RecordUpdate { base, fields } => {
            expr(base, out);
            for field in fields {
                out.push((field.id, field.span));
                if let Some(value) = &field.value {
                    expr(value, out);
                }
            }
        }
        ExprKind::Lit(_)
        | ExprKind::Return(None)
        | ExprKind::Break { value: None, .. }
        | ExprKind::Continue { .. } => {}
    }
}
