use crate::Ty;
use contract_syntax::IdCarrier;

pub fn id(t: &Ty) -> (&str, u32) {
    match t {
        Ty::Id(n, c) => (n, (*c == IdCarrier::Number) as u32),
        _ => ("", 0),
    }
}

#[derive(Default)]
pub struct Tape {
    pub words: Vec<u32>,
    pub pool: String,
}
impl Tape {
    fn row(&mut self, t: u32, n: u32, text: &str) {
        self.words
            .extend([t, n, self.pool.len() as u32, text.len() as u32]);
        self.pool.push_str(text);
    }
    pub fn put(&mut self, t: &Ty) {
        let mut stack = vec![Some(t)];
        while let Some(next) = stack.pop() {
            let Some(t) = next else {
                self.row(14, 0, "");
                continue;
            };
            match t {
                Ty::Enum(v) => {
                    self.row(0, v.len() as u32, "");
                    for s in v {
                        self.row(13, 0, s)
                    }
                    self.row(14, 0, "");
                }
                Ty::Id(..) => {
                    let (name, c) = id(t);
                    self.row(1, c, name)
                }
                Ty::Record(n) | Ty::TaggedEnum(n) => self.row(super::tag(t), 0, n),
                Ty::Option(x) | Ty::List(x) | Ty::BoundedList(x, _) => {
                    self.row(
                        super::tag(t),
                        match t {
                            Ty::BoundedList(_, n) => *n,
                            _ => 0,
                        },
                        "",
                    );
                    stack.extend([None, Some(x.as_ref())]);
                }
                Ty::Action(None) => self.row(11, u32::MAX, ""),
                Ty::Action(Some(ps)) => {
                    self.row(11, ps.len() as u32, "");
                    stack.push(None);
                    stack.extend(ps.iter().rev().map(Some));
                }
                _ => self.row(super::tag(t), 0, ""),
            }
        }
    }
}
