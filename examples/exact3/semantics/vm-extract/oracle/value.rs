use vm_extract::machine::{Kind, Num, Val};
#[derive(Clone, Debug)]
pub enum V {
    N(u64),
    B(bool),
    S(String),
    Unit,
    None,
    Some(Box<V>),
    List(Vec<V>),
    Record(Vec<V>),
}
impl Val for V {
    fn kind(&self) -> Kind<'_, V> {
        match self {
            V::N(x) => Kind::Number(f64::from_bits(*x)),
            V::B(x) => Kind::Bool(*x),
            V::S(_) => Kind::Str,
            V::Unit => Kind::Unit,
            V::None => Kind::None,
            V::Some(v) => Kind::Some(v),
            V::List(v) => Kind::List(v),
            V::Record(v) => Kind::Record(v),
        }
    }
    fn number(n: f64) -> V {
        V::N(n.to_bits())
    }
    fn index(n: usize) -> V {
        V::number(n as f64)
    }
    fn boolean(b: bool) -> V {
        V::B(b)
    }
    fn unit() -> V {
        V::Unit
    }
    fn none() -> V {
        V::None
    }
    fn num(op: Num, a: f64, b: f64) -> V {
        use Num::*;
        match op {
            Add => V::number(a + b),
            Sub => V::number(a - b),
            Mul => V::number(a * b),
            Div => V::number(a / b),
            Rem => V::number(a % b),
            Lt => V::B(a < b),
            Le => V::B(a <= b),
            Gt => V::B(a > b),
            Ge => V::B(a >= b),
        }
    }
    fn negate(a: f64) -> V {
        V::number(-a)
    }
    fn num_eq(a: f64, b: f64) -> bool {
        a == b
    }
    fn str_eq(a: &V, b: &V) -> bool {
        a.text() == b.text()
    }
    fn concat(a: &V, b: &V) -> Option<V> {
        let s = a.text().to_owned() + b.text();
        (s.len() <= 8).then_some(V::S(s))
    }
    fn str_cmp(op: Num, a: &V, b: &V) -> bool {
        let ord = a.text().encode_utf16().cmp(b.text().encode_utf16());
        match op {
            Num::Lt => ord.is_lt(),
            Num::Le => ord.is_le(),
            Num::Gt => ord.is_gt(),
            Num::Ge => ord.is_ge(),
            _ => unreachable!(),
        }
    }
}
impl V {
    fn text(&self) -> &str {
        let V::S(s) = self else { unreachable!() };
        s
    }
}
