// Vectors from the public interface of the unmodified crate: every
// expression over a grid of operand values, missing operands and index
// ranges, each as a one-turn script in the probe's format. A turn retains
// the body for settlement and reads it in its action; after the turn the
// public observations of every cell follow (committed sample, direct reads
// and root counts), since the private rows are the probe's.
use exact_core::demand::bindings::DependencyOrder;
use exact_core::demand::{CellId, DemandValue, Expr, RootKind};
use exact_core::{CoreFault, CoreSession, CoreVerdict, RefusalCause};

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

const VALUES: [DemandValue; 8] = [
    DemandValue::Int(0),
    DemandValue::Int(1),
    DemandValue::Int(-1),
    DemandValue::Int(7),
    DemandValue::Int(i64::MAX),
    DemandValue::Int(i64::MIN),
    DemandValue::Bool(false),
    DemandValue::Bool(true),
];

/// One case: sources, then bodies over them, one turn, the observations.
fn case(w: &mut W, sources: &[DemandValue], bodies: &[Expr]) {
    let mut s = CoreSession::new(7);
    w.op([0, 0, 0, 0, 0, 0, 0, 0]);
    for &v in sources {
        let id = s.source(v).unwrap();
        let [tag, val] = word(v);
        w.op([1, tag, val, s.clocks().0 .0, id.0 as u64, 0, 0, 0]);
    }
    let mut last = CellId(0);
    for &e in bodies {
        last = s.derive(e).unwrap();
        let [op, a, b, c] = expr_words(e);
        w.op([2, op, a, b, c, last.0 as u64, 0, 0]);
    }
    let mut ops = W::default();
    let mut rev = 0;
    let verdict = s.turn(|t| {
        rev = t.revision().0;
        let r = t.retain(last, RootKind::Settlement);
        ops.op([6, last.0 as u64, 1, 0, 0, r.err().map_or(0, code), 0, 0]);
        let r = t.read_cell(last);
        let (st, [tag, val]) = match r {
            Ok(v) => (0, word(v)),
            Err(f) => (code(f), [0, 0]),
        };
        ops.op([4, last.0 as u64, 0, 0, 0, st, tag, val]);
        Ok(())
    });
    let (proto, stamp) = (s.clocks().0 .0, s.clocks().1 .0);
    w.op([3, rev, proto, stamp, proto, 0, 0, 0]);
    w.0.extend_from_slice(&ops.0);
    let v = match verdict {
        Ok(()) => 0,
        Err(CoreVerdict::Refused(RefusalCause::Fault(f))) => code(f),
        Err(_) => 100,
    };
    w.op([14, v, proto, 0, 0, 0, 0, 0]);
    let n = sources.len() + bodies.len();
    w.u64(n as u64 | 1 << 33);
    for id in 0..n {
        let id = CellId(id);
        match s.committed(id) {
            Some(c) => {
                let [tag, val] = word(c.value);
                for v in [tag, val, c.changed_at.0] {
                    w.u64(v);
                }
            }
            None => {
                for _ in 0..3 {
                    w.u64(0);
                }
            }
        }
        let reads = s.direct_reads(id);
        w.u64(reads[0].map_or(0, |r| r.0 as u64 + 1));
        w.u64(reads[1].map_or(0, |r| r.0 as u64 + 1));
        for k in [
            RootKind::Action,
            RootKind::Settlement,
            RootKind::MountedBinding,
            RootKind::IntoView,
            RootKind::LayoutConstraint,
        ] {
            w.u64(s.root_count(id, k).into());
        }
    }
    w.op([99, 0, 0, 0, 0, 0, 0, 0]);
}

fn main() {
    let (a, b, c) = (CellId(0), CellId(1), CellId(2));
    let far = [CellId(300), CellId(usize::MAX)];
    let mut first = W::default();
    let mut cases = 0u64;
    for x in VALUES {
        case(&mut first, &[x], &[Expr::Read(a)]);
        cases += 1;
        for y in VALUES {
            for e in [Expr::Add(a, b), Expr::Divide(a, b), Expr::Equal(a, b), Expr::And(a, b), Expr::Or(a, b)] {
                case(&mut first, &[x, y], &[e]);
                cases += 1;
            }
        }
    }
    let mut second = W::default();
    let mut more = 0u64;
    for g in VALUES {
        for (yes, no) in [(VALUES[3], VALUES[7]), (VALUES[6], VALUES[1])] {
            case(&mut second, &[g, yes, no], &[Expr::If { guard: a, yes: b, no: c }]);
            more += 1;
        }
        for len in 0..4 {
            for base in [b, CellId(usize::MAX - 1)] {
                case(&mut second, &[g, VALUES[3], VALUES[7]], &[Expr::Index { index: a, first: base, len }]);
                more += 1;
            }
        }
    }
    // Operands past every cell, in each position, and bodies over bodies.
    for &f in &far {
        for e in [
            Expr::Read(f),
            Expr::Add(a, f),
            Expr::Add(f, a),
            Expr::Equal(a, f),
            Expr::If { guard: f, yes: a, no: a },
            Expr::If { guard: b, yes: f, no: a },
            Expr::If { guard: b, yes: a, no: f },
            Expr::And(b, f),
            Expr::Or(b, f),
            Expr::Index { index: a, first: f, len: 2 },
        ] {
            case(&mut second, &[VALUES[1], VALUES[7]], &[e]);
            more += 1;
        }
    }
    for e in [Expr::Add(c, c), Expr::Divide(c, a), Expr::Equal(c, a), Expr::Read(CellId(3))] {
        case(&mut second, &[VALUES[3], VALUES[7]], &[Expr::Add(a, a), e]);
        more += 1;
    }
    orders();
    let mut head = W::default();
    head.u64(cases);
    head.0.extend_from_slice(&first.0);
    std::fs::write("values.bin", head.0).unwrap();
    let mut head = W::default();
    head.u64(more);
    head.0.extend_from_slice(&second.0);
    std::fs::write("values_b.bin", head.0).unwrap();
}

/// Dependency orders of random declarations, acyclic and not: each case is
/// n, the (body, source) pairs, whether `finish` resolves every body, and
/// the order `resolvable` gives.
fn orders() {
    let mut w = W::default();
    let mut state = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = |m: u64| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state % m.max(1)
    };
    let cases = 400;
    w.u64(cases);
    for case in 0..cases {
        let n = next(24);
        let acyclic = case % 2 == 0;
        let mut edges = Vec::new();
        for _ in 0..next(3 * n + 1) {
            let body = next(n);
            let source = next(n);
            if acyclic && source >= body {
                continue;
            }
            edges.push((body as usize, source as usize));
        }
        let build = || {
            let mut order = DependencyOrder::new(n as usize);
            for &(body, source) in &edges {
                order.reads(body, source);
            }
            order
        };
        let finished = build().finish();
        let resolvable = build().resolvable();
        assert_eq!(finished.is_some(), resolvable.len() == n as usize);
        w.u64(n);
        w.u64(edges.len() as u64);
        for &(body, source) in &edges {
            w.u64(body as u64);
            w.u64(source as u64);
        }
        w.u64(finished.is_some() as u64);
        w.u64(resolvable.len() as u64);
        for i in resolvable {
            w.u64(i as u64);
        }
    }
    std::fs::write("orders.bin", w.0).unwrap();
}
