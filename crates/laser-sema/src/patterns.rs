//! Pattern typing and conservative constructor coverage.
//! @ref LLP 0001.002#5-expressions-and-statements — guards do not prove coverage
use crate::{check::Checker, infer::substitute, tables::*, types::*};
use laser_core::Span;
use laser_syntax::ast::*;
use std::collections::{HashMap, HashSet};
impl Checker<'_> {
    pub fn pattern(&mut self, p: &Pattern, ty: &Ty, mutable: bool) {
        let ty = self.infer.resolve(ty);
        match &p.kind {
            PatternKind::Wild => {
                if !self.pattern_view && self.accountable(&ty) {
                    self.error(
                        "E_RESOURCE_UNCLOSED",
                        p.span,
                        "wildcard discards an accountable resource",
                    );
                }
            }
            PatternKind::Binding { name, sub } => {
                let d = self.bind(
                    name,
                    DefKind::Local,
                    ty.clone(),
                    mutable,
                    self.pattern_view.then_some(ParamMode::Default),
                );
                self.tables.resolutions.insert(p.id, Res::Def(d));
                if self.accountable(&ty) && !self.pattern_view {
                    self.register_resource(d, &ty);
                }
                if let Some(sub) = sub {
                    self.pattern(sub, &ty, mutable);
                }
            }
            PatternKind::Lit(l) => {
                let t = self.literal(l, Some(&ty), p.span);
                self.expect(&t, &ty, p.span);
            }
            // `-1` in a pattern: a literal of the scrutinee's signed integer type.
            PatternKind::NegativeInt(n) => {
                if !matches!(&ty, Ty::Int(k) if k.is_signed() && *n <= k.range().0.unsigned_abs())
                    && !ty.is_error()
                {
                    self.error(
                        "E_TYPE_MISMATCH",
                        p.span,
                        format!("negative integer pattern cannot match {}", self.show(&ty)),
                    );
                }
            }
            PatternKind::Range { .. } => {
                if !matches!(ty, Ty::Int(_) | Ty::Error) {
                    self.error(
                        "E_TYPE_MISMATCH",
                        p.span,
                        format!("integer range pattern cannot match {}", self.show(&ty)),
                    );
                }
            }
            PatternKind::Tuple(ps) => {
                let ts = match &ty {
                    Ty::Tuple(ts) => ts.clone(),
                    Ty::Unit if ps.is_empty() => vec![],
                    _ => {
                        self.error(
                            "E_TYPE_MISMATCH",
                            p.span,
                            format!("tuple pattern cannot match {}", self.show(&ty)),
                        );
                        vec![]
                    }
                };
                self.arity(ts.len(), ps.len(), p.span);
                for (n, p) in ps.iter().enumerate() {
                    self.pattern(p, ts.get(n).unwrap_or(&Ty::Error), mutable);
                }
            }
            PatternKind::Path(path) => {
                let fields = self.pattern_constructor(path, &ty);
                if !fields.is_empty() {
                    self.error(
                        "E_ARITY",
                        p.span,
                        "constructor pattern must bind its payload",
                    );
                }
            }
            PatternKind::TupleStruct { path, fields } => {
                let ts = self.pattern_constructor(path, &ty);
                self.arity(ts.len(), fields.len(), p.span);
                for (n, p) in fields.iter().enumerate() {
                    self.pattern(p, ts.get(n).map(|(_, t)| t).unwrap_or(&Ty::Error), mutable);
                }
            }
            PatternKind::Record { path, fields, rest } => {
                let ts = if let Some(path) = path {
                    self.pattern_constructor(path, &ty)
                } else if let Ty::Adt { def, args } = &ty {
                    let vars = self
                        .tables
                        .generics
                        .get(def)
                        .into_iter()
                        .flatten()
                        .copied()
                        .zip(args.iter().cloned())
                        .collect();
                    self.tables
                        .fields
                        .get(def)
                        .into_iter()
                        .flatten()
                        .map(|(n, t)| (n.clone(), substitute(t, &vars)))
                        .collect()
                } else {
                    self.error(
                        "E_TYPE_MISMATCH",
                        p.span,
                        "record pattern requires a record type",
                    );
                    vec![]
                };
                let mut seen = HashSet::new();
                for f in fields {
                    if !seen.insert(f.name.name.clone()) {
                        self.error(
                            "E_DUPLICATE_DEFINITION",
                            f.span,
                            format!("duplicate pattern field {}", f.name.name),
                        );
                    }
                    let t = ts
                        .iter()
                        .find(|(n, _)| n == &f.name.name)
                        .map(|(_, t)| t.clone())
                        .unwrap_or_else(|| {
                            self.error(
                                "E_UNKNOWN_FIELD",
                                f.span,
                                format!("unknown field {}", f.name.name),
                            );
                            Ty::Error
                        });
                    if let Some(p) = &f.pat {
                        self.pattern(p, &t, mutable);
                    } else {
                        self.pattern(
                            &Pattern {
                                id: f.id,
                                span: f.span,
                                kind: PatternKind::Binding {
                                    name: f.name.clone(),
                                    sub: None,
                                },
                            },
                            &t,
                            mutable,
                        );
                    }
                    self.record(f.id, &t);
                }
                for (n, t) in ts {
                    if !seen.contains(&n) {
                        if *rest && !self.pattern_view && self.accountable(&t) {
                            self.error(
                                "E_RESOURCE_UNCLOSED",
                                p.span,
                                format!("record rest pattern discards accountable field {n}"),
                            );
                        } else if !rest {
                            self.error(
                                "E_MISSING_FIELD",
                                p.span,
                                format!("missing pattern field {n}"),
                            );
                        }
                    }
                }
            }
        }
        self.record(p.id, &ty);
    }
    fn pattern_constructor(&mut self, path: &Path, ty: &Ty) -> Vec<(String, Ty)> {
        let Some(d) = self.resolve_value_path(path) else {
            return vec![];
        };
        let parent = if self.tables.def(d).kind == DefKind::Variant {
            self.tables.def(d).parent.unwrap_or(d)
        } else {
            d
        };
        let (t, vars) = self.instantiate_adt(parent, path, Some(ty));
        self.expect(&t, ty, path.span);
        self.tables
            .fields
            .get(&d)
            .into_iter()
            .flatten()
            .map(|(n, t)| (n.clone(), substitute(t, &vars)))
            .collect()
    }
    pub fn match_expr(
        &mut self,
        scrutinee: &Expr,
        arms: &[Arm],
        expected: Option<&Ty>,
        span: Span,
        discard: bool,
    ) -> Ty {
        let ty = self.expr(scrutinee, None);
        let borrowed = self.place_def(scrutinee).is_some_and(|d| {
            matches!(
                self.tables.def(d).param_mode,
                Some(ParamMode::Default | ParamMode::Read)
            )
        }) || matches!(
            scrutinee.kind,
            ExprKind::Field { .. } | ExprKind::Index { .. }
        );
        if !borrowed {
            self.consume(scrutinee, &ty);
        }
        let mut result = expected.cloned().unwrap_or(Ty::Never);
        let initial = self.flow.clone();
        let mut flows = vec![];

        let mut all_never = !arms.is_empty();
        for arm in arms {
            self.flow = initial.clone();
            self.scopes.push(HashMap::new());
            let old_view = self.pattern_view;
            self.pattern_view = borrowed;
            self.pattern(&arm.pat, &ty, false);
            self.pattern_access(&arm.pat, scrutinee);
            self.pattern_view = old_view;
            if let Some(g) = &arm.guard {
                self.expr(g, Some(&Ty::Bool));
            }
            let t = self.branch_expr(&arm.body, expected, discard);
            result = self.join_types(&result, &t, arm.body.span);
            if !discard {
                self.consume(&arm.body, &t);
            }
            all_never &= t == Ty::Never;
            flows.push(self.flow.clone());
            self.scopes.pop();
        }
        match self.missing_pattern(&ty, arms) {
            Ok(Some(p)) if !ty.is_error() => self.error(
                "E_NONEXHAUSTIVE_MATCH",
                span,
                format!("nonexhaustive match: missing {p}"),
            ),
            Err(()) => self.unsupported(span, "match exhaustiveness analysis budget exceeded"),
            _ => {}
        }
        self.flow = flows
            .into_iter()
            .reduce(|a, b| self.merge_flow(&a, &b))
            .unwrap_or(initial);
        if all_never {
            Ty::Never
        } else if discard {
            if self.accountable(&result) {
                self.error(
                    "E_RESOURCE_UNCLOSED",
                    span,
                    "discarded match result owns a resource",
                );
            }
            Ty::Unit
        } else {
            self.infer.resolve(&result)
        }
    }
}
