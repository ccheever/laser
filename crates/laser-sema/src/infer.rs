//! Bounded body-local inference; no constraints escape into another item.
use crate::{tables::DefId, types::Ty};
use std::collections::HashMap;

#[derive(Default)]
pub(crate) struct Infer {
    values: Vec<Option<Ty>>,
}
impl Infer {
    pub fn fresh(&mut self) -> Ty {
        let id = self.values.len() as u32;
        self.values.push(None);
        Ty::Infer(id)
    }
    pub fn resolve(&self, ty: &Ty) -> Ty {
        match ty {
            Ty::Infer(i) => self
                .values
                .get(*i as usize)
                .and_then(Option::as_ref)
                .map(|v| self.resolve(v))
                .unwrap_or_else(|| ty.clone()),
            _ => map_ty(ty, &mut |t| self.resolve(t)),
        }
    }
    pub fn unify(&mut self, a: &Ty, b: &Ty) -> bool {
        let a = self.resolve(a);
        let b = self.resolve(b);
        if a == b || matches!(a, Ty::Error | Ty::Never) || matches!(b, Ty::Error | Ty::Never) {
            return true;
        }
        match (&a, &b) {
            (Ty::Infer(i), t) | (t, Ty::Infer(i)) => {
                if contains_infer(t, *i) {
                    return false;
                }
                if let Some(v) = self.values.get_mut(*i as usize) {
                    *v = Some(t.clone());
                    true
                } else {
                    false
                }
            }
            (Ty::Tuple(a), Ty::Tuple(b)) => self.list(a, b),
            (Ty::Adt { def: a, args: aa }, Ty::Adt { def: b, args: bb }) => {
                a == b && self.list(aa, bb)
            }
            (
                Ty::View {
                    mutable: a,
                    elem: aa,
                },
                Ty::View {
                    mutable: b,
                    elem: bb,
                },
            ) => a == b && self.unify(aa, bb),
            (
                Ty::Region {
                    inner: a,
                    region: ar,
                },
                Ty::Region {
                    inner: b,
                    region: br,
                },
            ) => ar == br && self.unify(a, b),
            (
                Ty::Fn {
                    is_async: a,
                    params: ap,
                    ret: ar,
                    effects: ae,
                },
                Ty::Fn {
                    is_async: b,
                    params: bp,
                    ret: br,
                    effects: be,
                },
            ) => {
                a == b
                    && self.list(ap, bp)
                    && self.unify(ar, br)
                    && (ae.minus(be).is_empty() || !ae.vars.is_empty() || !be.vars.is_empty())
            }
            _ => false,
        }
    }
    fn list(&mut self, a: &[Ty], b: &[Ty]) -> bool {
        a.len() == b.len() && a.iter().zip(b).all(|(a, b)| self.unify(a, b))
    }
}
pub(crate) fn map_ty(ty: &Ty, f: &mut impl FnMut(&Ty) -> Ty) -> Ty {
    match ty {
        Ty::Tuple(ts) => Ty::Tuple(ts.iter().map(&mut *f).collect()),
        Ty::Array(n, t) => Ty::Array(*n, Box::new(f(t))),
        Ty::View { mutable, elem } => Ty::View {
            mutable: *mutable,
            elem: Box::new(f(elem)),
        },
        Ty::Adt { def, args } => Ty::adt(*def, args.iter().map(&mut *f).collect()),
        Ty::Region { inner, region } => Ty::Region {
            inner: Box::new(f(inner)),
            region: *region,
        },
        Ty::Fn {
            is_async,
            params,
            ret,
            effects,
        } => Ty::Fn {
            is_async: *is_async,
            params: params.iter().map(&mut *f).collect(),
            ret: Box::new(f(ret)),
            effects: effects.clone(),
        },
        t => t.clone(),
    }
}
pub(crate) fn substitute(ty: &Ty, vars: &HashMap<DefId, Ty>) -> Ty {
    if let Ty::Param(d) = ty {
        return vars.get(d).cloned().unwrap_or_else(|| ty.clone());
    }
    map_ty(ty, &mut |t| substitute(t, vars))
}
pub(crate) fn contains_infer(ty: &Ty, id: u32) -> bool {
    if let Ty::Infer(i) = ty {
        return *i == id;
    }
    let mut found = false;
    map_ty(ty, &mut |t| {
        found |= contains_infer(t, id);
        t.clone()
    });
    found
}
pub(crate) fn unresolved(ty: &Ty) -> bool {
    if matches!(ty, Ty::Infer(_)) {
        return true;
    }
    let mut found = false;
    map_ty(ty, &mut |t| {
        found |= unresolved(t);
        t.clone()
    });
    found
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn occurs_check_and_substitution() {
        let mut i = Infer::default();
        let t = i.fresh();
        assert!(!i.unify(&t, &Ty::Tuple(vec![t.clone()])));
        assert!(i.unify(&t, &Ty::Bool));
        assert_eq!(i.resolve(&t), Ty::Bool);
        assert!(!i.unify(&t, &Ty::Str));
    }
}
