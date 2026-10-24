//! One structural preorder for parsed nodes, including nodes in template holes.

use crate::ast::*;
use laser_core::NodeId;

type Visit<'a> = &'a mut dyn FnMut(&mut NodeId);

pub(crate) fn file(f: &mut File, v: Visit<'_>) {
    v(&mut f.id);
    if let Some(a) = &mut f.profile {
        attr(a, v);
    }
    for i in &mut f.items {
        item(i, v);
    }
}
fn ident(i: &mut Ident, v: Visit<'_>) {
    v(&mut i.id);
}
fn path(p: &mut Path, v: Visit<'_>) {
    v(&mut p.id);
    for s in &mut p.segments {
        ident(&mut s.name, v);
        for t in &mut s.args {
            ty(t, v);
        }
    }
}
fn attr(a: &mut Attr, v: Visit<'_>) {
    v(&mut a.id);
    ident(&mut a.name, v);
    for arg in &mut a.args {
        if let AttrArg::Ident(i) = arg {
            ident(i, v);
        }
    }
}
fn generics(gs: &mut [GenericParam], v: Visit<'_>) {
    for g in gs {
        v(&mut g.id);
        ident(&mut g.name, v);
        for p in &mut g.bounds {
            path(p, v);
        }
    }
}
fn effects(e: &mut EffectRow, v: Visit<'_>) {
    v(&mut e.id);
    for i in &mut e.effects {
        ident(i, v);
    }
    for i in &mut e.plus {
        ident(i, v);
    }
}
fn fields(fs: &mut [Field], v: Visit<'_>) {
    for f in fs {
        v(&mut f.id);
        ident(&mut f.name, v);
        ty(&mut f.ty, v);
    }
}
fn type_decl(t: &mut TypeDecl, v: Visit<'_>) {
    ident(&mut t.name, v);
    generics(&mut t.generics, v);
    match &mut t.def {
        TypeDef::Record(fs) => fields(fs, v),
        TypeDef::Alias(t) => ty(t, v),
        TypeDef::Projection { source, fields } | TypeDef::Patch { source, fields } => {
            path(source, v);
            for field in fields {
                v(&mut field.id);
                ident(&mut field.name, v);
                if let Some(target) = &mut field.target {
                    ident(target, v);
                }
            }
        }
        TypeDef::Opaque => {}
    }
}
fn item(i: &mut Item, v: Visit<'_>) {
    v(&mut i.id);
    for a in &mut i.attrs {
        attr(a, v);
    }
    match &mut i.kind {
        ItemKind::Fn(f) => {
            ident(&mut f.name, v);
            generics(&mut f.generics, v);
            if let Some(s) = &mut f.self_param {
                v(&mut s.id);
            }
            for p in &mut f.params {
                v(&mut p.id);
                for a in &mut p.attrs {
                    attr(a, v);
                }
                ident(&mut p.name, v);
                ty(&mut p.ty, v);
            }
            if let Some(t) = &mut f.ret {
                ty(t, v);
            }
            if let Some(e) = &mut f.effects {
                effects(e, v);
            }
            for i in &mut f.uses {
                ident(i, v);
            }
            for e in &mut f.requires {
                expr(e, v);
            }
            if let Some(e) = &mut f.decreases {
                expr(e, v);
            }
            for e in &mut f.ensures {
                expr(e, v);
            }
            if let FnBody::Block(b) = &mut f.body {
                block(b, v);
            }
        }
        ItemKind::Type(t) => type_decl(t, v),
        ItemKind::Enum(e) => {
            ident(&mut e.name, v);
            generics(&mut e.generics, v);
            for variant in &mut e.variants {
                v(&mut variant.id);
                ident(&mut variant.name, v);
                match &mut variant.payload {
                    VariantPayload::Unit => {}
                    VariantPayload::Tuple(ts) => {
                        for t in ts {
                            ty(t, v);
                        }
                    }
                    VariantPayload::Record(fs) => fields(fs, v),
                }
            }
        }
        ItemKind::Trait(t) => {
            ident(&mut t.name, v);
            generics(&mut t.generics, v);
            for p in &mut t.supertraits {
                path(p, v);
            }
            for i in &mut t.items {
                match i {
                    TraitItem::Fn(i) | TraitItem::Type(i) => item(i, v),
                    TraitItem::AssocType(i) => ident(i, v),
                }
            }
        }
        ItemKind::Impl(i) => {
            generics(&mut i.generics, v);
            if let Some(p) = &mut i.trait_ {
                path(p, v);
            }
            ty(&mut i.for_type, v);
            for i in &mut i.items {
                match i {
                    ImplItem::Fn(i) | ImplItem::Type(i) => item(i, v),
                    ImplItem::AssocType(i, t) => {
                        ident(i, v);
                        ty(t, v);
                    }
                }
            }
        }
        ItemKind::Resource(r) => {
            ident(&mut r.name, v);
            generics(&mut r.generics, v);
            fields(&mut r.fields, v);
            for i in &mut r.signatures {
                item(i, v);
            }
        }
        ItemKind::Const(c) => {
            ident(&mut c.name, v);
            if let Some(t) = &mut c.ty {
                ty(t, v);
            }
            expr(&mut c.value, v);
        }
        ItemKind::Import(i) => {
            for n in &mut i.module {
                ident(n, v);
            }
            match &mut i.kind {
                ImportKind::Names(ns) => {
                    for n in ns {
                        ident(n, v);
                    }
                }
                ImportKind::Alias(n) => ident(n, v),
            }
        }
        ItemKind::Test(t) => block(&mut t.body, v),
    }
}
fn ty(t: &mut Type, v: Visit<'_>) {
    v(&mut t.id);
    match &mut t.kind {
        TypeKind::Path(p) => path(p, v),
        TypeKind::View { elem, .. } | TypeKind::Array { elem, .. } | TypeKind::Newtype(elem) => {
            ty(elem, v)
        }
        TypeKind::Tuple(ts) => {
            for t in ts {
                ty(t, v);
            }
        }
        TypeKind::Fn {
            params,
            ret,
            effects: row,
            uses,
            ..
        } => {
            for t in params {
                ty(t, v);
            }
            if let Some(t) = ret {
                ty(t, v);
            }
            if let Some(row) = row {
                effects(row, v);
            }
            if let Some(uses) = uses {
                for cap in uses {
                    ident(cap, v);
                }
            }
        }
        TypeKind::Region { inner, region }
        | TypeKind::At {
            inner,
            name: region,
        } => {
            ty(inner, v);
            ident(region, v);
        }
        TypeKind::Refined { inner, pred } => {
            ty(inner, v);
            expr(pred, v);
        }
    }
}
fn block(b: &mut Block, v: Visit<'_>) {
    v(&mut b.id);
    for s in &mut b.stmts {
        v(&mut s.id);
        match &mut s.kind {
            StmtKind::Let {
                pat, ty: t, init, ..
            } => {
                pattern(pat, v);
                if let Some(t) = t {
                    ty(t, v);
                }
                expr(init, v);
            }
            StmtKind::Using { name, init } => {
                ident(name, v);
                expr(init, v);
            }
            StmtKind::Provide { bindings, body } => {
                for b in bindings {
                    v(&mut b.id);
                    expr(&mut b.value, v);
                    ident(&mut b.name, v);
                }
                block(body, v);
            }
            StmtKind::Region { name, body } => {
                ident(name, v);
                block(body, v);
            }
            StmtKind::Assign { target, value, .. } => {
                expr(target, v);
                expr(value, v);
            }
            StmtKind::Assert { cond, message } => {
                expr(cond, v);
                if let Some(e) = message {
                    expr(e, v);
                }
            }
            StmtKind::Expr(e) => expr(e, v),
        }
    }
}
fn expr(e: &mut Expr, v: Visit<'_>) {
    v(&mut e.id);
    match &mut e.kind {
        ExprKind::Lit(_) => {}
        ExprKind::Template(parts) => {
            for p in parts {
                if let TemplatePart::Expr(e) = p {
                    expr(e, v);
                }
            }
        }
        ExprKind::Path(p) => path(p, v),
        ExprKind::Field { base, name } => {
            expr(base, v);
            ident(name, v);
        }
        ExprKind::Index { base, index } => {
            expr(base, v);
            expr(index, v);
        }
        ExprKind::Call { callee, args } => {
            expr(callee, v);
            for e in args {
                expr(e, v);
            }
        }
        ExprKind::MethodCall {
            receiver,
            method,
            turbofish,
            args,
        } => {
            expr(receiver, v);
            ident(method, v);
            for t in turbofish {
                ty(t, v);
            }
            for e in args {
                expr(e, v);
            }
        }
        ExprKind::Record { path: p, fields } => {
            path(p, v);
            for f in fields {
                v(&mut f.id);
                ident(&mut f.name, v);
                if let Some(e) = &mut f.value {
                    expr(e, v);
                }
            }
        }
        ExprKind::RecordUpdate { base, fields } => {
            expr(base, v);
            for f in fields {
                v(&mut f.id);
                ident(&mut f.name, v);
                if let Some(e) = &mut f.value {
                    expr(e, v);
                }
            }
        }
        ExprKind::Tuple(es) | ExprKind::List(es) => {
            for e in es {
                expr(e, v);
            }
        }
        ExprKind::Unary { expr: e, .. } | ExprKind::Try(e) | ExprKind::Await(e) => expr(e, v),
        ExprKind::Binary { lhs, rhs, .. } => {
            expr(lhs, v);
            expr(rhs, v);
        }
        ExprKind::Range { lo, hi, .. } => {
            expr(lo, v);
            expr(hi, v);
        }
        ExprKind::Cast { expr: e, ty: t } => {
            expr(e, v);
            ty(t, v);
        }
        ExprKind::Block(b) | ExprKind::Async(b) | ExprKind::Unsafe(b) => block(b, v),
        ExprKind::If { cond, then, else_ } => {
            expr(cond, v);
            block(then, v);
            if let Some(e) = else_ {
                expr(e, v);
            }
        }
        ExprKind::Match { scrutinee, arms } => {
            expr(scrutinee, v);
            for arm in arms {
                v(&mut arm.id);
                pattern(&mut arm.pat, v);
                if let Some(e) = &mut arm.guard {
                    expr(e, v);
                }
                expr(&mut arm.body, v);
            }
        }
        ExprKind::For {
            label,
            pat,
            iter,
            spec,
            body,
        } => {
            if let Some(i) = label {
                ident(i, v);
            }
            pattern(pat, v);
            expr(iter, v);
            loop_spec(spec, v);
            block(body, v);
        }
        ExprKind::While {
            label,
            cond,
            spec,
            body,
        } => {
            if let Some(i) = label {
                ident(i, v);
            }
            expr(cond, v);
            loop_spec(spec, v);
            block(body, v);
        }
        ExprKind::Loop { label, body } => {
            if let Some(i) = label {
                ident(i, v);
            }
            block(body, v);
        }
        ExprKind::Closure { params, body } => {
            for p in params {
                v(&mut p.id);
                ident(&mut p.name, v);
                if let Some(t) = &mut p.ty {
                    ty(t, v);
                }
            }
            expr(body, v);
        }
        ExprKind::Return(value) => {
            if let Some(e) = value {
                expr(e, v);
            }
        }
        ExprKind::Break { label, value } => {
            if let Some(i) = label {
                ident(i, v);
            }
            if let Some(e) = value {
                expr(e, v);
            }
        }
        ExprKind::Continue { label } => {
            if let Some(i) = label {
                ident(i, v);
            }
        }
    }
}
fn pattern(p: &mut Pattern, v: Visit<'_>) {
    v(&mut p.id);
    match &mut p.kind {
        PatternKind::Wild
        | PatternKind::Lit(_)
        | PatternKind::Range { .. }
        | PatternKind::NegativeInt(_) => {}
        PatternKind::Binding { name, sub } => {
            ident(name, v);
            if let Some(p) = sub {
                pattern(p, v);
            }
        }
        PatternKind::Tuple(ps) => {
            for p in ps {
                pattern(p, v);
            }
        }
        PatternKind::Path(p) => path(p, v),
        PatternKind::TupleStruct { path: p, fields } => {
            path(p, v);
            for p in fields {
                pattern(p, v);
            }
        }
        PatternKind::Record {
            path: p, fields, ..
        } => {
            if let Some(p) = p {
                path(p, v);
            }
            for f in fields {
                v(&mut f.id);
                ident(&mut f.name, v);
                if let Some(p) = &mut f.pat {
                    pattern(p, v);
                }
            }
        }
    }
}

fn loop_spec(spec: &mut LoopSpec, v: Visit<'_>) {
    for e in &mut spec.invariants {
        expr(e, v);
    }
    if let Some(e) = &mut spec.decreases {
        expr(e, v);
    }
}
