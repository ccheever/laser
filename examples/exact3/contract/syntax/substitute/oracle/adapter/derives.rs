use crate::su_codec::*;
use crate::*;
use std::collections::BTreeSet;
pub fn resolved_derives(c: &Component) -> Result<Vec<(&Binding, Expr)>, SyntaxError> {
    let mut w = Input::new(8);
    w.p[6] = w.component(c);
    let d = w.invoke();
    d.check()?;
    let values: Vec<Expr> = d.get(d.p[16]);
    let keys: Vec<u32> = d.get(d.p[22]);
    assert_eq!(keys.len(), values.len());
    Ok(keys
        .into_iter()
        .map(|i| &c.derives[i as usize])
        .zip(values)
        .collect())
}
pub(super) fn share_props(
    e: &Expr,
    names: &BTreeSet<String>,
    component: &str,
) -> Result<Expr, SyntaxError> {
    let mut w = Input::new(7);
    w.p[6] = w.put(e);
    w.p[7] = w.set(names);
    w.p[8] = w.put(&component.to_string());
    let d = w.invoke();
    d.check()?;
    Ok(d.get(d.p[16]))
}
