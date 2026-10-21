//! Constructor specialization handles combinations of nested payload patterns.
//! @ref LLP 0001.002#5-expressions-and-statements — integer/string coverage requires a wildcard
use crate::{check::Checker, infer::substitute, tables::*, types::Ty};
use laser_syntax::ast::*;
type Slot<'a> = Option<&'a Pattern>;
struct Constructor {
    name: String,
    variant: Option<DefId>,
    boolean: Option<bool>,
    fields: Vec<(String, Ty)>,
}
impl Checker<'_> {
    pub fn require_irrefutable(&mut self, pat: &Pattern, ty: &Ty) {
        let arms = [Arm {
            id: pat.id,
            span: pat.span,
            pat: pat.clone(),
            guard: None,
            body: Expr {
                id: pat.id,
                span: pat.span,
                kind: ExprKind::Lit(Lit::Unit),
            },
        }];
        match self.missing_pattern(ty, &arms) {
            Ok(Some(p)) if !ty.is_error() => self.error(
                "E_NONEXHAUSTIVE_MATCH",
                pat.span,
                format!("binding pattern must be irrefutable: missing {p}"),
            ),
            Err(()) => {
                self.unsupported(pat.span, "binding exhaustiveness analysis budget exceeded")
            }
            _ => {}
        }
    }

    pub fn missing_pattern(&self, ty: &Ty, arms: &[Arm]) -> Result<Option<String>, ()> {
        let rows = arms
            .iter()
            .filter(|a| a.guard.is_none())
            .map(|a| vec![Some(&a.pat)])
            .collect();
        let mut budget = 4096;
        Ok(self
            .missing_matrix(&[ty.clone()], rows, &mut budget)?
            .map(|xs| xs.join(", ")))
    }
    fn missing_matrix<'a>(
        &self,
        types: &[Ty],
        rows: Vec<Vec<Slot<'a>>>,
        budget: &mut usize,
    ) -> Result<Option<Vec<String>>, ()> {
        if *budget == 0 {
            return Err(());
        }
        *budget -= 1;
        if types.is_empty() {
            return Ok(rows.is_empty().then(Vec::new));
        }
        if rows.iter().any(|r| r.iter().all(|p| wild(*p))) {
            return Ok(None);
        }
        if rows.is_empty() {
            if types
                .iter()
                .any(|t| self.constructors(t).is_some_and(|cs| cs.is_empty()))
            {
                return Ok(None);
            }
            return Ok(Some(types.iter().map(|_| "_".into()).collect()));
        }
        let constructors = self.constructors(&types[0]);
        if let Some(constructors) = constructors {
            for ctor in constructors {
                let n = ctor.fields.len();
                let mut specialized = vec![];
                for row in &rows {
                    if let Some(mut prefix) = self.specialize(row.first().copied().flatten(), &ctor)
                    {
                        prefix.extend(row.iter().skip(1).copied());
                        specialized.push(prefix);
                    }
                }
                let mut ts = ctor
                    .fields
                    .iter()
                    .map(|(_, t)| t.clone())
                    .collect::<Vec<_>>();
                ts.extend_from_slice(&types[1..]);
                if let Some(mut witness) = self.missing_matrix(&ts, specialized, budget)? {
                    let tail = witness.split_off(n.min(witness.len()));
                    let value = if n == 0 {
                        ctor.name
                    } else {
                        format!("{}({})", ctor.name, witness.join(", "))
                    };
                    let mut result = vec![value];
                    result.extend(tail);
                    return Ok(Some(result));
                }
            }
            Ok(None)
        } else {
            let rows = rows
                .into_iter()
                .filter(|r| wild(r.first().copied().flatten()))
                .map(|r| r.into_iter().skip(1).collect())
                .collect();
            Ok(self
                .missing_matrix(&types[1..], rows, budget)?
                .map(|mut xs| {
                    xs.insert(0, "_".into());
                    xs
                }))
        }
    }
    fn constructors(&self, ty: &Ty) -> Option<Vec<Constructor>> {
        match ty {
            Ty::Bool => Some(
                [true, false]
                    .into_iter()
                    .map(|b| Constructor {
                        name: b.to_string(),
                        variant: None,
                        boolean: Some(b),
                        fields: vec![],
                    })
                    .collect(),
            ),
            Ty::Unit => Some(vec![Constructor {
                name: "()".into(),
                variant: None,
                boolean: None,
                fields: vec![],
            }]),
            Ty::Tuple(ts) => Some(vec![Constructor {
                name: String::new(),
                variant: None,
                boolean: None,
                fields: ts
                    .iter()
                    .enumerate()
                    .map(|(i, t)| (i.to_string(), t.clone()))
                    .collect(),
            }]),
            Ty::Adt { def, args } => {
                let vars = self
                    .tables
                    .generics
                    .get(def)
                    .into_iter()
                    .flatten()
                    .copied()
                    .zip(args.iter().cloned())
                    .collect();
                if let Some(variants) = self.tables.variants.get(def) {
                    Some(
                        variants
                            .iter()
                            .map(|(v, _)| Constructor {
                                name: format!(
                                    "{}.{}",
                                    self.tables.def(*def).name,
                                    self.tables.def(*v).name
                                ),
                                variant: Some(*v),
                                boolean: None,
                                fields: self
                                    .tables
                                    .fields
                                    .get(v)
                                    .into_iter()
                                    .flatten()
                                    .map(|(n, t)| (n.clone(), substitute(t, &vars)))
                                    .collect(),
                            })
                            .collect(),
                    )
                } else if self.tables.def(*def).kind == DefKind::Record {
                    Some(vec![Constructor {
                        name: self.tables.def(*def).name.clone(),
                        variant: None,
                        boolean: None,
                        fields: self
                            .tables
                            .fields
                            .get(def)
                            .into_iter()
                            .flatten()
                            .map(|(n, t)| (n.clone(), substitute(t, &vars)))
                            .collect(),
                    }])
                } else {
                    None
                }
            }
            Ty::Never => Some(vec![]),
            _ => None,
        }
    }
    fn specialize<'a>(&self, p: Slot<'a>, ctor: &Constructor) -> Option<Vec<Slot<'a>>> {
        let p = unbound(p);
        if wild(p) {
            return Some(vec![None; ctor.fields.len()]);
        }
        let p = p?;
        let same = |path: &Path| {
            self.tables
                .res(path.id)
                .is_some_and(|r| matches!(r,Res::Def(d) if Some(d)==ctor.variant))
        };
        match &p.kind {
            PatternKind::Lit(Lit::Bool(b)) if ctor.boolean == Some(*b) => Some(vec![]),
            PatternKind::Lit(Lit::Unit) if ctor.name == "()" => Some(vec![]),
            PatternKind::Path(path) if same(path) => Some(vec![]),
            PatternKind::Tuple(ps)
                if ctor.name.is_empty() || (ps.is_empty() && ctor.name == "()") =>
            {
                Some(ps.iter().map(Some).collect())
            }
            PatternKind::TupleStruct { path, fields } if same(path) => {
                Some(fields.iter().map(Some).collect())
            }
            PatternKind::Record { path, fields, .. }
                if path
                    .as_ref()
                    .is_none_or(|p| ctor.variant.is_none() || same(p)) =>
            {
                Some(
                    ctor.fields
                        .iter()
                        .map(|(name, _)| {
                            fields
                                .iter()
                                .find(|f| &f.name.name == name)
                                .and_then(|f| f.pat.as_ref())
                        })
                        .collect(),
                )
            }
            _ => None,
        }
    }
}
fn unbound(mut p: Slot<'_>) -> Slot<'_> {
    while let Some(Pattern {
        kind: PatternKind::Binding { sub: Some(sub), .. },
        ..
    }) = p
    {
        p = Some(sub);
    }
    p
}
fn wild(p: Slot<'_>) -> bool {
    matches!(
        unbound(p),
        None | Some(Pattern {
            kind: PatternKind::Wild | PatternKind::Binding { sub: None, .. },
            ..
        })
    )
}
