use super::viewport::{view, Viewport, FIELDS};
use exact_plan::{Code, HandlersId, Opcode, Plan};
include!("read_wire.rs");

#[derive(Clone)]
pub struct Reads(Vec<u8>);
impl Default for Reads {
    fn default() -> Self {
        Self(super::call(super::pa_reads, 2, &[]))
    }
}

// Preserve derived trait behavior at the Rust boundary. Comparing raw
// comparison bytes would distinguish negative zero from positive zero.
mod presentation {
    use super::{comparison, Constant, Opcode, FIELDS};

    #[derive(Debug, PartialEq)]
    enum Read {
        Compared(Vec<(Opcode, Constant)>),
        Whole,
    }

    #[derive(Debug, PartialEq)]
    pub(super) struct Reads {
        facts: Vec<Option<Read>>,
    }

    pub(super) fn unpack(bytes: &[u8]) -> Reads {
        let (tags, mut pairs) = bytes.split_at(bytes.len().min(FIELDS.len()));
        let mut facts = Vec::with_capacity(tags.len());
        for (i, &tag) in tags.iter().enumerate() {
            facts.push(match tag {
                0 => None,
                1 => {
                    let mut items = Vec::new();
                    while pairs.first() == Some(&(u8::try_from(i).unwrap())) {
                        let c = comparison(&mut pairs);
                        items.push((c.op, c.constant));
                    }
                    Some(Read::Compared(items))
                }
                2 => Some(Read::Whole),
                _ => unreachable!(),
            });
        }
        assert!(pairs.is_empty());
        Reads { facts }
    }
}
impl std::fmt::Debug for Reads {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        presentation::unpack(&self.0).fmt(f)
    }
}
impl PartialEq for Reads {
    fn eq(&self, other: &Self) -> bool {
        presentation::unpack(&self.0) == presentation::unpack(&other.0)
    }
}
fn holds(v: &Viewport, name: &str, op: Opcode, c: &Constant) -> bool {
    let mut b = view(*v);
    pair(&mut b, name, op, c);
    super::call(super::pa_project, 6, &b)[0] != 0
}
impl Comparison {
    pub fn holds(&self, v: &Viewport) -> bool {
        holds(v, self.fact, self.op, &self.constant)
    }
}
impl Media {
    pub fn holds(&self, v: &Viewport) -> bool {
        holds(v, self.fact, self.op, &self.constant)
    }
}
fn comparison(b: &mut &[u8]) -> Comparison {
    let fact = FIELDS[b[0] as usize];
    let op = Opcode::from_wire(b[1]).unwrap();
    let k = b[2];
    *b = &b[3..];
    let x = super::get(b);
    let constant = match k {
        0 => Constant::Number(f64::from_bits(super::bits(x))),
        1 => Constant::Bool(x[0] != 0),
        2 => Constant::Str(std::str::from_utf8(x).unwrap().into()),
        _ => unreachable!(),
    };
    Comparison { fact, op, constant }
}
impl Reads {
    pub fn of(p: &Plan) -> Self {
        Self(super::call(super::pa_reads, 0, &all(p)))
    }
    pub fn of_codes(p: &Plan, c: &[Code], h: &[HandlersId]) -> Self {
        Self(super::call(
            super::pa_reads,
            1,
            &super::wire::selected(p, 0, c, h),
        ))
    }
    fn run(&self, op: u32, arg: &[u8]) -> Vec<u8> {
        super::call(super::pa_project, op, &request(&self.0, arg))
    }
    pub fn any(&self) -> bool {
        self.run(0, &[])[0] != 0
    }
    pub fn reads(&self, f: &str) -> bool {
        self.run(1, f.as_bytes())[0] != 0
    }
    pub fn key(&self, v: &Viewport) -> String {
        String::from_utf8(self.run(2, &view(*v))).unwrap()
    }
    pub fn comparisons_for(&self, f: &str) -> Option<Vec<Comparison>> {
        let d = self.run(3, f.as_bytes());
        if d[0] == 0 {
            return None;
        }
        let mut b = &d[1..];
        let mut a = vec![];
        while !b.is_empty() {
            a.push(comparison(&mut b))
        }
        Some(a)
    }
    fn queries(&self, op: u32, f: &str) -> Option<Vec<Media>> {
        let d = self.run(op, f.as_bytes());
        if d[0] == 0 {
            return None;
        }
        let mut b = &d[1..];
        let mut a = vec![];
        while !b.is_empty() {
            let Comparison { fact, op, constant } = comparison(&mut b);
            a.push(Media {
                fact,
                op,
                constant,
                query: super::string(&mut b),
            })
        }
        Some(a)
    }
    pub fn media_for(&self, f: &str) -> Option<Vec<Media>> {
        self.queries(4, f)
    }
    pub fn media(&self) -> Option<Vec<Media>> {
        self.queries(5, "")
    }
}
