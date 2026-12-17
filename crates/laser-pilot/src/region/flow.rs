//! @ref LLP 0046.045#2-bind-a-fact-to-an-edge-and-a-storage-version
//! Definite definitions and loan facts meet across *all* incoming edges.
//! Liveness flows backwards independently, including through back edges.
use super::isa::{self, FLAGS, Op, Reg, Test, V, Width, Z};
use super::{Edge, Footprint, Region, Report, Site, Source};
use std::collections::VecDeque;
mod claims;
mod ranges;
pub(super) mod reads;
mod spans;
pub use ranges::{Loan, Validation};

fn bit(r: Reg) -> u64 {
    1 << r
}
fn registers(mask: u64) -> impl Iterator<Item = usize> {
    (0..=V).filter(move |&r| mask & bit(r) != 0)
}
fn names(mask: u64) -> Vec<String> {
    registers(mask).map(isa::name).collect()
}

fn data_registers(m: isa::Access) -> u64 {
    m.registers().fold(0, |mask, r| mask | bit(r))
}

// Binding W only promises 32 low bits. Writing W defines all 64.
// The return edge consumes the result in its declared register view.
fn low(op: Op, outputs: &[(Reg, Width)]) -> u64 {
    match op {
        Op::Ret => outputs
            .iter()
            .filter(|(_, w)| *w == Width::W)
            .fold(0, |m, (r, _)| m | bit(*r)),
        Op::Branch(Test::BitZero(r, n, _), _) if n < 32 => bit(r),
        Op::Cmp(a, b) => bit(a) | bit(b),
        Op::Cmn(a, _) | Op::Lsr(_, a, _) | Op::Branch(Test::Zero(a, Width::W, _), _) => bit(a),
        Op::Memory(m) if !m.load && m.a < super::isa::VECTOR && m.bytes <= 4 => {
            data_registers(m) & !bit(m.base)
        }
        _ => 0,
    }
}
fn extended(op: Op) -> u64 {
    match op {
        Op::Lsr(d, ..) => bit(d),
        Op::Memory(m) if m.load && m.a < super::isa::VECTOR && m.bytes <= 4 => data_registers(m),
        _ => 0,
    }
}

