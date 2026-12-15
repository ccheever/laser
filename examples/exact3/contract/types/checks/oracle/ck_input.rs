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
                Ty::Record(n) | Ty::TaggedEnum(n) => self.row(tag(t), 0, n),
                Ty::Option(x) | Ty::List(x) | Ty::BoundedList(x, _) => {
                    self.row(
                        tag(t),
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
                _ => self.row(tag(t), 0, ""),
            }
        }
    }
}

use exact_plan::Stdlib;
pub fn pair(a: &Ty, b: &Ty) -> Tape {
    let mut t = Tape::default();
    t.words.push(0);
    t.put(a);
    t.words[0] = t.words.len() as u32;
    t.put(b);
    t
}
pub fn roster(f: Stdlib, t: Option<&Ty>) -> Tape {
    let mut tape = Tape::default();
    tape.words.push(match f {
        Stdlib::IsEmpty => 1,
        Stdlib::ToString => 2,
        Stdlib::First => 3,
        Stdlib::At => 4,
        Stdlib::Length => 5,
        Stdlib::FormatNumber => 6,
        _ => 0,
    });
    if let Some(t) = t {
        tape.put(t)
    }
    tape
}
pub fn strings<I: IntoIterator<Item = S>, S: AsRef<str>>(prefix: &[u32], names: I) -> Tape {
    let mut t = Tape {
        words: prefix.to_vec(),
        pool: String::new(),
    };
    for n in names {
        t.pool.push_str(n.as_ref());
        t.words.push(t.pool.len() as u32)
    }
    t
}
pub fn compare(a: &Ty, b: &Ty) -> Tape {
    let mut q = Tape::default();
    q.words.extend([1, tag(a), tag(b), 0, 0, 0]);
    if let Ty::Option(inner) = a {
        q.put(inner);
        q.words[3] = q.words.len() as u32;
        q.put(b)
    }
    q.words[4] = q.words.len() as u32;
    if let Ty::Option(inner) = b {
        q.put(inner);
        q.words[5] = q.words.len() as u32;
        q.put(a)
    }
    q
}
pub fn field(inner: &Ty, shapes: &crate::Shapes) -> Tape {
    let fields = match inner {
        Ty::Record(n) => shapes.map.get(n),
        _ => None,
    };
    strings(
        &[0, tag(inner)],
        fields.into_iter().flatten().map(|(s, _)| s),
    )
}
