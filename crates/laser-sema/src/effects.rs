//! Least fixpoint summaries preserve recursion and declaration boundaries.
//! @ref LLP 0001.002#9-effects-and-capabilities — private inference, public contracts
use crate::{check::Checker, tables::*, types::*};
use laser_core::{Diagnostic, Rewrite, RewriteEdit};
use std::collections::HashMap;
impl Checker<'_> {
    pub fn finish_effects(&mut self) {
        let mut inferred = self.direct.clone();
        let mut uses = self.required.clone();
        let mut defs = self.tables.fn_sigs.keys().copied().collect::<Vec<_>>();
        defs.sort();
        loop {
            let mut changed = false;
            for d in &defs {
                let mut row = inferred.get(d).cloned().unwrap_or_default();
                let mut caps = uses.get(d).cloned().unwrap_or_default();
                for edge in self.calls.get(d).into_iter().flatten() {
                    if let Some(sig) = self.tables.fn_sigs.get(&edge.callee) {
                        let callrow = if sig.effects_declared {
                            &sig.effects
                        } else {
                            inferred.get(&edge.callee).unwrap_or(&sig.effects)
                        };
                        row = row.union(&instantiate_row(callrow, &edge.effect_args));
                        let required = if sig.uses_declared {
                            &sig.uses
                        } else {
                            uses.get(&edge.callee).unwrap_or(&sig.uses)
                        };
                        for cap in required {
                            if !edge.provided.contains(cap) && !caps.contains(cap) {
                                caps.push(cap.clone());
                            }
                        }
                    }
                }
                caps.sort();
                caps.dedup();
                if inferred.get(d) != Some(&row) {
                    inferred.insert(*d, row);
                    changed = true;
                }
                if uses.get(d) != Some(&caps) {
                    uses.insert(*d, caps);
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        for d in defs {
            let info = self.tables.def(d).clone();
            let Some(span) = info.span else {
                continue;
            };
            let Some(sig) = self.tables.fn_sigs.get(&d).cloned() else {
                continue;
            };
            let row = inferred.get(&d).cloned().unwrap_or_default();
            let caps = uses.get(&d).cloned().unwrap_or_default();
            self.current = Some(d);
            let missing = row.minus(&sig.effects);
            if info.is_pub && !sig.effects_declared {
                let text = format!(
                    "! {{{}}}",
                    row.effects
                        .iter()
                        .map(|e| e.name())
                        .collect::<Vec<_>>()
                        .join(", ")
                );
                let mut diag = Diagnostic::error(
                    "E_EFFECT_NOT_DECLARED",
                    span,
                    format!("pub signature must declare its effects: {text}"),
                );
                if let Some(insert) = self.fn_insert.get(&d) {
                    diag = diag.with_rewrite(Rewrite {
                        edits: vec![RewriteEdit {
                            span: *insert,
                            text: format!(" {text} "),
                        }],
                        explains: "declare the inferred public effect row".into(),
                    });
                }
                self.diags.push(diag);
                self.state(d, ItemState::Invalid);
            } else if sig.effects_declared
                && (!missing.is_empty() || row.vars.iter().any(|v| !sig.effects.vars.contains(v)))
            {
                let mut diag = Diagnostic::error(
                    "E_EFFECT_NOT_DECLARED",
                    span,
                    format!(
                        "body requires undeclared effects: {}",
                        missing
                            .iter()
                            .map(|e| e.name())
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                )
                .needs_intent("widening a declared effect contract requires intent");
                for edge in self.calls.get(&d).into_iter().flatten() {
                    if let Some(callee) = self.tables.fn_sigs.get(&edge.callee) {
                        let effects = if callee.effects_declared {
                            &callee.effects
                        } else {
                            inferred.get(&edge.callee).unwrap_or(&callee.effects)
                        };
                        for effect in &missing {
                            if effects.contains(*effect) {
                                diag = diag.with_related(
                                    edge.span,
                                    format!(
                                        "call to {} contributes {}",
                                        self.tables.def(edge.callee).name,
                                        effect.name()
                                    ),
                                );
                            }
                        }
                    }
                }
                self.diags.push(diag);
                self.state(d, ItemState::Invalid);
            }
            if !sig.effects_declared {
                if let Some(s) = self.tables.fn_sigs.get_mut(&d) {
                    s.effects = row.clone();
                }
            }
            let missing_caps = caps
                .iter()
                .filter(|c| !sig.uses.contains(c))
                .cloned()
                .collect::<Vec<_>>();
            if info.is_pub && !missing_caps.is_empty() {
                self.error(
                    "E_EFFECT_NOT_DECLARED",
                    span,
                    format!(
                        "pub signature must declare uses {}",
                        missing_caps.join(", ")
                    ),
                );
            }
            if info.kind == DefKind::Test || self.tables.main == Some(d) || sig.uses_declared {
                for cap in self.required.get(&d).cloned().unwrap_or_default() {
                    if !sig.uses.contains(&cap) {
                        self.error(
                            "E_CAPABILITY_NOT_PROVIDED",
                            span,
                            format!("capability {cap} must be provided from Caps"),
                        );
                    }
                }
            }
            if !sig.uses_declared && !info.is_pub {
                if let Some(s) = self.tables.fn_sigs.get_mut(&d) {
                    s.uses = caps.clone();
                }
            }
            for edge in self.calls.get(&d).cloned().unwrap_or_default() {
                let required = self
                    .tables
                    .fn_sigs
                    .get(&edge.callee)
                    .map(|s| {
                        if s.uses_declared {
                            s.uses.clone()
                        } else {
                            uses.get(&edge.callee).cloned().unwrap_or_default()
                        }
                    })
                    .unwrap_or_default();
                for cap in required {
                    let ambient = if sig.uses_declared || info.is_pub {
                        sig.uses.contains(&cap)
                    } else if info.kind == DefKind::Test || self.tables.main == Some(d) {
                        false
                    } else {
                        caps.contains(&cap)
                    };
                    if !edge.provided.contains(&cap) && !ambient {
                        self.error("E_CAPABILITY_NOT_PROVIDED",edge.span,format!("{} requires capability {cap}; provide it lexically or declare uses {cap}",self.tables.def(edge.callee).name));
                    }
                }
            }
        }
        for (node, d) in self.closure_functions.clone() {
            if let Some(c) = self.tables.closures.get_mut(&node) {
                c.effects = inferred.get(&d).cloned().unwrap_or_default();
            }
            if let Some(Ty::Fn { effects, .. }) = self.tables.types.get_mut(&node) {
                *effects = inferred.get(&d).cloned().unwrap_or_default();
            }
        }
        for (local, node) in self.closure_origins.clone() {
            if let Some(c) = self.tables.closures.get(&node) {
                if let Some(Ty::Fn { effects, .. }) = self.tables.def_types.get_mut(&local) {
                    *effects = c.effects.clone();
                }
            }
        }
        for (node, res) in self.tables.resolutions.clone() {
            let def = match res {
                Res::Def(d) | Res::SelfValue(d) => d,
                Res::Primitive => continue,
            };
            let row = self
                .tables
                .fn_sigs
                .get(&def)
                .map(|s| s.effects.clone())
                .or_else(|| match self.tables.def_types.get(&def) {
                    Some(Ty::Fn { effects, .. }) => Some(effects.clone()),
                    _ => None,
                });
            if let (Some(row), Some(Ty::Fn { effects, .. })) =
                (row, self.tables.types.get_mut(&node))
            {
                *effects = row;
            }
        }
        for (node, want, owner, span) in self.effect_checks.clone() {
            if let Some(Ty::Fn { effects, .. }) = self.tables.ty(node) {
                let missing = effects.minus(&want);
                if !missing.is_empty() {
                    let names = missing
                        .iter()
                        .map(|e| e.name())
                        .collect::<Vec<_>>()
                        .join(", ");
                    self.current = Some(owner);
                    self.error(
                        "E_EFFECT_NOT_DECLARED",
                        span,
                        format!("callback type does not allow effects: {names}"),
                    );
                }
            }
        }
        self.current = None;
    }
    pub fn finish_states(&mut self) {
        loop {
            let mut changed = false;
            let mut changes = HashMap::new();
            for (caller, edges) in &self.calls {
                let state = self
                    .tables
                    .item_states
                    .get(caller)
                    .copied()
                    .unwrap_or(ItemState::Complete);
                if state == ItemState::Invalid {
                    continue;
                }
                for e in edges {
                    match self.tables.item_states.get(&e.callee) {
                        Some(ItemState::Invalid) => {
                            changes.insert(*caller, ItemState::Invalid);
                        }
                        Some(ItemState::Incomplete) if state == ItemState::Complete => {
                            changes.entry(*caller).or_insert(ItemState::Incomplete);
                        }
                        _ => {}
                    }
                }
            }
            for (_, child) in &self.closure_functions {
                if self.tables.item_states.get(child) == Some(&ItemState::Invalid) {
                    if let Some(parent) = self.tables.def(*child).parent {
                        changes.insert(parent, ItemState::Invalid);
                    }
                }
            }
            for (d, s) in changes {
                if self.tables.item_states.get(&d) != Some(&s) {
                    self.state(d, s);
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
    }
}

pub(crate) fn instantiate_row(row: &EffectSet, args: &HashMap<DefId, EffectSet>) -> EffectSet {
    let mut result = EffectSet {
        effects: row.effects.clone(),
        vars: vec![],
    };
    for v in &row.vars {
        if let Some(row) = args.get(v) {
            result = result.union(row);
        } else {
            result.vars.push(*v);
        }
    }
    result
}
