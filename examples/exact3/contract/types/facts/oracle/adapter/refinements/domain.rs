use crate::{
    fa::{k, text},
    fa_input::{pair, tag},
    Ty,
};
use contract_syntax::ast::vnext::RefinementKind;

#[derive(Debug, Clone, Copy)]
pub(super) struct Interval {
    pub(super) lo: f64,
    pub(super) hi: f64,
    pub(super) not_nan: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SeqFact {
    Unknown,
    Empty,
    NonEmpty,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct VarFact {
    pub(super) num: Interval,
    pub(super) seq: SeqFact,
}

const BLANK: Interval = Interval {
    lo: 0.,
    hi: 0.,
    not_nan: false,
};
pub(super) fn seq(n: u32) -> SeqFact {
    [SeqFact::Unknown, SeqFact::Empty, SeqFact::NonEmpty][n as usize]
}
fn packet(op: u32, x: Interval, s: u32, y: Interval, t: u32) -> [u32; 11] {
    pair(op, (x.lo, x.hi, x.not_nan, s), (y.lo, y.hi, y.not_nan, t))
}
fn invoke(p: [u32; 11], out: &mut [u8]) -> u32 {
    let result = k::ct_facts_interval(&p, &[], &[], &[], &[], &mut [], out).unwrap();
    assert_eq!(result as u32 as usize, out.len());
    (result >> 32) as u32
}
fn query(op: u32, x: Interval, s: u32, y: Interval, t: u32) -> VarFact {
    let mut bytes = [0; 16];
    let code = invoke(packet(op, x, s, y, t), &mut bytes);
    let read = |start| f64::from_le_bytes(bytes[start..start + 8].try_into().unwrap());
    VarFact {
        num: Interval {
            lo: read(0),
            hi: read(8),
            not_nan: code & 1 != 0,
        },
        seq: seq(code >> 1),
    }
}
fn describe(op: u32, x: Interval) -> String {
    text(
        k::ct_facts_describe,
        &packet(op, x, 0, BLANK, 0),
        "",
        "",
        "",
        "",
    )
    .1
}
impl PartialEq for Interval {
    fn eq(&self, rhs: &Self) -> bool {
        invoke(packet(20, *self, 0, *rhs, 0), &mut []) != 0
    }
}
impl Eq for Interval {}
impl Interval {
    fn unary(self, op: u32) -> Self {
        query(op, self, 0, BLANK, 0).num
    }
    fn binary(self, op: u32, y: Self) -> Self {
        query(op, self, 0, y, 0).num
    }
    pub(super) fn top() -> Self {
        BLANK.unary(0)
    }
    pub(super) fn finite_any() -> Self {
        BLANK.unary(1)
    }
    pub(super) fn point(x: f64) -> Self {
        Self { lo: x, ..BLANK }.unary(2)
    }
    pub(super) fn from_range(lo: f64, hi: f64) -> Self {
        Self { lo, hi, ..BLANK }.unary(3)
    }
    pub(super) fn join(self, y: Self) -> Self {
        self.binary(4, y)
    }
    pub(super) fn neg(self) -> Self {
        self.unary(5)
    }
    pub(super) fn add(self, y: Self) -> Self {
        self.binary(6, y)
    }
    pub(super) fn sub(self, y: Self) -> Self {
        self.binary(7, y)
    }
    pub(super) fn mul(self, y: Self) -> Self {
        self.binary(8, y)
    }
    pub(super) fn div(self, y: Self) -> Self {
        self.binary(9, y)
    }
    pub(super) fn rem(self, y: Self) -> Self {
        self.binary(10, y)
    }
    pub(super) fn js_min(self, y: Self) -> Self {
        self.binary(11, y)
    }
    pub(super) fn js_max(self, y: Self) -> Self {
        self.binary(12, y)
    }
    pub(super) fn abs_of(self) -> Self {
        self.unary(13)
    }
    pub(super) fn floor(self) -> Self {
        self.unary(14)
    }
    pub(super) fn ceil(self) -> Self {
        self.unary(15)
    }
    pub(super) fn round(self) -> Self {
        self.unary(16)
    }
    pub(super) fn is_finite(self) -> bool {
        invoke(packet(19, self, 0, BLANK, 0), &mut []) != 0
    }
    pub(super) fn describe(self) -> String {
        describe(0, self)
    }
}
pub(super) fn round_down(x: f64) -> f64 {
    Interval { lo: x, ..BLANK }.unary(17).lo
}
pub(super) fn round_up(x: f64) -> f64 {
    Interval { lo: x, ..BLANK }.unary(18).lo
}
impl SeqFact {
    pub(super) fn join(self, y: Self) -> Self {
        seq(invoke(
            packet(21, BLANK, self as u32, BLANK, y as u32),
            &mut [],
        ))
    }
}
fn kind_data(kind: &RefinementKind) -> (u32, Interval) {
    match kind {
        RefinementKind::Range { min, max } => (
            1,
            Interval {
                lo: *min,
                hi: *max,
                ..BLANK
            },
        ),
        RefinementKind::NonEmpty => (2, BLANK),
    }
}
impl VarFact {
    pub(super) fn from_kind(kind: &RefinementKind) -> Self {
        let (k, x) = kind_data(kind);
        query(22, x, k, BLANK, 0)
    }
    pub(super) fn from_ty(t: &Ty) -> Self {
        query(23, BLANK, tag(t), BLANK, 0)
    }
    pub(super) fn join(self, y: Self) -> Self {
        query(24, self.num, self.seq as u32, y.num, y.seq as u32)
    }
}
impl Default for VarFact {
    fn default() -> Self {
        query(25, BLANK, 0, BLANK, 0)
    }
}
pub(super) fn describe_kind(k: &RefinementKind) -> String {
    let (op, v) = kind_data(k);
    describe(op, v)
}

// The byte image belongs to K. Rust only holds it between calls.
// Cloning a scope copies a published image without exposing a
// mutable reference to its ancestor.
#[derive(Default, Debug, Clone, PartialEq, Eq)]
pub(super) struct FactEnv(Vec<u8>);
impl FactEnv {
    pub(super) fn new() -> Self {
        Self::default()
    }
    pub(super) fn get(&self, key: &str) -> Option<VarFact> {
        let result = self.lookup(key)?;
        Some(super::eval::decode(
            u32::from_le_bytes(result[..4].try_into().unwrap()),
            &result[4..],
        ))
    }
    pub(super) fn lookup(&self, key: &str) -> Option<[u8; 20]> {
        let mut result = [0; 20];
        let r = k::ct_facts_store(
            &[0],
            &self.0,
            key.as_bytes(),
            &[],
            &[],
            &mut [],
            &mut result,
        )
        .unwrap();
        if r == 0 {
            return None;
        }
        assert_eq!(r, 0x100000014);
        Some(result)
    }
    pub(super) fn insert(&mut self, key: String, v: VarFact) -> bool {
        let mut p = vec![1];
        crate::fa_input::arg(&mut p, super::eval::raw(v));
        self.publish(&key, &p)
    }
    pub(super) fn publish(&mut self, key: &str, p: &[u32]) -> bool {
        let mut next = vec![0; self.0.len() + 24 + key.len()];
        let r =
            k::ct_facts_store(p, &self.0, key.as_bytes(), &[], &[], &mut [], &mut next).unwrap();
        assert!(r as u32 as usize <= next.len());
        next.truncate(r as u32 as usize);
        self.0 = next;
        r >> 32 != 0
    }
    pub(super) fn keys(&self) -> Vec<String> {
        let (_, data) = crate::fa::ask(k::ct_facts_store, &[2], &self.0, "", "", &[]);
        let mut rest = data.as_slice();
        let mut names = vec![];
        while !rest.is_empty() {
            let size = u32::from_le_bytes(rest[..4].try_into().unwrap()) as usize;
            names.push(String::from_utf8(rest[4..4 + size].to_vec()).unwrap());
            rest = &rest[4 + size..];
        }
        names
    }
}
impl<const N: usize> From<[(String, VarFact); N]> for FactEnv {
    fn from(values: [(String, VarFact); N]) -> Self {
        values.into_iter().collect()
    }
}
impl FromIterator<(String, VarFact)> for FactEnv {
    fn from_iter<T: IntoIterator<Item = (String, VarFact)>>(it: T) -> Self {
        let mut image = Self::new();
        for (k, v) in it {
            image.insert(k, v);
        }
        image
    }
}
