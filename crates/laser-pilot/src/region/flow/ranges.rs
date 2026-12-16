//! @ref LLP 0046.044.001#revision — bounded inference for whole views.
//! First solve without any knowledge of memory contents. Only that
//! solution may propose immutable field predicates for a second pass.
mod numbers;
mod validation;

use super::super::isa::{Access, C, Op, Reg, Test, Width, Z};
use super::super::{Region, Report, Source, Span, SpanCheck};
use super::{Cell, Point, bit, registers};
use numbers::{MAX, Numbers, ZERO};
use std::collections::BTreeSet;
use validation::Facts;
pub use validation::Validation;

#[derive(Debug, Clone, PartialEq)]
struct State {
    num: Numbers,
    // A scalar node always describes the low W bits. Only 'whole' also
    // describes X. A cursor node names an element position, with a
    // complementary node for the distance to the end of the same view.
    whole: u64,
    cursor: u64,
    unless_max: [Facts; 16],
    published: u64,
}

struct Views {
    args: Vec<usize>,
}
impl Views {
    fn cap(&self, arg: usize) -> usize {
        ZERO + 1 + self.args.iter().position(|&i| i == arg).unwrap()
    }
    fn left(&self, r: Reg) -> usize {
        ZERO + 1 + self.args.len() + r
    }
    fn arg(&self, g: &[Point], pc: usize, r: Reg) -> Option<usize> {
        match g[pc].incoming?.cell[r] {
            Cell::Address(i, _) => Some(i),
            _ => None,
        }
    }
    fn start(&self, r: &Region) -> State {
        let mut s = State {
            num: Numbers::new(self.left(16)),
            whole: 0,
            cursor: 0,
            unless_max: [Facts::default(); 16],
            published: 0,
        };
        for &(reg, src) in &r.bindings {
            match src {
                Source::Length(i, 1) => s.num.assign(reg, self.cap(i), 0),
                Source::Address(i, None) => {
                    s.cursor |= bit(reg);
                    s.num.assign(reg, ZERO, 0);
                    s.num.assign(self.left(reg), self.cap(i), 0);
                }
                _ => (),
            }
        }
        s
    }
}

impl State {
    fn join(&mut self, b: &Self, v: &Views, widen: bool) {
        for r in 0..16 {
            self.unless_max[r] = self.conditional(v, r).common(b.conditional(v, r));
        }
        self.whole &= b.whole;
        self.cursor &= b.cursor;
        self.published &= b.published;
        self.num.join(&b.num, widen);
    }
    fn kill(&mut self, v: &Views, r: Reg) {
        self.num.forget(r);
        self.num.forget(v.left(r));
        self.cursor &= !bit(r);
        self.whole &= !bit(r);
        self.unless_max[r] = Facts::default();
    }
    fn scalar(&mut self, v: &Views, d: Reg, a: Reg, k: i64) {
        let extra = self.unless_max[a];
        self.num.assign(d, a, k);
        self.whole |= bit(d);
        self.cursor &= !bit(d);
        self.num.forget(v.left(d));
        self.unless_max[d] = if k == 0 { extra } else { Facts::default() };
    }
    fn pointer(&mut self, v: &Views, d: Reg, a: Reg, k: i64) {
        self.num.assign(d, a, k);
        self.num.assign(v.left(d), v.left(a), -k);
        self.cursor |= bit(d);
        self.whole &= !bit(d);
        self.unless_max[d] = Facts::default();
    }
    fn space(&self, v: &Views, a: Reg, cap: usize) -> i64 {
        self.num.min(v.left(a)).max(-self.num.bound(a, cap))
    }
    fn advance(&mut self, v: &Views, d: Reg, a: Reg, arg: usize, k: i64) {
        let cap = v.cap(arg);
        if self.cursor & bit(a) == 0 || k > self.space(v, a, cap) {
            self.kill(v, d);
            return;
        }
        self.num.limit(a, cap, -k);
        self.num.limit(ZERO, v.left(a), -k);
        self.pointer(v, d, a, k);
    }
    fn footprint(&self, p: &Program, pc: usize, m: Access) -> Option<usize> {
        if self.cursor & bit(m.base) == 0 || m.offset() != 0 || m.delta < 0 {
            return None;
        }
        let arg = p.v.arg(p.g, pc, m.base)?;
        let width = p.r.params[arg].bytes;
        let need = m.size().max(m.delta as usize).div_ceil(width);
        (self.space(p.v, m.base, p.v.cap(arg)) >= need as i64).then_some(arg)
    }
    fn add_index(&mut self, p: &Program, pc: usize, d: Reg, a: Reg, i: Reg, k: u32) {
        let v = p.v;
        if self.whole & bit(i) == 0 || self.cursor & bit(a) == 0 {
            self.kill(v, d);
            return;
        }
        let Some(arg) = v.arg(p.g, pc, a) else {
            self.kill(v, d);
            return;
        };
        if self.num.fixed(i, 0) {
            self.pointer(v, d, a, 0);
        } else if self.num.fixed(a, 0)
            && (1u64 << k) == p.r.params[arg].bytes as u64
            && self.num.bound(i, v.cap(arg)) <= 0
        {
            let min_space = -self.num.bound(i, v.cap(arg));
            self.num.assign(d, i, 0);
            self.num.forget(v.left(d));
            self.num.limit(ZERO, v.left(d), -min_space);
            self.cursor |= bit(d);
            self.whole &= !bit(d);
            self.unless_max[d] = Facts::default();
        } else {
            self.kill(v, d);
        }
    }

