//! Build roots differ from test roots: only main's closure needs native code.

use super::{STy, walk, walk_block};
use laser_sema::{DefId, DefKind, Res, Tables};
use laser_syntax::ast::{self, FnBody, ImplItem, ItemKind};
use std::collections::{HashMap, HashSet};

// @ref LLP 0007#first-native-path--2026-10-22 — build checks the package but lowers only main's closure
pub(crate) fn from_main(files: &[ast::File], tables: &Tables) -> Vec<ast::File> {
    let mut functions = HashMap::new();
    let mut constants = HashMap::new();
    for item in files.iter().flat_map(|f| &f.items) {
        match &item.kind {
            ItemKind::Fn(f) => {
                if let Some(d) = definition(item, tables) {
                    functions.insert(d, f);
                }
            }
            ItemKind::Const(c) => {
                if let Some(d) = definition(item, tables) {
                    constants.insert(d, &c.value);
                }
            }
            ItemKind::Impl(im) => {
                for member in &im.items {
                    if let ImplItem::Fn(item) = member {
                        if let (Some(d), ItemKind::Fn(f)) = (definition(item, tables), &item.kind) {
                            functions.insert(d, f);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    let mut pending: Vec<_> = tables.main.into_iter().collect();
    let mut reached = HashSet::new();
    while let Some(def) = pending.pop() {
        if !reached.insert(def) {
            continue;
        }
        if let Some(sig) = tables.fn_sigs.get(&def) {
            for (_, _, ty) in &sig.params {
                types(ty, &mut pending);
            }
            types(&sig.ret, &mut pending);
        }
        if let Some(ty) = tables
            .method_receivers
            .get(&def)
            .or_else(|| tables.def_types.get(&def))
        {
            types(ty, &mut pending);
        }
        for (_, ty) in tables.fields.get(&def).into_iter().flatten() {
            types(ty, &mut pending);
        }
        for (_, payload) in tables.variants.get(&def).into_iter().flatten() {
            for ty in payload {
                types(ty, &mut pending);
            }
        }
        if tables.def(def).kind == DefKind::Variant {
            pending.extend(tables.def(def).parent);
        }
        if let Some(value) = constants.get(&def) {
            walk(value, &mut |e| {
                if let Some(ty) = tables.ty(e.id) {
                    types(ty, &mut pending);
                }
                if let Some(Res::Def(d)) = tables.res(e.id) {
                    pending.push(d);
                }
            });
        }
        if let Some(f) = functions.get(&def) {
            let mut expr = |e: &ast::Expr| {
                if let Some(ty) = tables.ty(e.id) {
                    types(ty, &mut pending);
                }
                pending.extend(
                    tables
                        .callables
                        .get(&e.id)
                        .into_iter()
                        .flatten()
                        .map(|c| c.sig.def),
                );
                pending.extend(tables.methods.get(&e.id).map(|m| m.fn_def));
                pending.extend(tables.try_conversions.get(&e.id).copied());
                if let Some(Res::Def(d)) = tables.res(e.id) {
                    pending.push(d);
                }
            };
            for clause in f.requires.iter().chain(&f.ensures) {
                walk(clause, &mut expr);
            }
            if let FnBody::Block(b) = &f.body {
                walk_block(b, &mut expr);
            }
        }
    }
    let keep = |item: &ast::Item| definition(item, tables).is_some_and(|d| reached.contains(&d));
    let mut selected = files.to_vec();
    for file in &mut selected {
        file.items.retain_mut(|item| match &mut item.kind {
            ItemKind::Test(_) => false,
            ItemKind::Impl(im) => {
                im.items.retain(|member| match member {
                    ImplItem::Fn(item) | ImplItem::Type(item) => keep(item),
                    ImplItem::AssocType(..) => false,
                });
                !im.items.is_empty()
            }
            _ => keep(item),
        });
    }
    selected
}

fn definition(item: &ast::Item, tables: &Tables) -> Option<DefId> {
    match tables
        .res(item.id)
        .or_else(|| item.name().and_then(|n| tables.res(n.id)))
    {
        Some(Res::Def(d)) => Some(d),
        _ => None,
    }
}

fn types(ty: &STy, pending: &mut Vec<DefId>) {
    match ty {
        STy::Adt { def, args } => {
            pending.push(*def);
            for ty in args {
                types(ty, pending);
            }
        }
        STy::Tuple(ts) => ts.iter().for_each(|ty| types(ty, pending)),
        STy::Array(_, ty) | STy::View { elem: ty, .. } | STy::Region { inner: ty, .. } => {
            types(ty, pending);
        }
        STy::Fn { params, ret, .. } => {
            params.iter().for_each(|ty| types(ty, pending));
            types(ret, pending);
        }
        _ => {}
    }
}
