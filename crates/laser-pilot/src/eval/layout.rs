//! Load-time lexical addresses; unchecked fixtures and session captures retain named frames.
//! @ref LLP 0007#pilot-call-representation--2026-10-23 — P57 resolves a checked binding once
use crate::place::FrameLayout;
use laser_core::NodeId;
use laser_sema::{DefId, Res, Tables};
use laser_syntax::ast::*;
use std::{collections::HashMap, sync::Arc};

#[derive(Clone, Copy)]
pub(super) struct Slot {
    pub scope: NodeId,
    pub index: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ghost_slots_are_distinct_when_enabled_and_absent_when_erased() {
        let source =
            include_str!("../../../../tests/conformance/specification/ghost_property_slots.lsr");
        let mut diags = laser_core::diag::Diagnostics::new();
        let (file, _) = laser_syntax::parse_file(laser_core::FileId(0), source, 0, &mut diags);
        let files = [file];
        let tables = laser_sema::check_package(&files, &mut diags);
        assert!(!diags.has_errors(), "{:?}", diags.items);
        let erased = Layouts::new(&files, &tables, false);
        let enabled = Layouts::new(&files, &tables, true);
        let mut slots = std::collections::HashSet::new();
        for (index, def) in tables.defs.iter().enumerate() {
            if def.kind != laser_sema::tables::DefKind::Local {
                continue;
            }
            let slot = enabled.bindings[index].expect("each enabled local has a slot");
            assert!(
                slots.insert((slot.scope, slot.index)),
                "locals must not collide"
            );
            if tables.ghost_bindings.contains(&DefId(index as u32)) {
                assert!(erased.bindings[index].is_none(), "erased ghost has no slot");
            } else {
                assert!(erased.bindings[index].is_some());
            }
        }
        assert_eq!(slots.len(), 3);
    }
}
#[derive(Default)]
pub(super) struct Layouts {
    pub frames: HashMap<NodeId, Arc<FrameLayout>>,
    pub bindings: Vec<Option<Slot>>,
    ghost: bool,
}
impl Layouts {
    pub fn new(files: &[File], tables: &Tables, ghost: bool) -> Self {
        let mut layouts = Self {
            bindings: vec![None; tables.defs.len()],
            ghost,
            ..Self::default()
        };
        for file in files {
            for item in &file.items {
                layouts.item(item, tables);
            }
        }
        layouts
    }
    fn add(&mut self, id: NodeId, names: Vec<(String, Option<DefId>)>) {
        let layout = Arc::new(FrameLayout::new(id, names.iter().map(|(n, _)| n.clone())));
        for (name, def) in names {
            if let Some(def) = def {
                self.bindings[def.0 as usize] = Some(Slot {
                    scope: id,
                    index: layout.index(&name).unwrap(),
                });
            }
        }
        self.frames.insert(id, layout);
    }
    fn ident(name: &Ident, tables: &Tables) -> (String, Option<DefId>) {
        let def = match tables.res(name.id) {
            Some(Res::Def(d) | Res::SelfValue(d)) => Some(d),
            _ => None,
        };
        (name.name.clone(), def)
    }
    fn pattern(p: &Pattern, tables: &Tables, names: &mut Vec<(String, Option<DefId>)>) {
        match &p.kind {
            PatternKind::Binding { name, sub } => {
                names.push(Self::ident(name, tables));
                if let Some(sub) = sub {
                    Self::pattern(sub, tables, names);
                }
            }
            PatternKind::Tuple(ps) | PatternKind::TupleStruct { fields: ps, .. } => {
                for p in ps {
                    Self::pattern(p, tables, names);
                }
            }
            PatternKind::Record { fields, .. } => {
                for f in fields {
                    if let Some(p) = &f.pat {
                        Self::pattern(p, tables, names);
                    } else {
                        names.push(Self::ident(&f.name, tables));
                    }
                }
            }
            _ => {}
        }
    }
    fn item(&mut self, item: &Item, tables: &Tables) {
        match &item.kind {
            ItemKind::Fn(decl) => {
                let mut names: Vec<_> = decl
                    .params
                    .iter()
                    .map(|p| Self::ident(&p.name, tables))
                    .collect();
                if let Some(param) = &decl.self_param {
                    let def = match tables.res(param.id) {
                        Some(Res::Def(d) | Res::SelfValue(d)) => Some(d),
                        _ => None,
                    };
                    names.push(("self".into(), def));
                }
                names.extend(decl.uses.iter().map(|n| Self::ident(n, tables)));
                names.push(("Self".into(), None));
                self.add(decl.name.id, names);
                if let FnBody::Block(b) = &decl.body {
                    self.body(b, tables);
                }
                for e in decl
                    .requires
                    .iter()
                    .chain(&decl.ensures)
                    .chain(decl.decreases.iter())
                {
                    self.expression(e, tables);
                }
            }
            ItemKind::Test(t) => self.body(&t.body, tables),
            ItemKind::Const(c) => self.expression(&c.value, tables),
            ItemKind::Impl(i) => {
                for item in &i.items {
                    if let ImplItem::Fn(item) = item {
                        self.item(item, tables);
                    }
                }
            }
            _ => {}
        }
    }
    fn block(&mut self, b: &Block, tables: &Tables) {
        if self.frames.contains_key(&b.id) {
            return;
        }
        let mut names = vec![];
        for s in &b.stmts {
            match &s.kind {
                // @ref LLP 0007#specification-follow-up--2026-10-24 — P63 erasure must not reserve ghost slots
                StmtKind::Let { pat, ghost, .. } if !ghost || self.ghost => {
                    Self::pattern(pat, tables, &mut names)
                }
                StmtKind::Using { name, .. } => names.push(Self::ident(name, tables)),
                StmtKind::Region { name, body } => {
                    self.add(s.id, vec![Self::ident(name, tables)]);
                    self.block(body, tables);
                }
                StmtKind::Provide { bindings, body } => {
                    self.add(
                        s.id,
                        bindings
                            .iter()
                            .map(|b| Self::ident(&b.name, tables))
                            .collect(),
                    );
                    self.block(body, tables);
                }
                _ => {}
            }
        }
        self.add(b.id, names);
    }
    fn body(&mut self, b: &Block, tables: &Tables) {
        self.block(b, tables);
        super::contracts::visit_block(b, &mut |e| self.node(e, tables));
    }
    fn expression(&mut self, e: &Expr, tables: &Tables) {
        super::contracts::visit(e, &mut |e| self.node(e, tables));
    }
    fn node(&mut self, e: &Expr, tables: &Tables) {
        match &e.kind {
            ExprKind::If { then, .. } => self.block(then, tables),
            ExprKind::Block(b)
            | ExprKind::Async(b)
            | ExprKind::Unsafe(b)
            | ExprKind::While { body: b, .. }
            | ExprKind::Loop { body: b, .. } => self.block(b, tables),
            ExprKind::For { pat, body, .. } => {
                let mut names = vec![];
                Self::pattern(pat, tables, &mut names);
                self.add(pat.id, names);
                self.block(body, tables);
            }
            ExprKind::Match { arms, .. } => {
                for arm in arms {
                    let mut names = vec![];
                    Self::pattern(&arm.pat, tables, &mut names);
                    self.add(arm.pat.id, names);
                }
            }
            _ => {}
        }
    }
}