    fn access(&mut self, p: &Program, pc: usize, m: Access) {
        let v = p.v;
        let covered = self.footprint(p, pc, m);
        let position = self.num.bits[m.base];
        if m.load {
            for reg in std::iter::once(m.a).chain(m.b).filter(|&x| x < 16) {
                self.kill(v, reg);
                if m.bytes <= 4 {
                    self.whole |= bit(reg);
                }
            }
            if let Some(i) = covered
                && m.bytes == 4
            {
                for (j, pass) in p.validations.iter().enumerate() {
                    if self.published & bit(j) != 0 && pass.arg == i {
                        pass.apply(self, v, position, m);
                    }
                }
            }
        }
        if m.updates() {
            if let Some(i) = covered {
                let width = p.r.params[i].bytes as i64;
                if i64::from(m.delta) % width == 0 {
                    self.advance(v, m.base, m.base, i, i64::from(m.delta) / width);
                    return;
                }
            }
            self.kill(v, m.base);
        }
    }

    fn test(&mut self, p: &Program, pc: usize, test: Test, taken: bool) {
        match test {
            Test::BitZero(a, n, zero) if n < 8 => {
                if zero == taken {
                    self.num.bits[a].refine(1 << n, 0);
                    for &i in &p.v.args {
                        let cap = p.v.cap(i);
                        if self.num.bound(a, cap) <= 0 && self.num.bound(cap, a) <= 0 {
                            self.num.bits[cap].refine(1 << n, 0);
                        }
                    }
                } else {
                    self.num.bits[a].refine(0, 1 << n);
                }
            }
            Test::Zero(a, w, zero) => {
                if zero == taken {
                    self.num.equal(a, ZERO);
                } else if w == Width::W || self.whole & bit(a) != 0 {
                    self.num.different(a, ZERO);
                }
            }
            Test::Bit(flag, sense) => {
                // Only a unique immediate incoming instruction can supply
                // both the flags and the operands still in these registers.
                let Some(before) = super::spans::previous(p.g, pc) else {
                    return;
                };
                let yes = sense == taken;
                match (p.r.code[before].op, flag) {
                    (Op::Cmp(a, b), Z) => {
                        if yes {
                            self.num.equal(a, b)
                        } else {
                            self.num.different(a, b)
                        }
                    }
                    (Op::Cmp(a, b), C) => {
                        if yes {
                            self.num.limit(b, a, 0)
                        } else {
                            self.num.limit(a, b, -1);
                            self.num.different(a, b)
                        }
                    }
                    (Op::Cmn(a, 1), Z) => {
                        if yes {
                            self.num.limit(ZERO, a, -MAX);
                        } else {
                            self.unless_max[a].apply(self, p.v, a);
                        }
                    }
                    (Op::Sub(d, _, _, true), Z) => {
                        if yes {
                            self.num.equal(d, ZERO);
                        } else if self.whole & bit(d) != 0 {
                            self.num.different(d, ZERO);
                        }
                    }
                    _ => (),
                }
            }
            _ => (),
        }
    }
}

