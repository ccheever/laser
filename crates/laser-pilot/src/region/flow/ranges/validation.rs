//! @ref LLP 0046.044.001#revision — publish predicates only on the
//! completing edge of a full, read-only traversal.
use super::numbers::{Bits, MAX};
use super::{Access, Op, Program, Reg, State, Test, Views, bit};

// Predicates on a u32 field. Bits in each set name immutable length
// slots, so two equal extents can still be distinguished on later paths.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Facts {
    pub zero: u8,
    pub below: u8,
    pub within: u8,
}
impl Facts {
    pub fn common(self, b: Self) -> Self {
        Self {
            zero: self.zero & b.zero,
            below: self.below & b.below,
            within: self.within & b.within,
        }
    }
    fn also(self, b: Self) -> Self {
        Self {
            zero: self.zero | b.zero,
            below: self.below | b.below,
            within: self.within | b.within,
        }
    }
    pub(super) fn apply(self, s: &mut State, v: &Views, r: Reg) {
        s.num.bits[r].refine(self.zero, 0);
        for (j, &arg) in v.args.iter().enumerate() {
            if self.within & (1 << j) != 0 {
                s.num.limit(
                    r,
                    v.cap(arg),
                    if self.below & (1 << j) != 0 { -1 } else { 0 },
                );
                if self.below & (1 << j) != 0 {
                    s.num.different(r, v.cap(arg));
                }
            }
        }
    }
}

impl State {
    fn facts(&self, v: &Views, r: Reg) -> Facts {
        let mut f = Facts {
            zero: self.num.bits[r].zero,
            ..Facts::default()
        };
        for (j, &arg) in v.args.iter().enumerate() {
            let bound = self.num.bound(r, v.cap(arg));
            if bound <= 0 {
                f.within |= 1 << j;
            }
            if bound < 0 {
                f.below |= 1 << j;
            }
        }
        f
    }
    pub(super) fn conditional(&self, v: &Views, r: Reg) -> Facts {
        if self.num.fixed(r, MAX) {
            // The implication is vacuous when this path has the sentinel.
            Facts {
                zero: 255,
                below: 255,
                within: 255,
            }
        } else {
            self.facts(v, r).also(self.unless_max[r])
        }
    }
}

#[derive(Debug)]
pub(crate) struct Field {
    pub slot: usize,
    pub always: Facts,
    pub unless_max: Facts,
}
#[derive(Debug)]
pub struct Validation {
    pub view: String,
    pub replays: u64,
    pub start: usize,
    pub exit: usize,
    pub stride: usize,
    pub predicates: Vec<String>,
    pub(crate) arg: usize,
    pub(crate) latch: usize,
    pub(crate) args: Vec<usize>,
    pub(crate) fields: Vec<Field>,
    pub(crate) ordered: Vec<(usize, usize)>,
}
impl Validation {
    pub(super) fn apply(&self, s: &mut State, v: &Views, pos: Bits, m: Access) {
        let Some(i) = pos.residue(self.stride) else {
            return;
        };
        for (j, r) in std::iter::once(m.a).chain(m.b).enumerate() {
            let slot = (i + j) % self.stride;
            if let Some(f) = self.fields.iter().find(|f| f.slot == slot) {
                f.always.apply(s, v, r);
                s.unless_max[r] = s.unless_max[r].also(f.unless_max);
            }
        }
        if let Some(b) = m.b
            && i + 1 < self.stride
        {
            if self.ordered.contains(&(i, i + 1)) {
                s.num.limit(m.a, b, 0);
            }
            if self.ordered.contains(&(i + 1, i)) {
                s.num.limit(b, m.a, 0);
            }
        }
    }
    fn describe(&self, p: &Program) -> Vec<String> {
        let mut out = vec![];
        for f in &self.fields {
            for (fact, suffix) in [(f.always, ""), (f.unless_max, " unless u32::MAX")] {
                if !suffix.is_empty() && fact == f.always {
                    continue;
                }
                if fact.zero != 0 {
                    out.push(format!("field {} & {} == 0{suffix}", f.slot, fact.zero));
                }
                for (j, &i) in self.args.iter().enumerate() {
                    if fact.within & (1 << j) != 0 {
                        let cmp = if fact.below & (1 << j) != 0 {
                            "<"
                        } else {
                            "<="
                        };
                        out.push(format!(
                            "field {} {cmp} len({}){suffix}",
                            f.slot, p.r.params[i].name
                        ));
                    }
                }
            }
        }
        for &(i, j) in &self.ordered {
            out.push(format!("field {i} <= field {j}"));
        }
        out
    }
}

