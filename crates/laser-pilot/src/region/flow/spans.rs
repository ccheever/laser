//! @ref LLP 0046.045.000#revision — two-sided relations, conditional
//! on this private entry. No inference from replay counts or sampled values.
use super::super::isa::{Access, C, Op, Reg, Test, Z};
use super::super::{Region, Report, Source, Span, SpanCheck};
use super::{Point, bit};
use std::collections::VecDeque;

// @ref LLP 0046.044.000#revision — keep producer storage fixed and
// make the capacity limit explicit before any bit indexing.
const MAX_WORDS: usize = 256;
#[derive(Clone, Copy, Default, Debug, PartialEq)]
struct Origins([u64; MAX_WORDS / 64]);
impl Origins {
    fn record(&mut self, pc: usize) {
        self.0[pc / 64] |= 1u64 << (pc % 64)
    }
    fn merge(self, r: Self) -> Self {
        Self(std::array::from_fn(|i| self.0[i] | r.0[i]))
    }
    fn offsets(self) -> Vec<usize> {
        (0..MAX_WORDS)
            .filter(|&i| self.0[i / 64] & (1u64 << (i % 64)) != 0)
            .map(|i| 4 * i)
            .collect()
    }
}

fn entry(r: &Region, reg: Reg) -> Option<Source> {
    r.bindings.iter().find(|(n, _)| *n == reg).map(|(_, s)| *s)
}
pub(super) fn previous(g: &[Point], pc: usize) -> Option<usize> {
    if pc == 0 {
        return None;
    }
    let &[pred] = g[pc].pred.as_slice() else {
        return None;
    };
    Some(pred)
}
fn fixed(g: &[Point], r: Reg) -> bool {
    g.iter().all(|p| p.writes & bit(r) == 0)
}

#[derive(Clone, Copy)]
struct Candidate {
    view: usize,
    base: Reg,
    count: Reg,
    stride: i64,
    // None denotes the whole view, traversed from its start. A pair
    // gives the lower and upper arguments of a reverse interval.
    interval: Option<(usize, usize)>,
}

// For a forward cursor, H-p >= stride*n+adjustment, p-L >= other.
// Reverse interchanges the sides. A lower bound may weaken at a join.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Margins {
    adjustment: i64,
    other: i64,
}

