use crate::Expr;
use crate::su_codec::*;
pub fn share_calls(body: &Expr, is_fn: &dyn Fn(&str) -> bool) -> Expr {
    let mut w = Input::new(6);
    w.p[6] = w.put(body);
    let replies = w.list(Vec::new());
    w.p[7] = replies;
    loop {
        let d = w.invoke();
        if d.p[17] != 40 {
            return d.get(d.p[16]);
        }
        let name: String = d.get(d.p[19]);
        w.edges.push(u32::from(is_fn(&name)));
        w.ranges[2 * replies as usize + 1] = w.edges.len().try_into().unwrap();
    }
}
