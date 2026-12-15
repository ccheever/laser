use crate::ag::{ask, k, tag};
use crate::{ComponentTypes, Shapes, Sink, Ty, TypeError};
use contract_syntax::{Component, Expr, Span, TypeExpr};

fn check(p: &[u32], a: &str, b: &str, span: Span, id: &'static str) -> Result<(), TypeError> {
    let (code, message) = ask(k::ct_ag_hold, p, a, b, "", "");
    match code {
        0 => Ok(()),
        1 => Err(TypeError { id, message, span }),
        _ => unreachable!(),
    }
}
impl Shapes {
    /// Resolve the declaration, including the action storage rule.
    pub fn resolve_value(&self, t: &TypeExpr, holder: &str) -> Result<Ty, TypeError> {
        let mut leaf = t;
        while let TypeExpr::Option(x, _) | TypeExpr::List(x, _) | TypeExpr::BoundedList(x, _, _) =
            leaf
        {
            leaf = x;
        }
        let (form, name) = match leaf {
            TypeExpr::Named(n, _) => (0, n.as_str()),
            TypeExpr::Action(None, _) => (1, "action"),
            TypeExpr::Action(Some(_), _) => (2, "action"),
            _ => (0, ""),
        };
        check(
            &[3, form, self.map.contains_key(name) as u32],
            name,
            holder,
            leaf.span(),
            "type-action-held",
        )?;
        self.resolve(t)
    }
}
pub(crate) fn value(t: &Ty, x: &Expr, holder: &str) -> Result<(), TypeError> {
    let (ident, name) = match x {
        Expr::Ident(n, _) => (1, n.as_str()),
        _ => (0, ""),
    };
    check(
        &[1, tag(t), ident],
        name,
        holder,
        x.span(),
        "type-action-held",
    )
}
pub(crate) fn compared(a: &Ty, b: &Ty, span: Span) -> Result<(), TypeError> {
    let p = [2, tag(a), tag(b)];
    let code = k::ct_ag_hold(&p, b"", b"", b"", b"", &mut []).unwrap();
    if code == 0 {
        return Ok(());
    }
    check(&p, &a.to_string(), &b.to_string(), span, "type-operand")
}
pub(crate) fn root_derives(root: &Component, types: &ComponentTypes, sink: &mut Sink) {
    let mut p = vec![4, 0, root.derives.len() as u32];
    p.extend(types.derives.iter().map(tag));
    loop {
        let i = (k::ct_ag_hold(&p, b"", b"", b"", b"", &mut []).unwrap() >> 32) as u32;
        let Some(j) = i.checked_sub(1).map(|i| i as usize) else {
            break;
        };
        sink.keep_unit(value(
            &types.derives[j],
            &root.derives[j].expr,
            "a derive of the root",
        ));
        p[1] = i;
    }
}
