// Private probe appended to a scratch copy of src/demand/edges.rs as a child
// module, so it can read every private field of a demand cell. It drives the
// unmodified session through seeded scripts of public calls and records each
// result, each mounted output and, after every turn, every cell's whole row
// in the K layout of demand/graph.lsrk.
use super::*;
use crate::{CoreSession, CoreVerdict, RefusalCause};
use alloc::vec::Vec;
extern crate std;

#[derive(Default)]
struct W(Vec<u8>);
impl W {
    fn u64(&mut self, v: u64) {
        self.0.extend(v.to_le_bytes())
    }
    fn op(&mut self, words: [u64; 8]) {
        for v in words {
            self.u64(v)
        }
    }
}
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

std::thread_local! {
    static OUTPUTS: core::cell::RefCell<Vec<(usize, DemandValue)>> = const { core::cell::RefCell::new(Vec::new()) };
}
/// Called by the instrumented copy of `notify` where it stages a mounted text.
pub(crate) fn output(id: CellId, value: DemandValue) {
    OUTPUTS.with(|o| o.borrow_mut().push((id.0, value)));
}

fn code(f: CoreFault) -> u64 {
    use CoreFault::*;
    match f {
        DivByZero => 1,
        CycleDetected => 2,
        InvalidPhase => 3,
        StepBudgetExceeded => 4,
        DepthBudgetExceeded => 5,
        InvalidOpcode => 6,
        UnsupportedOpcode => 7,
        TypeMismatch => 8,
        StackUnderflow => 9,
        OutOfBounds => 10,
        AllocationRefused => 11,
        ResourceExhausted => 12,
        InvalidPlan => 13,
        MalformedRecord => 14,
        MalformedStyle => 15,
        IntegerOverflow => 16,
        StaleSlot => 17,
        StaleBase => 18,
        BudgetExceeded => 19,
        StaleScope => 20,
        LayoutRefused(_) => 21,
    }
}
fn word(v: DemandValue) -> [u64; 2] {
    match v {
        DemandValue::Int(n) => [1, n as u64],
        DemandValue::Bool(b) => [2, b as u64],
    }
}
fn value(tag: u64, v: u64) -> DemandValue {
    if tag == 1 {
        DemandValue::Int(v as i64)
    } else {
        DemandValue::Bool(v != 0)
    }
}
fn result(r: Result<DemandValue, CoreFault>) -> [u64; 3] {
    match r {
        Ok(v) => [0, word(v)[0], word(v)[1]],
        Err(f) => [code(f), 0, 0],
    }
}
fn status<T>(r: Result<T, CoreFault>) -> u64 {
    r.err().map_or(0, code)
}
fn port(p: Option<edges::Port>) -> u64 {
    p.map_or(0, |p| ((p.reader.0 as u64) << 1 | p.index as u64) + 1)
}
fn sample(out: &mut [u64], s: Sample) {
    out[0] = word(s.value)[0];
    out[1] = word(s.value)[1];
    out[2] = s.changed_at.0;
}

