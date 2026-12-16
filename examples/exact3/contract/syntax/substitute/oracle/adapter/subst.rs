use crate::su_codec::*;
use crate::*;
use std::collections::{BTreeMap, BTreeSet};
pub(super) trait SubstitutionValue: Wire + Clone {
    const KIND: u32;
    fn free_names(&self, out: &mut BTreeSet<String>);
}
impl SubstitutionValue for String {
    const KIND: u32 = 197;
    fn free_names(&self, out: &mut BTreeSet<String>) {
        Expr::Ident(self.clone(), Span::default()).free_names(out);
    }
}
impl SubstitutionValue for Expr {
    const KIND: u32 = 184;
    fn free_names(&self, out: &mut BTreeSet<String>) {
        let mut w = Input::new(5);
        w.p[6] = w.put(self);
        out.extend(w.run::<Vec<String>>());
    }
}
pub(super) struct Subst<'a, T> {
    map: &'a BTreeMap<String, T>,
    records: &'a BTreeSet<String>,
    calls: bool,
    pub(super) value_only: &'a BTreeSet<String>,
    callee: Option<&'a BTreeMap<String, T>>,
    resources: Vec<&'a BTreeMap<String, String>>,
}
impl<'a, T: SubstitutionValue> Subst<'a, T> {
    pub(super) fn new(map: &'a BTreeMap<String, T>, records: &'a BTreeSet<String>) -> Self {
        static EMPTY: BTreeSet<String> = BTreeSet::new();
        Self {
            map,
            records,
            calls: true,
            value_only: &EMPTY,
            callee: None,
            resources: Vec::new(),
        }
    }
    pub(super) fn values(map: &'a BTreeMap<String, T>, records: &'a BTreeSet<String>) -> Self {
        Self {
            calls: false,
            ..Self::new(map, records)
        }
    }
    pub(super) fn with_resources(mut self, r: &'a BTreeMap<String, String>) -> Self {
        self.resources.push(r);
        self
    }
    pub(super) fn with_value_only(mut self, n: &'a BTreeSet<String>) -> Self {
        self.value_only = n;
        self
    }
    pub(super) fn into_calls(mut self, m: &'a BTreeMap<String, T>) -> Self {
        self.callee = Some(m);
        self
    }
    pub(super) fn map(&self) -> &'a BTreeMap<String, T> {
        self.map
    }
    fn input(&self, op: u32) -> Input {
        let mut w = Input::new(op);
        w.p[7] = w.map(self.map, T::KIND);
        w.p[8] = self.calls as u32;
        w.p[9] = w.set(self.records);
        let resources = self.resources.iter().map(|m| w.map(m, 197)).collect();
        w.p[10] = w.list(resources);
        w.p[11] = w.set(self.value_only);
        if let Some(m) = self.callee {
            w.p[12] = w.map(m, T::KIND);
        }
        w
    }
}
pub fn subst_values(e: &Expr, map: &BTreeMap<String, Expr>) -> Expr {
    let mut w = Input::new(0);
    w.p[6] = w.put(e);
    w.p[7] = w.map(map, 184);
    w.run()
}
pub(super) fn renamed_locals(e: &Expr, map: &BTreeMap<String, String>) -> Expr {
    subst_expr(e, &mut Subst::values(map, &Default::default()))
}
#[cfg(test)]
pub(super) fn substituted<T: SubstitutionValue>(
    e: &Expr,
    map: &BTreeMap<String, T>,
    records: &BTreeSet<String>,
) -> Expr {
    subst_expr(e, &mut Subst::new(map, records))
}
pub(super) fn subst_expr<T: SubstitutionValue>(e: &Expr, s: &mut Subst<T>) -> Expr {
    let mut w = s.input(1);
    w.p[6] = w.put(e);
    w.run()
}
pub(super) fn subst_stmts(
    stmts: &[Stmt],
    s: &mut Subst<Expr>,
    names: &BTreeMap<String, String>,
) -> Vec<Stmt> {
    let mut w = s.input(2);
    w.p[6] = w.put(&stmts.to_vec());
    w.p[13] = w.map(names, 197);
    w.run()
}
pub(super) fn subst_request(
    r: &ResourceDecl,
    s: &mut Subst<Expr>,
) -> (Vec<Expr>, Option<ResourcePages>) {
    let mut w = s.input(3);
    let a = w.put(&r.args);
    let p = w.put(&r.pages);
    w.p[6] = narrow(w.row(42, 0, &[0, 0, a.into(), 0, 0, 0, 0, p.into()]));
    let d = w.invoke();
    (d.get(a), d.get(p))
}
pub(super) fn subst_outcome_subject<T: SubstitutionValue>(
    o: &OutcomeSubject,
    s: &mut Subst<T>,
) -> Box<OutcomeSubject> {
    let mut w = s.input(4);
    w.p[6] = w.put(o);
    w.run()
}
