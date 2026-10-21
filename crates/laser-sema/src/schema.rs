//! Eligibility of the JSON data contract, independent of codec implementation.
//! @ref LLP 0001.002#13-data-and-schemas — only owned, structurally representable data
use crate::{check::Checker, infer::substitute, tables::*, types::*};
use laser_syntax::ast::Form;
use std::collections::HashSet;

impl Checker<'_> {
    pub(crate) fn has_schema(&self, ty: &Ty, seen: &mut HashSet<DefId>) -> bool {
        match ty {
            Ty::Error | Ty::Infer(_) | Ty::Never => true,
            Ty::Bool | Ty::Int(_) | Ty::Float(_) | Ty::Str | Ty::Bytes | Ty::Unit => true,
            Ty::Param(d) => self
                .tables
                .bounds
                .get(d)
                .is_some_and(|bs| bs.iter().any(|b| b == "Schema")),
            Ty::Tuple(ts) => ts.iter().all(|t| self.has_schema(t, seen)),
            Ty::Array(_, elem) => self.has_schema(elem, seen),
            Ty::Adt { def, args } => {
                let info = self.tables.def(*def);
                if self.capability(ty) || info.kind == DefKind::Resource {
                    return false;
                }
                if info.span.is_none() {
                    return match info.name.as_str() {
                        "Option" | "Patch" | "List" | "Frozen" | "Set" | "HashSet" => {
                            args.len() == 1 && self.has_schema(&args[0], seen)
                        }
                        "Map" | "HashMap" | "Result" => {
                            args.len() == 2 && args.iter().all(|t| self.has_schema(t, seen))
                        }
                        _ => false,
                    };
                }
                if !self
                    .tables
                    .derives
                    .get(def)
                    .is_some_and(|ds| ds.iter().any(|d| d == "Schema"))
                {
                    return false;
                }
                if !seen.insert(*def) {
                    return true;
                }
                let vars = self
                    .tables
                    .generics
                    .get(def)
                    .into_iter()
                    .flatten()
                    .copied()
                    .zip(args.iter().cloned())
                    .collect();
                let good = self
                    .tables
                    .newtype_inners
                    .get(def)
                    .is_none_or(|t| self.has_schema(&substitute(t, &vars), seen))
                    && self
                        .tables
                        .fields
                        .get(def)
                        .into_iter()
                        .flatten()
                        .all(|(_, t)| self.has_schema(&substitute(t, &vars), seen))
                    && self
                        .tables
                        .variants
                        .get(def)
                        .into_iter()
                        .flatten()
                        .all(|(_, ts)| {
                            ts.iter()
                                .all(|t| self.has_schema(&substitute(t, &vars), seen))
                        });
                seen.remove(def);
                good
            }
            _ => false,
        }
    }
}

impl Checker<'_> {
    pub(crate) fn immutable_refinement_input(&self, ty: &Ty, seen: &mut HashSet<DefId>) -> bool {
        match ty {
            Ty::Bool | Ty::Int(_) | Ty::Float(_) | Ty::Str | Ty::Bytes | Ty::Unit | Ty::Error => {
                true
            }
            Ty::Tuple(ts) => ts.iter().all(|t| self.immutable_refinement_input(t, seen)),
            Ty::Array(_, elem) => self.immutable_refinement_input(elem, seen),
            Ty::Adt { def, args } => {
                let info = self.tables.def(*def);
                if self.capability(ty)
                    || info.kind == DefKind::Resource
                    || info.form == Some(Form::Object)
                    || matches!(info.name.as_str(), "Handle" | "Future")
                {
                    return false;
                }
                if !seen.insert(*def) {
                    return true;
                }
                let vars = self
                    .tables
                    .generics
                    .get(def)
                    .into_iter()
                    .flatten()
                    .copied()
                    .zip(args.iter().cloned())
                    .collect();
                let good = args
                    .iter()
                    .all(|t| self.immutable_refinement_input(t, seen))
                    && self.tables.newtype_inners.get(def).is_none_or(|t| {
                        self.immutable_refinement_input(&substitute(t, &vars), seen)
                    })
                    && self
                        .tables
                        .fields
                        .get(def)
                        .into_iter()
                        .flatten()
                        .all(|(_, t)| self.immutable_refinement_input(&substitute(t, &vars), seen))
                    && self
                        .tables
                        .variants
                        .get(def)
                        .into_iter()
                        .flatten()
                        .all(|(_, ts)| {
                            ts.iter().all(|t| {
                                self.immutable_refinement_input(&substitute(t, &vars), seen)
                            })
                        });
                seen.remove(def);
                good
            }
            _ => false,
        }
    }
}