/// A cell's row in the K layout.
fn row(s: &CoreSession, id: usize) -> [u64; 44] {
    let c = &s.demand.cells[id];
    let mut r = [0u64; 44];
    if let Some(v) = c.state.source {
        r[0..2].copy_from_slice(&word(v));
    }
    if let Some(m) = c.state.committed {
        sample(&mut r[2..5], m.sample);
        for (k, read) in m.reads.iter().enumerate() {
            if let Some(read) = read {
                r[5 + k * 4] = read.id.0 as u64 + 1;
                sample(&mut r[6 + k * 4..9 + k * 4], read.sample);
            }
        }
    }
    for k in 0..5 {
        r[13 + k] = c.state.roots[k].into();
    }
    let links = &c.state.links;
    r[18] = port(links.head);
    for (k, e) in links.inputs.iter().enumerate() {
        if let Some(e) = e {
            r[19 + k * 3] = e.input.0 as u64 + 1;
            r[20 + k * 3] = port(e.prev);
            r[21 + k * 3] = port(e.next);
        }
    }
    r[25] = links.proven as u64;
    if let Some(e) = c.expr {
        let (op, a, b, cc) = match e {
            Expr::Read(a) => (1, a.0, 0, 0),
            Expr::Add(a, b) => (2, a.0, b.0, 0),
            Expr::Divide(a, b) => (3, a.0, b.0, 0),
            Expr::Equal(a, b) => (4, a.0, b.0, 0),
            Expr::If { guard, yes, no } => (5, guard.0, yes.0, no.0),
            Expr::And(a, b) => (6, a.0, b.0, 0),
            Expr::Or(a, b) => (7, a.0, b.0, 0),
            Expr::Index { index, first, len } => (8, index.0, first.0, len),
        };
        r[26] = op;
        r[27] = a as u64;
        r[28] = b as u64;
        r[29] = cc as u64;
    }
    r[30] = c.output.is_some() as u64;
    r[31] = c.visiting.0 .0;
    r[32] = c.visiting.1;
    let mark = c.journal_mark.k_words();
    r[33] = mark[0];
    r[34] = mark[1];
    r[35] = c.source_mark.0;
    r[36] = c.mount_mark.0;
    if let Some((stamp, index)) = c.candidate {
        r[37] = stamp.0;
        r[38] = index as u64 + 1;
    }
    r[39] = c.frontier.0;
    if let Some((rev, live)) = c.live {
        r[40] = rev.0;
        r[41] = 1 + live as u64;
    }
    r[42] = c.bodies;
    r
}

const SOURCE: u64 = 1;
const DERIVE: u64 = 2;
const BEGIN: u64 = 3;
const READ: u64 = 4;
const WRITE: u64 = 5;
const RETAIN: u64 = 6;
const RELEASE: u64 = 7;
const VIEW: u64 = 8;
const QREAD: u64 = 9;
const QLAYOUT: u64 = 10;
const QWRITE: u64 = 11;
const VIEW_END: u64 = 12;
const FAIL: u64 = 13;
const END: u64 = 14;
const BIND: u64 = 15;
const OUTPUT: u64 = 16;

fn random_value(rng: &mut Rng, int: bool) -> DemandValue {
    if !int {
        return DemandValue::Bool(rng.below(2) == 1);
    }
    DemandValue::Int(match rng.below(12) {
        0 => i64::MAX,
        1 => i64::MIN,
        2 => -1,
        _ => rng.below(7) as i64 - 3,
    })
}
/// Mostly a cell of the wanted type (true integer, false boolean); now and
/// then any cell, a cell not yet defined, or one that never will be.
fn operand(rng: &mut Rng, types: &[Option<bool>], want: Option<bool>) -> CellId {
    let n = types.len();
    match rng.below(32) {
        0 => return CellId(300),
        1 => return CellId(usize::MAX),
        2 | 3 => return CellId(n + rng.below(2) as usize),
        4..=6 => return CellId(rng.below(n.max(1) as u64) as usize),
        _ => {}
    }
    let fit: Vec<usize> = (0..n).filter(|&i| want.is_none() || types[i] == want).collect();
    if fit.is_empty() {
        return CellId(rng.below(n.max(1) as u64) as usize);
    }
    CellId(fit[rng.below(fit.len() as u64) as usize])
}
fn random_expr(rng: &mut Rng, types: &[Option<bool>]) -> (Expr, Option<bool>) {
    let type_of = |id: CellId| types.get(id.0).copied().flatten();
    let (int, boolean) = (Some(true), Some(false));
    match rng.below(10) {
        0 | 1 => {
            let a = operand(rng, types, None);
            (Expr::Read(a), type_of(a))
        }
        2 => (Expr::Add(operand(rng, types, int), operand(rng, types, int)), int),
        3 => (Expr::Divide(operand(rng, types, int), operand(rng, types, int)), int),
        4 => {
            let a = operand(rng, types, None);
            (Expr::Equal(a, operand(rng, types, type_of(a))), boolean)
        }
        5 | 6 => {
            let guard = operand(rng, types, boolean);
            let yes = operand(rng, types, None);
            let no = operand(rng, types, type_of(yes));
            (Expr::If { guard, yes, no }, type_of(yes))
        }
        7 => (Expr::And(operand(rng, types, boolean), operand(rng, types, boolean)), boolean),
        8 => (Expr::Or(operand(rng, types, boolean), operand(rng, types, boolean)), boolean),
        _ => {
            let index = operand(rng, types, int);
            let first = if rng.below(8) == 0 {
                CellId(usize::MAX - 1)
            } else {
                operand(rng, types, None)
            };
            (
                Expr::Index {
                    index,
                    first,
                    len: rng.below(4) as usize,
                },
                type_of(first),
            )
        }
    }
}
fn expr_words(e: Expr) -> [u64; 4] {
    match e {
        Expr::Read(a) => [1, a.0 as u64, 0, 0],
        Expr::Add(a, b) => [2, a.0 as u64, b.0 as u64, 0],
        Expr::Divide(a, b) => [3, a.0 as u64, b.0 as u64, 0],
        Expr::Equal(a, b) => [4, a.0 as u64, b.0 as u64, 0],
        Expr::If { guard, yes, no } => [5, guard.0 as u64, yes.0 as u64, no.0 as u64],
        Expr::And(a, b) => [6, a.0 as u64, b.0 as u64, 0],
        Expr::Or(a, b) => [7, a.0 as u64, b.0 as u64, 0],
        Expr::Index { index, first, len } => [8, index.0 as u64, first.0 as u64, len as u64],
    }
}