struct Program<'a> {
    r: &'a Region<'a>,
    g: &'a [Point],
    v: &'a Views,
    validations: &'a [Validation],
}
impl Program<'_> {
    fn edge(&self, pc: usize, taken: bool, mut s: State) -> State {
        let op = self.r.code[pc].op;
        let v = self.v;
        match op {
            Op::Branch(t, _) => s.test(self, pc, t, taken),
            Op::Move(d, k) => {
                s.kill(v, d);
                s.num.assign(d, ZERO, i64::from(k));
                s.whole |= bit(d);
            }
            Op::Lsr(d, a, 0) => s.scalar(v, d, a, 0),
            Op::Lsr(d, _, _) => {
                s.kill(v, d);
                s.whole |= bit(d);
            }
            Op::Add(d, a, i, k) => s.add_index(self, pc, d, a, i, k),
            Op::AddImm(d, a, k) if s.cursor & bit(a) != 0 => {
                let i = v.arg(self.g, pc, a).unwrap();
                let width = self.r.params[i].bytes as i64;
                if i64::from(k) % width == 0 {
                    s.advance(v, d, a, i, i64::from(k) / width);
                } else {
                    s.kill(v, d);
                }
            }
            Op::AddImm(d, a, k) if s.whole & bit(a) != 0 && s.num.headroom(a) >= i64::from(k) => {
                s.scalar(v, d, a, i64::from(k));
            }
            Op::Sub(d, a, k, _) if s.whole & bit(a) != 0 && s.num.min(a) >= i64::from(k) => {
                s.scalar(v, d, a, -i64::from(k));
            }
            Op::Memory(m) => s.access(self, pc, m),
            _ => {
                for d in registers(self.g[pc].writes & 0xffff) {
                    s.kill(v, d)
                }
            }
        }
        for (n, pass) in self.validations.iter().enumerate() {
            if (pc == pass.latch && !taken) || s.num.fixed(v.cap(pass.arg), 0) {
                s.published |= bit(n);
            }
        }
        s
    }

    fn solve(&self) -> Option<Vec<State>> {
        let g = self.g;
        let mut states = vec![None; g.len()];
        states[0] = Some(self.v.start(self.r));
        let mut work = BTreeSet::from([0]);
        let mut budget = 32 * g.len();
        while let Some(pc) = work.pop_first() {
            budget = budget.checked_sub(1)?;
            for &(kind, to) in &g[pc].edges {
                let mut next = self.edge(pc, kind == "taken", states[pc].clone()?);
                if let Some(old) = &states[to] {
                    let mut joined = old.clone();
                    joined.join(&next, self.v, to <= pc);
                    if joined == *old {
                        continue;
                    }
                    next = joined;
                }
                states[to] = Some(next);
                work.insert(to);
            }
        }
        let states = states.into_iter().collect::<Option<Vec<_>>>()?;
        // No dependence on the discovery order. Check entry, both
        // outcomes even for a shared destination, and every back edge.
        let admits = |to: usize, s: State| {
            let mut t = states[to].clone();
            t.join(&s, self.v, false);
            let mut expected = states[to].clone();
            for i in 0..16 {
                t.unless_max[i] = t.conditional(self.v, i);
                expected.unless_max[i] = expected.conditional(self.v, i);
            }
            t == expected
        };
        if !admits(0, self.v.start(self.r)) {
            return None;
        }
        for (pc, point) in g.iter().enumerate() {
            for &(kind, to) in &point.edges {
                if !admits(to, self.edge(pc, kind == "taken", states[pc].clone())) {
                    return None;
                }
            }
        }
        Some(states)
    }
}

// A conservative support set. Include every scalar or control operation
// on an incoming path, including the loop latch where appropriate.
fn producers(g: &[Point], pc: usize) -> Vec<usize> {
    let mut work = g[pc].pred.clone();
    let mut seen = vec![false; g.len()];
    while let Some(i) = work.pop() {
        if !seen[i] {
            seen[i] = true;
            work.extend(&g[i].pred);
        }
    }
    (0..g.len())
        .filter(|&i| {
            seen[i]
                && (g[i].writes & 0xffff != 0
                    || g[i].writes & super::FLAGS != 0
                    || g[i].edges.len() == 2)
        })
        .map(|i| 4 * i)
        .collect()
}
pub(super) fn analyze(r: &Region, g: &[Point], report: &mut Report) {
    if r.bindings.iter().any(|(_, s)| {
        matches!(s, Source::Groups(..) | Source::Address(_, Some(_)))
            || matches!(s,Source::Length(_,d) if *d!=1)
    }) || report
        .instructions
        .iter()
        .all(|s| s.memory.as_ref().is_none_or(|m| m.conditional.is_some()))
    {
        return;
    }
    let args = r
        .params
        .iter()
        .enumerate()
        .filter_map(|(i, p)| p.slice.then_some(i))
        .collect::<Vec<_>>();
    if args.len() > 8 {
        report.spans = "conditional, relation budget exceeded";
        return;
    }
    let v = Views { args };
    let p = Program {
        r,
        g,
        v: &v,
        validations: &[],
    };
    let Some(first) = p.solve() else {
        report.spans = "conditional, incomplete range analysis";
        return;
    };
    let passes = validation::discover(&p, &first);
    let p = Program {
        validations: &passes,
        ..p
    };
    let states = if passes.is_empty() {
        first
    } else {
        drop(first);
        let Some(states) = p.solve() else {
            report.spans = "conditional, incomplete validation analysis";
            return;
        };
        states
    };
    for (pc, (site, s)) in report.instructions.iter_mut().zip(&states).enumerate() {
        let Op::Memory(m) = r.code[pc].op else {
            continue;
        };
        let Some(foot) = &mut site.memory else {
            continue;
        };
        if foot.conditional.is_some() {
            continue;
        }
        let Some(arg) = s.footprint(&p, pc, m) else {
            continue;
        };
        let view = &r.params[arg];
        if (!m.load && !view.edit) || foot.view.as_deref() != Some(&view.name) {
            continue;
        }
        let remaining = s.space(&v, m.base, v.cap(arg));
        let published = registers(s.published)
            .map(|i| 4 * passes[i].latch)
            .collect::<Vec<_>>();
        let requires = format!(
            "x{} is at an element boundary in {}, at least {remaining} elements remain, established validations {published:?}",
            m.base, view.name
        );
        foot.conditional = Some(Span {
            rule: "element_range",
            requires,
            producer_offsets: producers(g, pc),
            check: SpanCheck::Elements {
                arg,
                remaining,
                published: s.published,
            },
        });
    }
    report.validations = passes;
}