pub(super) fn effects(op: Op, results: u64) -> (u64, u64) {
    use Op::*;
    match op {
        Ret => (results, 0),
        Branch(Test::Always, _) => (0, 0),
        Branch(Test::Bit(r, _) | Test::Zero(r, ..) | Test::BitZero(r, ..), _) => (bit(r), 0),
        Move(d, _) | Splat(d, _) => (0, bit(d)),
        Lanes(v) => v.effects(),
        Insert(d, a, _) => (bit(a) | bit(d), bit(d)),
        AddImm(d, a, _) | Extract(d, a, _) => (bit(a), bit(d)),
        Lsr(d, a, _) => (bit(a), bit(d)),
        Lsl(d, a, b) | Add(d, a, b, _) | Bits(_, _, d, a, b) => (bit(a) | bit(b), bit(d)),
        Sub(d, a, _, flag) => (bit(a), bit(d) | if flag { FLAGS } else { 0 }),
        Cmp(a, b) => (bit(a) | bit(b), FLAGS),
        Cmn(a, _) => (bit(a), FLAGS),
        Memory(m) => {
            let data = data_registers(m);
            let wb = if m.updates() { bit(m.base) } else { 0 };
            if m.load {
                (bit(m.base), data | wb)
            } else {
                (bit(m.base) | data, wb)
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Cell {
    Missing,
    Bits,
    Length(usize),
    Address(usize, bool),
    Conflict,
}
use Cell::*;

impl Cell {
    fn meet(self, b: Cell) -> Cell {
        match (self, b) {
            (a, b) if a == b => a,
            (Missing, _) | (_, Missing) => Missing,
            (Bits | Length(_), Bits | Length(_)) => Bits,
            (Address(i, _), Address(j, _)) if i == j => Address(i, false),
            _ => Conflict,
        }
    }
}
#[derive(Clone, Copy, PartialEq)]
struct State {
    cell: [Cell; V + 1],
    nonempty: u64,
    low_only: u64,
    cleared: u64,
    // All currently admitted flag writers define the entire NZCV quartet.
    // A partial writer will need a producer per bit.
    last_flags: Option<usize>,
    // @ref LLP 0047.001#follow-the-validated-field — the flags can be
    // live even when a W or X write has retired an operand's value.
    overwritten: u64,
}
impl State {
    fn meet(mut self, other: Self) -> Self {
        self.nonempty &= other.nonempty;
        self.low_only |= other.low_only;
        self.cleared &= other.cleared;
        self.overwritten |= other.overwritten;
        if self.last_flags != other.last_flags {
            self.last_flags = None
        }
        for (a, b) in self.cell.iter_mut().zip(other.cell) {
            *a = a.meet(b)
        }
        self
    }
    fn missing(self, required: u64, high: u64) -> Vec<String> {
        registers(required)
            .filter_map(|r| {
                if matches!(self.cell[r], Missing | Conflict) {
                    Some(isa::name(r))
                } else if high & self.low_only & bit(r) != 0 {
                    Some(format!("x{r}[63:32]"))
                } else {
                    None
                }
            })
            .collect()
    }
    fn transfer(self, pc: usize, op: Op, writes: u64) -> Self {
        let mut next = self;
        next.low_only &= !writes;
        next.cleared = (next.cleared & !writes) | extended(op);
        if writes & FLAGS != 0 {
            next.last_flags = Some(pc);
            next.overwritten = 0;
        } else {
            next.overwritten |= writes & 0xffff;
        }
        for r in registers(writes) {
            next.cell[r] = Bits
        }
        // W writes define the entire physical X. No previous address
        // or length survives a narrow write to the same register.
        match op {
            Op::Add(d, a, ..) | Op::AddImm(d, a, _) => {
                if let Address(i, _) = self.cell[a] {
                    next.cell[d] = Address(i, false)
                }
            }
            Op::Memory(m) if m.updates() => {
                if let Address(i, _) = self.cell[m.base] {
                    next.cell[m.base] = Address(i, false)
                }
            }
            _ => (),
        }
        next
    }
    // For a subtract the zero flag describes the result. It does
    // not matter whether a different source has since been reused.
    fn guard(&self, region: &Region, flag: Reg) -> Option<usize> {
        let pc = self.last_flags?;
        let needs = match region.code[pc].op {
            Op::Cmp(a, b) => bit(a) | bit(b),
            Op::Cmn(a, _) => bit(a),
            Op::Sub(d, _, _, true) if flag == Z => bit(d),
            _ => return None,
        };
        (self.overwritten & needs == 0).then_some(pc)
    }
    fn along(mut self, op: Op, taken: bool) -> Self {
        if let Op::Branch(Test::Zero(r, w, zero), _) = op
            && (w == Width::W || self.low_only & bit(r) == 0)
            && taken != zero
            && let Length(i) = self.cell[r]
        {
            self.nonempty |= bit(i);
        }
        self
    }
}

pub(super) fn successors(op: Op, pc: usize) -> Vec<(&'static str, usize)> {
    match op {
        Op::Ret => vec![],
        Op::Branch(Test::Always, to) => vec![("taken", to)],
        Op::Branch(_, to) => vec![("taken", to), ("fallthrough", pc + 1)],
        _ => vec![("fallthrough", pc + 1)],
    }
}

struct Point {
    reads: u64,
    writes: u64,
    live: u64,
    live_high: u64,
    low: u64,
    incoming: Option<State>,
    pred: Vec<usize>,
    edges: Vec<(&'static str, usize)>,
}
fn solve(region: &Region) -> Vec<Point> {
    let n = region.code.len();
    let results = region.outputs.iter().fold(0, |m, (r, _)| m | bit(*r));
    let mut graph = region
        .code
        .iter()
        .enumerate()
        .map(|(pc, i)| {
            let (reads, writes) = effects(i.op, results);
            Point {
                reads,
                writes,
                live: 0,
                live_high: 0,
                low: low(i.op, &region.outputs),
                incoming: None,
                pred: vec![],
                edges: successors(i.op, pc),
            }
        })
        .collect::<Vec<_>>();
    for pc in 0..n {
        for (_, to) in graph[pc].edges.clone() {
            if to < n {
                graph[to].pred.push(pc)
            }
        }
    }
    let mut work = (0..n).rev().collect::<VecDeque<_>>();
    while let Some(pc) = work.pop_front() {
        let p = &graph[pc];
        let out = p
            .edges
            .iter()
            .filter(|(_, to)| *to < n)
            .fold(0, |m, (_, to)| m | graph[*to].live);
        let live = p.reads | (out & !p.writes);
        let high_out = p
            .edges
            .iter()
            .filter(|(_, to)| *to < n)
            .fold(0, |m, (_, to)| m | graph[*to].live_high);
        let high = ((p.reads & !p.low) | (high_out & !p.writes)) & 0xffff;
        if live != p.live || high != p.live_high {
            work.extend(p.pred.iter().copied());
            graph[pc].live = live;
            graph[pc].live_high = high;
        }
    }
    let mut start = State {
        cell: [Missing; V + 1],
        nonempty: 0,
        low_only: 0,
        cleared: 0,
        last_flags: None,
        overwritten: 0,
    };
    for &(r, src) in &region.bindings {
        if matches!(src, Source::Length(..) | Source::MinLength(_))
            || matches!(src,Source::Value(i) if region.params[i].bytes==4)
        {
            start.low_only |= bit(r)
        }
        start.cell[r] = match src {
            Source::Address(i, at) => Address(i, at.is_none()),
            Source::Length(i, _) => Length(i),
            _ => Bits,
        };
    }
    graph[0].incoming = Some(start);
    work.push_back(0);
    while let Some(pc) = work.pop_front() {
        let op = region.code[pc].op;
        let out = graph[pc]
            .incoming
            .unwrap()
            .transfer(pc, op, graph[pc].writes);
        for (kind, to) in graph[pc].edges.clone() {
            if to == n {
                continue;
            }
            let next = out.along(op, kind == "taken");
            let old = graph[to].incoming;
            let joined = Some(old.map_or(next, |s| s.meet(next)));
            if old != joined {
                graph[to].incoming = joined;
                work.push_back(to)
            }
        }
    }
    graph
}

pub(super) fn inspect(
    region: &mut Region,
    labels: &super::Labels,
    claims: &[(usize, &str)],
    requests: &[(usize, &str)],
) -> super::Result<Report> {
    let graph = solve(region);
    claims::check(region, &graph, labels, claims)?;
    region.events = reads::check(region, &graph, labels, requests)?;
    let mut report = Report::default();
    for (pc, (i, p)) in region.code.iter().zip(&graph).enumerate() {
        let mut fail = |msg: String| {
            report
                .diagnostics
                .push(format!("line {} (+{}): {msg}", i.line, 4 * pc))
        };
        // @ref LLP 0046.044#a-bounded-hardware-trial — a checked
        // address addition needs the same incoming loan as a load.
        let cursor = match i.op {
            Op::Memory(m) => Some(m.base),
            Op::Add(_, a, ..) | Op::AddImm(_, a, ..) => Some(a),
            _ => None,
        };
        let origin = cursor.and_then(|r| match p.incoming?.cell[r] {
            Address(i, _) => Some(i),
            _ => None,
        });
        let mut site = Site {
            live: p.live,
            vector_live: (p.live >> isa::VECTOR) as u32,
            origin,
            label: i.label.clone(),
            line: i.line,
            text: i.text.clone(),
            expanded: i.expanded.clone(),
            word: i.word,
            reads: registers(p.reads)
                .map(|r| {
                    if p.low & bit(r) != 0 {
                        format!("w{r}")
                    } else {
                        isa::name(r)
                    }
                })
                .collect(),
            zero_extends: names(extended(i.op)),
            flag_origin: None,
            guard: None,
            loan: None,
            writes: names(p.writes),
            inputs: names(p.live),
            required_names: region.placements.required(pc),
            edges: vec![],
            memory: None,
            visits: 0,
        };
        if p.incoming.is_none() {
            fail("unreachable".into())
        }
        if matches!(i.op, Op::Ret) {
            site.reads.push("x30".into())
        }
        let state = p.incoming.unwrap_or(State {
            cell: [Missing; V + 1],
            nonempty: 0,
            low_only: 0,
            cleared: 0,
            last_flags: None,
            overwritten: 0,
        });
        if p.reads & FLAGS != 0 {
            if let Op::Branch(Test::Bit(flag, _), _) = i.op {
                site.guard = state.guard(region, flag).map(|pc| pc * 4);
            }
            site.flag_origin = Some(if !state.missing(p.reads & FLAGS, 0).is_empty() {
                "undefined".into()
            } else {
                state
                    .last_flags
                    .map_or_else(|| "multiple".into(), |pc| format!("+{}", pc * 4))
            })
        }
        for r in registers(p.reads) {
            if state.low_only & !p.low & bit(r) != 0 {
                fail(format!("undefined upper bits x{r}[63:32]"))
            }
            let base = matches!(i.op,Op::Memory(m) if m.base==r);
            let cursor = matches!(i.op,Op::Add(_,a,b,_) if a==r && b!=r)
                || matches!(i.op,Op::AddImm(_,a,_) if a==r);
            let why = match state.cell[r] {
                Missing => "undefined input",
                Conflict => "incompatible incoming values",
                Address(..) if !(base || cursor) => "address used as data",
                Address(..) => continue,
                _ if base => "missing loan origin",
                _ => continue,
            };
            if p.incoming.is_some() {
                fail(format!("{why} {}", isa::name(r)))
            }
        }
        if let Op::Memory(m) = i.op {
            let mut extent = "open";
            let mut view = None;
            if let Address(arg, at_base) = state.cell[m.base] {
                let v = &region.params[arg];
                view = Some(v.name.clone());
                if !m.load && !v.edit {
                    fail(format!("store through read-only {}", v.name))
                }
                if !m.load && m.registers().any(|r| r == m.base) {
                    fail("store would expose a loan address".into())
                }
                if at_base
                    && state.nonempty & bit(arg) != 0
                    && m.offset() == 0
                    && m.size() <= v.bytes
                    && !m.updates()
                {
                    extent = "nonempty_first_element"
                }
            }
            site.memory = Some(Footprint {
                tuple: match m.layout {
                    isa::Layout::Plain(_) => None,
                    isa::Layout::Tuple {
                        count,
                        fields,
                        lane,
                    } => Some(super::VectorTuple {
                        first: m.a - isa::VECTOR,
                        count,
                        fields,
                        lane_bytes: lane,
                        register_bytes: m.bytes,
                    }),
                },
                view,
                store: !m.load,
                bytes: m.size(),
                offset: m.offset(),
                update: m.updates().then_some(m.delta),
                extent,
                conditional: None,
            })
        }
        let out = state.transfer(pc, i.op, p.writes);
        for &(kind, to) in &p.edges {
            let next = out.along(i.op, kind == "taken");
            let missing = if let Some(dest) = graph.get(to) {
                next.missing(dest.live, dest.live_high)
            } else {
                fail("falloff without return".into());
                vec![]
            };
            let nonempty = region
                .params
                .iter()
                .enumerate()
                .filter(|(j, _)| next.nonempty & bit(*j) != 0)
                .map(|(_, p)| p.name.clone())
                .collect();
            site.edges.push(Edge {
                kind,
                to: (to < graph.len()).then_some(to),
                missing,
                nonempty,
                visits: 0,
            })
        }
        if matches!(i.op, Op::Ret) {
            site.edges.push(Edge {
                kind: "return",
                to: None,
                missing: state.missing(p.reads, p.live_high),
                nonempty: vec![],
                visits: 0,
            })
        }
        report.instructions.push(site)
    }
    spans::analyze(region, &graph, &mut report);
    Ok(report)
}