fn define(
    rng: &mut Rng,
    s: &mut CoreSession,
    w: &mut W,
    types: &mut Vec<Option<bool>>,
    nodes: &[crate::SlotId],
    bound: &mut Vec<CellId>,
    sources: &mut Vec<CellId>,
) {
    let n = s.demand.cells.len();
    if n >= 15 {
        return;
    }
    if rng.below(3) == 0 || n < 2 {
        let int = rng.below(2) == 0;
        let v = random_value(rng, int);
        let id = s.source(v).unwrap();
        let [tag, val] = word(v);
        w.op([SOURCE, tag, val, s.clocks().0 .0, id.0 as u64, 0, 0, 0]);
        types.push(Some(tag == 1));
        sources.push(id);
    } else if !nodes.is_empty() && rng.below(5) == 0 {
        let input = operand(rng, types, None);
        let node = nodes[rng.below(nodes.len() as u64) as usize];
        let r = s.text_binding(input, node);
        w.op([BIND, input.0 as u64, status(r), r.map_or(0, |id| id.0 as u64), 0, 0, 0, 0]);
        if let Ok(id) = r {
            types.push(types.get(input.0).copied().flatten());
            bound.push(id);
        }
    } else {
        let (e, t) = random_expr(rng, types);
        let id = s.derive(e).unwrap();
        let [op, a, b, c] = expr_words(e);
        w.op([DERIVE, op, a, b, c, id.0 as u64, 0, 0]);
        types.push(t);
    }
}

fn some_value(rng: &mut Rng, types: &[Option<bool>], id: usize) -> DemandValue {
    let int = match types.get(id).copied().flatten() {
        Some(int) if rng.below(8) != 0 => int,
        _ => rng.below(2) == 0,
    };
    random_value(rng, int)
}
fn kind(k: u64) -> RootKind {
    [
        RootKind::Action,
        RootKind::Settlement,
        RootKind::MountedBinding,
        RootKind::IntoView,
        RootKind::LayoutConstraint,
    ][k as usize]
}