impl Margins {
    const INITIAL: Self = Self {
        adjustment: 0,
        other: 0,
    };
    fn covers(self, c: Candidate, positive: bool, m: Access) -> bool {
        let available = self.adjustment + if positive { c.stride } else { 0 };
        let (before, after) = if c.interval.is_some() {
            (available, self.other)
        } else {
            (self.other, available)
        };
        let start = i64::from(m.offset());
        let end = start + m.size() as i64;
        let next = i64::from(m.delta);
        before >= 0
            && after >= 0
            && -before <= start
            && end <= after
            && -before <= next
            && next <= after
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Facts {
    bounds: Option<Margins>,
    original: bool,
    positive: bool,
    producers: Origins,
}
impl Facts {
    fn meet(self, b: Self) -> Self {
        let bounds = self.bounds.zip(b.bounds).map(|(x, y)| Margins {
            adjustment: x.adjustment.min(y.adjustment),
            other: x.other.min(y.other),
        });
        Self {
            bounds,
            original: self.original && b.original,
            positive: self.positive && b.positive,
            producers: self.producers.merge(b.producers),
        }
    }
}

impl Candidate {
    fn start(self, r: &Region) -> Facts {
        let tied = self.interval.is_some()
            || matches!(entry(r,self.count),Some(Source::Length(v,_)) if v==self.view)
            || matches!(entry(r,self.count),Some(Source::MinLength(mask)) if mask & (1 << self.view) != 0);
        Facts {
            bounds: tied.then_some(Margins::INITIAL),
            original: true,
            positive: false,
            producers: Origins::default(),
        }
    }
    fn edge(self, r: &Region, g: &[Point], pc: usize, taken: bool, mut f: Facts) -> Facts {
        let op = r.code[pc].op;
        let writes = g[pc].writes;
        if writes & bit(self.base) != 0 {
            f.original = false;
            f.bounds = f.bounds.and_then(|mut b| {
                let Op::Memory(m) = op else { return None };
                if m.base != self.base || !m.updates() || !b.covers(self, f.positive, m) {
                    return None;
                }
                let advance = if self.interval.is_some() {
                    -i64::from(m.delta)
                } else {
                    i64::from(m.delta)
                };
                b.adjustment -= advance;
                b.other += advance;
                Some(b)
            });
            f.producers.record(pc);
        }
        if writes & bit(self.count) != 0 {
            match op {
                // The original count and every justified decrement fit u32.
                Op::Lsr(_, a, 0) if a == self.count => (),
                Op::Sub(_, a, 1, _) if a == self.count && f.positive => {
                    if let Some(ref mut b) = f.bounds {
                        b.adjustment += self.stride
                    }
                    f.positive = false;
                    f.original = false;
                }
                _ => {
                    f.bounds = None;
                    f.original = false;
                    f.positive = false
                }
            }
            f.producers.record(pc);
        }
        match op {
            Op::Branch(Test::Zero(a, _, zero), _) if a == self.count => {
                f.positive = zero != taken;
                f.producers.record(pc)
            }
            Op::Branch(Test::Bit(Z, sense), _) => {
                let Some(prev) = g[pc].incoming.and_then(|s| s.guard(r, Z)) else {
                    return f;
                };
                let equal = sense == taken;
                match r.code[prev].op {
                    Op::Sub(d, a, 1, true) if d == self.count && a == self.count => {
                        f.positive = !equal;
                        f.producers.record(pc);
                        f.producers.record(prev)
                    }
                    Op::Cmp(a, b)
                        if equal
                            && f.original
                            && self.interval.is_none()
                            && (a == self.count || b == self.count) =>
                    {
                        let other = if a == self.count { b } else { a };
                        if fixed(g, other)
                            && matches!((entry(r,self.count),entry(r,other)),(Some(Source::Length(_,d)),Some(Source::Length(v,e))) if v==self.view && d==e)
                        {
                            f.bounds = Some(Margins::INITIAL);
                            f.producers.record(pc);
                            f.producers.record(prev)
                        }
                    }
                    _ => (),
                }
            }
            _ => (),
        }
        f
    }

    fn infer(self, r: &Region, g: &[Point]) -> Option<Vec<Facts>> {
        let mut states = vec![None; g.len()];
        states[0] = Some(self.start(r));
        let mut queue = VecDeque::from([0]);
        let mut budget = 32 * g.len();
        while let Some(pc) = queue.pop_front() {
            budget = budget.checked_sub(1)?;
            for &(kind, to) in &g[pc].edges {
                let out = self.edge(r, g, pc, kind == "taken", states[pc]?);
                let next = states[to].map_or(out, |old| old.meet(out));
                if states[to] != Some(next) {
                    states[to] = Some(next);
                    queue.push_back(to)
                }
            }
        }
        let states = states.into_iter().collect::<Option<Vec<_>>>()?;
        self.inductive(r, g, &states).then_some(states)
    }

    // Recheck the candidate independently of worklist order. We still
    // trust the operand model and transfers. No theorem is emitted here.
    fn inductive(self, r: &Region, g: &[Point], states: &[Facts]) -> bool {
        if states[0].meet(self.start(r)) != states[0] {
            return false;
        }
        for (pc, p) in g.iter().enumerate() {
            for &(kind, to) in &p.edges {
                let out = self.edge(r, g, pc, kind == "taken", states[pc]);
                if states[to].meet(out) != states[to] {
                    return false;
                }
            }
        }
        true
    }
    // A wider interval cannot justify writes to a narrower one.
    // Without a unique scope, keep the write obligation open.
    fn unique_write_scope(self, r: &Region) -> bool {
        r.bindings.iter().all(|(_, s)| match *s {
            Source::Groups(lo, hi, _) => self.interval == Some((lo, hi)),
            _ => true,
        })
    }
    fn evidence(self, r: &Region, f: Facts, m: Access) -> Option<Span> {
        let b = f.bounds?;
        if !m.load && !self.unique_write_scope(r) {
            return None;
        }
        if m.base != self.base || !b.covers(self, f.positive, m) {
            return None;
        }
        let view = &r.params[self.view].name;
        let (scope, front, other) = if let Some((lo, hi)) = self.interval {
            (
                format!("{view}[{}..{}]", r.params[lo].name, r.params[hi].name),
                "before",
                "after",
            )
        } else {
            (view.clone(), "after", "before")
        };
        let count = self.count;
        let stride = self.stride;
        let min_count = usize::from(f.positive);
        let n = if self.interval.is_some() {
            format!("x{count}")
        } else {
            format!("w{count}")
        };
        let requires = format!(
            "{scope} at x{}, count {n} >= {min_count}, bytes {front} >= {stride}*{n} {:+}, bytes {other} >= {}",
            self.base, b.adjustment, b.other
        );
        Some(Span {
            rule: "counted",
            requires,
            producer_offsets: f.producers.offsets(),
            check: SpanCheck::Counted {
                count,
                stride,
                interval: self.interval,
                positive: f.positive,
                adjustment: b.adjustment,
                other: b.other,
            },
        })
    }
}

// A nonnegative, zero-extended index less than floor(len/k) leaves a
// full k elements. Restrict the producer chain to unique predecessors.
// The guard is an essential premise even when it never fails in replay.
fn guarded(r: &Region, g: &[Point], pc: usize, m: Access) -> Option<Span> {
    if !m.load || m.offset() != 0 || m.updates() {
        return None;
    }
    let add = previous(g, pc)?;
    let Op::Add(d, base, index, shift) = r.code[add].op else {
        return None;
    };
    if d != m.base || d == index || !fixed(g, base) || g[add].incoming?.cleared & bit(index) == 0 {
        return None;
    }
    let branch = previous(g, add)?;
    let Op::Branch(Test::Bit(C, sense), _) = r.code[branch].op else {
        return None;
    };
    // Both successors may target the same instruction. In that case
    // previous() sees two predecessors, so no comparison transfers.
    let lower = if sense { 1 } else { 0 };
    if g[branch].edges[lower].1 != add {
        return None;
    }
    let cmp = g[branch].incoming?.guard(r, C)?;
    let Op::Cmp(a, cap) = r.code[cmp].op else {
        return None;
    };
    if a != index || !fixed(g, cap) {
        return None;
    }
    let mut definition = cmp;
    for _ in 0..g.len() {
        definition = previous(g, definition)?;
        if g[definition].writes & bit(index) != 0 {
            break;
        }
    }
    if super::extended(r.code[definition].op) & bit(index) == 0 {
        return None;
    }
    let Source::Length(view, divisor) = entry(r, cap)? else {
        return None;
    };
    let Source::Address(origin, None) = entry(r, base)? else {
        return None;
    };
    let scale = 1u64 << shift;
    let bytes = r.params[view].bytes as u64 * u64::from(divisor);
    if origin != view || scale > bytes || m.size() as u64 > bytes {
        return None;
    }
    let name = &r.params[view].name;
    Some(Span {
        rule: "guarded_index",
        requires: format!(
            "x{index} < len({name})/{divisor}, x{d} = base({name}) + {scale}*x{index} bytes"
        ),
        producer_offsets: vec![definition * 4, cmp * 4, branch * 4, add * 4],
        check: SpanCheck::Indexed {
            index,
            divisor,
            scale,
        },
    })
}

fn premises(r: &Region) -> Vec<String> {
    let mut facts =
        vec!["live disjoint edits and initialized slices with exact u32 lengths".into()];
    let name = |i: usize| r.params[i].name.as_str();
    for &(reg, source) in &r.bindings {
        match source {
            Source::Address(view, at) => {
                let i = at.map_or("0", name);
                facts.push(format!(
                    "x{reg} = {} base + {i} * {} bytes, {i} <= len({})",
                    name(view),
                    r.params[view].bytes,
                    name(view)
                ))
            }
            Source::Length(view, d) => facts.push(format!(
                "w{reg} = floor(len({})/{d}), upper bits unspecified",
                name(view)
            )),
            Source::MinLength(mask) => facts.push(format!(
                "w{reg} = minlen({}) in elements, upper bits unspecified",
                super::super::members(mask)
                    .map(name)
                    .collect::<Vec<_>>()
                    .join(",")
            )),
            Source::Groups(lo, hi, d) => facts.push(format!(
                "{} <= {}, x{reg} * {d} = {} - {} without wrap",
                name(lo),
                name(hi),
                name(hi),
                name(lo)
            )),
            _ => (),
        }
    }
    facts
}

pub(super) fn analyze(r: &Region, g: &[Point], report: &mut Report) {
    report.premises = premises(r);
    report.input_locations = r.bindings.len();
    report.output_locations = r.outputs.len();
    if !report.diagnostics.is_empty() {
        report.spans = "blocked by graph diagnostics";
        return;
    }
    if g.len() > MAX_WORDS {
        report.spans = "open above 256 words";
        return;
    }
    report.spans = "conditional on entry";
    for &(base, source) in &r.bindings {
        let Source::Address(view, at) = source else {
            continue;
        };
        for &(count, size) in &r.bindings {
            let (interval, group) = match (at, size) {
                (None, Source::Length(_, d)) => (None, d),
                (None, Source::MinLength(mask)) if mask & (1 << view) != 0 => (None, 1),
                (Some(end), Source::Groups(lo, hi, d)) if end == hi => (Some((lo, hi)), d),
                _ => continue,
            };
            let c = Candidate {
                base,
                view,
                count,
                interval,
                stride: i64::from(group) * r.params[view].bytes as i64,
            };
            let Some(facts) = c.infer(r, g) else {
                report.spans = "conditional, some candidates incomplete";
                continue;
            };
            for (pc, site) in report.instructions.iter_mut().enumerate() {
                if let (Op::Memory(m), Some(foot)) = (r.code[pc].op, &mut site.memory)
                    && foot.conditional.is_none()
                    && foot.view.as_deref() == Some(&r.params[view].name)
                {
                    foot.conditional = c.evidence(r, facts[pc], m);
                }
            }
        }
    }
    for (pc, site) in report.instructions.iter_mut().enumerate() {
        if let (Op::Memory(m), Some(foot)) = (r.code[pc].op, &mut site.memory)
            && foot.conditional.is_none()
        {
            foot.conditional = guarded(r, g, pc, m);
        }
    }
    super::ranges::analyze(r, g, report);
}
