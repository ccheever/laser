pub(crate) fn tag(t: &Ty) -> u32 {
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
use crate::{Scope, Shapes, Ty};
use contract_syntax::Expr;

fn push(pool: &mut String, s: Option<&str>) -> [u32; 2] {
    let Some(s) = s else { return [u32::MAX, 0] };
    let offset = pool.len();
    pool.push_str(s);
    [s.len().try_into().unwrap(), offset.try_into().unwrap()]
}
pub struct Projection {
    pub words: Vec<u32>,
    pub pool: String,
    pub field: String,
}
pub fn value(x: &Expr) -> &Expr {
    match x {
        Expr::NamedArg(_, v, _) => v,
        _ => x,
    }
}
impl Projection {
    pub fn new(mode: u32, args: &[Expr], result: &Ty, s: &Shapes) -> Self {
        let fields = match result {
            Ty::Record(name) => s.map.get(name).map(Vec::as_slice).unwrap_or(&[]),
            _ => &[],
        };
        let mut words = vec![
            mode,
            tag(result),
            fields.len() as u32,
            fields.first().map_or(12, |(_, t)| tag(t)),
        ];
        let field = fields.first().map_or(String::new(), |(n, _)| n.clone());
        let mut pool = String::new();
        for arg in args {
            words.extend(push(
                &mut pool,
                match arg {
                    Expr::NamedArg(n, ..) => Some(n),
                    _ => None,
                },
            ));
            words.extend(push(
                &mut pool,
                match value(arg) {
                    Expr::Str(s, _) => Some(s),
                    _ => None,
                },
            ));
            words.extend([u32::MAX, 12, u32::MAX, 0]);
        }
        Self { words, pool, field }
    }
    pub fn reply(&mut self, i: usize, t: &Ty) {
        let j = 8 + i * 8;
        self.words[j] = tag(t);
        if let Ty::Option(inner) = t {
            self.words[j + 1] = tag(inner);
        }
        if let Ty::Record(n) = t {
            self.words[j + 2..j + 4].copy_from_slice(&push(&mut self.pool, Some(n)));
        }
    }
    pub fn accepts(&mut self, i: usize, t: &Ty, x: &Expr, scope: &Scope, s: &Shapes) {
        let want = Ty::Enum(vec!["immediate".into(), "default".into()]);
        self.words[10 + i * 8] = crate::enums::accepts_expr(&want, x, t, scope, s) as u32;
    }
}