fn script(seed: u64, w: &mut W) {
    let mut rng = Rng(seed.wrapping_mul(0x9e3779b97f4a7c15) | 1);
    let mut s = CoreSession::new(seed);
    let qw = rng.below(3) as u32;
    s.limits().query_writes = qw;
    let mut types = Vec::new();
    let mut nodes = Vec::new();
    let mut bound = Vec::new();
    let mut sources = Vec::new();
    let mut held: Vec<(CellId, u64)> = Vec::new();
    w.op([0, qw as u64, 0, 0, 0, 0, 0, 0]);
    if rng.below(2) == 0 {
        let mut begin = [0u64; 4];
        let node = s
            .turn(|t| {
                begin = [
                    t.revision().0,
                    t.session.clocks().0 .0,
                    t.session.clocks().1 .0,
                    t.session.clocks().0 .0 + u64::from(qw),
                ];
                t.create_text("n")
            })
            .unwrap();
        nodes.push(node);
        w.op([BEGIN, begin[0], begin[1], begin[2], begin[3], 0, 0, 0]);
        w.op([END, 0, s.clocks().0 .0, 0, 0, 0, 0, 0]);
        dump(&s, w);
    }
    for _ in 0..3 + rng.below(4) {
        define(&mut rng, &mut s, w, &mut types, &nodes, &mut bound, &mut sources);
    }
    for _ in 0..4 + rng.below(8) {
        for _ in 0..rng.below(3) {
            define(&mut rng, &mut s, w, &mut types, &nodes, &mut bound, &mut sources);
        }
        let n = s.demand.cells.len();
        let plan: Vec<u64> = (0..1 + rng.below(6)).map(|_| rng.next()).collect();
        let mut ops = W::default();
        OUTPUTS.with(|o| o.borrow_mut().clear());
        let mut begin = [0u64; 4];
        let verdict = s.turn(|t| {
            begin = [
                t.revision().0,
                t.session.clocks().0 .0,
                t.session.clocks().1 .0,
                t.session.clocks().0 .0 + u64::from(qw),
            ];
            let mut rng = Rng(plan[0] | 1);
            let pick = |rng: &mut Rng| {
                if rng.below(16) == 0 {
                    CellId(n + 3)
                } else {
                    CellId(rng.below(n as u64) as usize)
                }
            };
            for &p in &plan {
                let id = pick(&mut rng);
                match p % 13 {
                    0 | 1 | 2 => {
                        let r = result(t.read_cell(id));
                        ops.op([READ, id.0 as u64, 0, 0, 0, r[0], r[1], r[2]]);
                    }
                    3 | 4 => {
                        let id = if rng.below(8) != 0 {
                            sources[rng.below(sources.len() as u64) as usize]
                        } else {
                            id
                        };
                        let v = some_value(&mut rng, &types, id.0);
                        let [tag, val] = word(v);
                        ops.op([WRITE, id.0 as u64, tag, val, 0, status(t.write_cell(id, v)), 0, 0]);
                    }
                    5 | 6 => {
                        let (id, k) = if !bound.is_empty() && rng.below(2) == 0 {
                            (bound[rng.below(bound.len() as u64) as usize], 2)
                        } else {
                            (id, [1, 2, 4, 1, 2, 4, 0, 3][rng.below(8) as usize])
                        };
                        let r = status(t.retain(id, kind(k)));
                        if r == 0 {
                            held.push((id, k));
                        }
                        ops.op([RETAIN, id.0 as u64, k, 0, 0, r, 0, 0]);
                    }
                    7 => {
                        let (id, k) = if !held.is_empty() && rng.below(4) != 0 {
                            held.swap_remove(rng.below(held.len() as u64) as usize)
                        } else {
                            (id, rng.below(5))
                        };
                        ops.op([RELEASE, id.0 as u64, k, 0, 0, status(t.release(id, kind(k))), 0, 0]);
                    }
                    8..=11 => {
                        ops.op([VIEW, 0, 0, 0, 0, 0, 0, 0]);
                        let q: Vec<(u64, CellId, DemandValue)> = (0..1 + rng.below(4))
                            .map(|_| {
                                let k = rng.below(3);
                                let id = if k == 2 && rng.below(8) != 0 {
                                    sources[rng.below(sources.len() as u64) as usize]
                                } else {
                                    pick(&mut rng)
                                };
                                (k, id, some_value(&mut rng, &types, id.0))
                            })
                            .collect();
                        let r = t.into_view(|query| {
                            for &(k, id, v) in &q {
                                match k {
                                    0 => {
                                        let r = query.read_cell(id);
                                        let o = result(r);
                                        ops.op([QREAD, id.0 as u64, 0, 0, 0, o[0], o[1], o[2]]);
                                        r?;
                                    }
                                    1 => {
                                        let r = query.layout_constraint(id);
                                        let o = result(r);
                                        ops.op([QLAYOUT, id.0 as u64, 0, 0, 0, o[0], o[1], o[2]]);
                                        r?;
                                    }
                                    _ => {
                                        let [tag, val] = word(v);
                                        let r = query.write_cell(id, v);
                                        ops.op([QWRITE, id.0 as u64, tag, val, 0, status(r), query.revision().0, 0]);
                                        r?;
                                    }
                                }
                            }
                            Ok(())
                        });
                        ops.op([VIEW_END, 0, 0, 0, 0, status(r), 0, 0]);
                    }
                    _ => {
                        if rng.below(3) == 0 {
                            ops.op([FAIL, 0, 0, 0, 0, 0, 0, 0]);
                            return Err(CoreFault::DivByZero);
                        }
                    }
                }
            }
            Ok(())
        });
        w.op([BEGIN, begin[0], begin[1], begin[2], begin[3], 0, 0, 0]);
        w.0.extend_from_slice(&ops.0);
        OUTPUTS.with(|o| {
            for &(id, v) in o.borrow().iter() {
                let [tag, val] = word(v);
                w.op([OUTPUT, id as u64, tag, val, 0, 0, 0, 0]);
            }
        });
        let v = match verdict {
            Ok(()) => 0,
            Err(CoreVerdict::Refused(RefusalCause::Fault(f))) => code(f),
            Err(_) => 100,
        };
        w.op([END, v, s.clocks().0 .0, 0, 0, 0, 0, 0]);
        dump(&s, w);
    }
}

