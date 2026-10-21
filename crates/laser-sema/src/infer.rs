//! Bounded body-local inference; no constraints escape into another item.
use crate::{
    tables::DefId,
    types::{EffectSet, Ty},
};
use std::collections::HashMap;

// @ref LLP 0001.018#34-functions-generics-and-dispatch — deterministic per-item fuel
pub(crate) const INFERENCE_BUDGET: usize = 100_000;
pub(crate) struct Infer {
    values: Vec<Option<Ty>>,
    remaining: usize,
    pub exhausted: bool,
}
impl Default for Infer {
    fn default() -> Self {
        Self {
            values: vec![],
            remaining: INFERENCE_BUDGET,
            exhausted: false,
        }
    }
}
impl Infer {
    pub fn with_budget(budget: usize) -> Self {
        Self {
            remaining: budget,
            ..Self::default()
        }
    }
    pub fn work(&mut self) -> bool {
        if self.remaining == 0 {
            self.exhausted = true;
            false
        } else {
            self.remaining -= 1;
            true
        }
    }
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
        if !self.work() {
            return false;
        }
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
                    param_modes: am,
                    uses: au,
                },
                Ty::Fn {
                    is_async: b,
                    params: bp,
                    ret: br,
                    effects: be,
                    param_modes: bm,
                    uses: bu,
                },
            ) => {
                a == b
                    && modes_equal(am, bm, ap.len())
                    && au == bu
                    && self.list(ap, bp)
                    && self.unify(ar, br)
                    && (ae == be || !ae.vars.is_empty() || !be.vars.is_empty())
            }
            _ => false,
        }
    }
    pub fn can_unify(&mut self, a: &Ty, b: &Ty) -> bool {
        // Candidate selection must not constrain the next candidate. Keep fuel
        // spent on every attempt so speculative work remains bounded.
        let values = self.values.clone();
        let matches = self.unify(a, b);
        self.values = values;
        matches
    }
    // @ref LLP 0007#checker-policy-decisions-taken-during-integration--2026-10-21 — P4 is directional, unlike inference equality
    pub fn assignable(&mut self, got: &Ty, want: &Ty) -> bool {
        if !self.work() {
            return false;
        }
        let got = self.resolve(got);
        let want = self.resolve(want);
        match (&got, &want) {
            (
                Ty::Fn {
                    is_async: ga,
                    params: gp,
                    ret: gr,
                    effects: ge,
                    param_modes: gm,
                    uses: gu,
                },
                Ty::Fn {
                    is_async: wa,
                    params: wp,
                    ret: wr,
                    effects: we,
                    param_modes: wm,
                    uses: wu,
                },
            ) => {
                ga == wa
                    && modes_equal(gm, wm, gp.len())
                    && authority_fits(gu, wu)
                    && gp.len() == wp.len()
                    && gp.iter().zip(wp).all(|(g, w)| self.assignable(w, g))
                    && self.assignable(gr, wr)
                    && (ge.minus(we).is_empty() || !ge.vars.is_empty() || !we.vars.is_empty())
            }
            (Ty::Tuple(gs), Ty::Tuple(ws)) => {
                gs.len() == ws.len() && gs.iter().zip(ws).all(|(g, w)| self.assignable(g, w))
            }
            // Mutable containers expose reads and writes, so their arguments are invariant.
            _ => self.unify(&got, &want),
        }
    }
    pub fn join(&mut self, a: &Ty, b: &Ty) -> Option<Ty> {
        self.combine(a, b, true)
    }
    fn combine(&mut self, a: &Ty, b: &Ty, upper: bool) -> Option<Ty> {
        if !self.work() {
            return None;
        }
        let a = self.resolve(a);
        let b = self.resolve(b);
        if a == Ty::Never {
            return Some(if upper { b } else { a });
        }
        if b == Ty::Never {
            return Some(if upper { a } else { b });
        }
        match (&a, &b) {
            (
                Ty::Fn {
                    is_async: aa,
                    params: ap,
                    ret: ar,
                    effects: ae,
                    param_modes: am,
                    uses: au,
                },
                Ty::Fn {
                    is_async: ba,
                    params: bp,
                    ret: br,
                    effects: be,
                    param_modes: bm,
                    uses: bu,
                },
            ) if aa == ba && ap.len() == bp.len() && modes_equal(am, bm, ap.len()) => {
                let params = ap
                    .iter()
                    .zip(bp)
                    .map(|(a, b)| self.combine(a, b, !upper))
                    .collect::<Option<Vec<_>>>()?;
                let ret = Box::new(self.combine(ar, br, upper)?);
                let effects = if upper {
                    ae.union(be)
                } else {
                    EffectSet {
                        effects: ae
                            .effects
                            .iter()
                            .filter(|e| be.effects.contains(e))
                            .copied()
                            .collect(),
                        vars: ae
                            .vars
                            .iter()
                            .filter(|v| be.vars.contains(v))
                            .copied()
                            .collect(),
                    }
                };
                Some(Ty::Fn {
                    is_async: *aa,
                    params,
                    ret,
                    effects,
                    param_modes: am.clone(),
                    uses: if upper {
                        authority_union(au, bu)
                    } else {
                        authority_intersection(au, bu)
                    },
                })
            }
            (Ty::Tuple(a), Ty::Tuple(b)) if a.len() == b.len() => Some(Ty::Tuple(
                a.iter()
                    .zip(b)
                    .map(|(a, b)| self.combine(a, b, upper))
                    .collect::<Option<Vec<_>>>()?,
            )),
            _ => self.unify(&a, &b).then(|| self.resolve(&b)),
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
            param_modes,
            uses,
        } => Ty::Fn {
            is_async: *is_async,
            params: params.iter().map(&mut *f).collect(),
            ret: Box::new(f(ret)),
            effects: effects.clone(),
            param_modes: param_modes.clone(),
            uses: uses.clone(),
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

pub(crate) fn modes_equal(
    a: &[laser_syntax::ast::ParamMode],
    b: &[laser_syntax::ast::ParamMode],
    n: usize,
) -> bool {
    use laser_syntax::ast::ParamMode::Default;
    (0..n).all(|i| a.get(i).unwrap_or(&Default) == b.get(i).unwrap_or(&Default))
}
pub(crate) fn authority_fits(a: &Option<Vec<String>>, b: &Option<Vec<String>>) -> bool {
    b.as_ref()
        .is_none_or(|b| a.as_ref().is_some_and(|a| a.iter().all(|c| b.contains(c))))
}
pub(crate) fn authority_union(
    a: &Option<Vec<String>>,
    b: &Option<Vec<String>>,
) -> Option<Vec<String>> {
    let (Some(a), Some(b)) = (a, b) else {
        return None;
    };
    let mut out = a.clone();
    out.extend(b.iter().cloned());
    out.sort();
    out.dedup();
    Some(out)
}
fn authority_intersection(a: &Option<Vec<String>>, b: &Option<Vec<String>>) -> Option<Vec<String>> {
    match (a, b) {
        (None, x) | (x, None) => x.clone(),
        (Some(a), Some(b)) => Some(a.iter().filter(|c| b.contains(c)).cloned().collect()),
    }
}