fn walk(p: &Program, states: &[State], head: usize, latch: usize) -> Option<Validation> {
    let g = p.g;
    let v = p.v;
    let Op::Memory(first) = p.r.code[head].op else {
        return None;
    };
    let r = first.base;
    let arg = v.arg(g, head, r)?;
    let param = &p.r.params[arg];
    if param.edit || param.bytes != 4 {
        return None;
    }
    // A single entry, forward-only body, one back edge. Branches may
    // leave early, but they cannot take this witness with them.
    for pc in head + 1..=latch {
        if g[pc].pred.iter().any(|&i| i < head || i >= pc) {
            return None;
        }
    }
    let at_zero = |s: &State| s.cursor & bit(r) != 0 && s.num.fixed(r, 0);
    if head == 0 && !at_zero(&v.start(p.r)) {
        return None;
    }
    for &from in &g[head].pred {
        if from == latch {
            continue;
        }
        if from >= head {
            return None;
        }
        for &(kind, to) in &g[from].edges {
            if to == head && !at_zero(&p.edge(from, kind == "taken", states[from].clone())) {
                return None;
            }
        }
    }
    let mut fields = vec![];
    let mut stride = 0;
    let mut live = 0;
    let mut pc = head;
    // A leading sequence of complete loads may skip unused fields.
    // All captured locations must still contain the loaded words at
    // the latch. Neither extra advances nor skipped loads are allowed.
    while pc < latch {
        let Op::Memory(m) = p.r.code[pc].op else {
            break;
        };
        if m.base != r {
            break;
        }
        if !m.load
            || m.bytes != 4
            || m.offset() != 0
            || m.delta < m.size() as i32
            || m.delta % 4 != 0
            || states[pc].footprint(p, pc, m) != Some(arg)
        {
            return None;
        }
        for (j, d) in std::iter::once(m.a).chain(m.b).enumerate() {
            if d >= 16 || live & bit(d) != 0 || d == r {
                return None;
            }
            fields.push((stride + j, d));
            live |= bit(d);
        }
        stride += m.delta as usize / 4;
        pc += 1;
    }
    if !stride.is_power_of_two()
        || stride > 256
        || g[pc..=latch]
            .iter()
            .any(|i| i.writes & (live | bit(r)) != 0)
    {
        return None;
    }
    let last = &states[latch];
    let end = p.edge(latch, false, last.clone());
    if end.cursor & bit(r) == 0
        || !(end.num.fixed(v.left(r), 0)
            || (end.num.bound(r, v.cap(arg)) <= 0 && end.num.bound(v.cap(arg), r) <= 0))
    {
        return None;
    }
    let mut ordered = vec![];
    for &(i, a) in &fields {
        for &(j, b) in &fields {
            if i != j && last.num.bound(a, b) <= 0 {
                ordered.push((i, j));
            }
        }
    }
    let mut pass = Validation {
        arg,
        latch,
        start: head * 4,
        exit: latch * 4,
        stride,
        view: param.name.clone(),
        replays: 0,
        args: v.args.clone(),
        ordered,
        predicates: vec![],
        fields: fields
            .into_iter()
            .map(|(slot, d)| Field {
                slot,
                always: last.facts(v, d),
                unless_max: last.conditional(v, d),
            })
            .collect(),
    };
    pass.predicates = pass.describe(p);
    (!pass.predicates.is_empty()).then_some(pass)
}

pub(super) fn discover(p: &Program, states: &[State]) -> Vec<Validation> {
    let mut passes = vec![];
    for (pc, i) in p.r.code.iter().enumerate() {
        if let Op::Branch(test, h) = i.op
            && !matches!(test, Test::Always)
            && h < pc
            && let Some(pass) = walk(p, states, h, pc)
        {
            passes.push(pass);
            if passes.len() == 16 {
                break;
            }
        }
    }
    passes
}