fn dump(s: &CoreSession, w: &mut W) {
    // Every row word in order, folded into two polynomial hashes over its
    // 32-bit halves (K_FULL=1 writes the rows themselves for diagnosis).
    let n = s.demand.cells.len();
    let full = std::env::var_os("K_FULL").is_some();
    w.u64(n as u64 | (full as u64) << 32);
    let (mut h1, mut h2) = (0u64, 0u64);
    for id in 0..n {
        for v in row(s, id) {
            if full {
                w.u64(v);
            }
            for half in [v & 0xffff_ffff, v >> 32] {
                h1 = (h1 * 1_000_003 + half) % 2_147_483_647;
                h2 = (h2 * 999_983 + half) % 2_147_483_629;
            }
        }
    }
    w.u64(h1);
    w.u64(h2);
    let c = s.demand_counters();
    for v in [
        c.bodies_executed,
        c.dormant_bodies_executed,
        c.frontier_marks,
        c.early_cutoffs,
        c.guard_rechecks,
        c.retired_edges,
        c.notifications,
    ] {
        w.u64(v);
    }
    let changes = s.demand_changes();
    w.u64(changes.len() as u64);
    for ch in changes {
        let [tag, val] = word(ch.sample.value);
        for v in [ch.cell.0 as u64, ch.kind as u64, ch.count.into(), tag, val, ch.sample.changed_at.0] {
            w.u64(v);
        }
    }
}

pub(crate) fn collect() {
    for (file, range) in [("scripts", 0..40u64), ("scripts_b", 40..80), ("scripts_c", 80..120), ("scripts_d", 120..160)] {
        let mut w = W::default();
        w.u64(range.end - range.start);
        for seed in range {
            script(seed + 1, &mut w);
            w.op([99, 0, 0, 0, 0, 0, 0, 0]);
        }
        std::fs::write(std::format!("{file}.bin"), w.0).unwrap();
    }
    let _ = value;
}
