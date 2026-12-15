use crate::{Ref, Ty};
use contract_syntax::{Expr, Span};
pub fn tag(t: &Ty) -> u32 {
    match t {
        Ty::Enum(_) => 0,
        Ty::Id(..) => 1,
        Ty::TaggedEnum(_) => 2,
        Ty::Number => 3,
        Ty::String => 4,
        Ty::Bool => 5,
        Ty::Unit => 6,
        Ty::Option(_) => 7,
        Ty::List(_) => 8,
        Ty::BoundedList(..) => 9,
        Ty::Record(_) => 10,
        Ty::Action(_) => 11,
        Ty::Unknown => 12,
    }
}

pub fn binding(r: Option<Ref>) -> u32 {
    match r {
        None => 99,
        Some(Ref::Slot(_)) => 0,
        Some(Ref::Derive(_)) => 1,
        Some(Ref::Resource(_)) => 2,
        Some(Ref::Mutation(_)) => 3,
        Some(Ref::Action(_)) => 4,
        Some(Ref::Prop(_)) => 5,
        Some(Ref::Param(_)) => 6,
        Some(Ref::Item(_)) => 7,
        Some(Ref::Index(_)) => 8,
        Some(Ref::Bound(_)) => 9,
        Some(Ref::Local(_)) => 10,
    }
}
pub fn n(v: usize) -> u32 {
    u32::try_from(v).unwrap()
}
#[derive(Default)]
pub struct Wire {
    pub data: Vec<u8>,
    pub rows: Vec<u32>,
}
impl Wire {
    fn text(&mut self, x: &str) -> [u32; 2] {
        let at = n(self.data.len());
        self.data.extend(x.as_bytes());
        [at, n(x.len())]
    }
    fn row(&mut self, form: u32, s: &str, tag: u32, v: &str) {
        let [x, xn] = self.text(s);
        let [y, yn] = self.text(v);
        self.rows.extend([form, x, xn, tag, y, yn]);
    }
    pub fn args(base: &str, args: &[Expr]) -> Self {
        let mut w = Self::default();
        w.text(base);
        for arg in args {
            let (form, s) = match arg {
                Expr::Str(s, _) => (1, s.as_str()),
                Expr::NamedArg(s, ..) => (2, s.as_str()),
                _ => (0, ""),
            };
            w.row(form, s, 99, "");
        }
        w
    }
    pub fn table(&mut self, table: &std::collections::BTreeMap<String, String>) {
        for (key, msg) in table {
            self.row(0, key, 0, msg);
        }
    }
    pub fn typed(&mut self, i: usize, t: &Ty) {
        let [at, len] = self.text(&t.to_string());
        self.rows[i * 6 + 3..i * 6 + 6].copy_from_slice(&[tag(t), at, len]);
    }
}
pub fn child(arg: &Expr, locale: bool) -> &Expr {
    match arg {
        Expr::NamedArg(_, x, _) if !locale => x,
        _ => arg,
    }
}
pub fn span(args: &[Expr], call: Span, at: u32) -> Span {
    if at == 0 {
        return call;
    }
    let arg = &args[(at / 2 - 1) as usize];
    if at % 2 == 0 {
        arg.span()
    } else {
        child(arg, false).span()
    }
}
