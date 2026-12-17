//! @ref LLP 0046.044#check-an-exact-body-at-entry — propose a certificate.
//! This search is untrusted. A successful search cannot enable execution.
mod index;
mod induction;
use induction::Form;
mod lifetime;
use super::super::flow;
use super::super::isa::{Logic, Op, Test, VECTOR, Width, Z};
use super::{Region, Result, Source};
use lifetime::{Base, clocks};
use std::fmt::Write;

const NONE: usize = 16;
const TIME: usize = 32;
#[derive(Clone, Copy)]
enum Predicate {
    Odd,
    BitSet,
    Maximum,
    Unequal,
    AtLeast,
}

impl Predicate {
    // Render both the proof constructor and its C interpretation from
    // one choice. The word checker validates the exact condition code.
    fn render(self, a: usize, b: usize) -> (&'static str, String) {
        let x = format!("frame.reg[{a}][0]");
        let y = format!("frame.reg[{b}][0]");
        match self {
            Self::BitSet => ("bitSet", format!("({x}&(1ULL<<{b}))!=0")),
            Self::Odd => ("odd", format!("({x}&1)!=0")),
            Self::Maximum => ("maximum", format!("{x}==UINT64_MAX")),
            Self::Unequal => ("unequal", format!("(uint32_t){x}!=(uint32_t){y}")),
            Self::AtLeast => ("atLeast", format!("(uint32_t){x}>=(uint32_t){y}")),
        }
    }
}
const FIELDS: &str = include_str!("../../../../../lean/LaserCheck/LaserCheck/RegionFields.lean");
const BLOCK_TESTS: &str =
    include_str!("../../../../../lean/LaserCheck/LaserCheck/RegionBlockTests.lean");
const BLOCKS: &str = include_str!("../../../../../lean/LaserCheck/LaserCheck/RegionBlocks.lean");
const MODEL: &str = include_str!("../../../../../lean/LaserCheck/LaserCheck/RegionCredits.lean");

struct Clock {
    form: Form,
    slot: usize,
    input: usize,
    dest: usize,
    maximum: u64,
    stride: u32,
    init: Option<usize>,
    mask: u32,
    born: usize,
    stop: usize,
}

struct Site {
    dec: usize,
    base: usize,
    low: i64,
    high: i64,
    movement: i64,
    edges: Vec<(usize, u32)>,
    positive: u32,
}

struct Budget {
    key: usize,
    rates: Vec<i64>,
    margin: Vec<i64>,
    released: Vec<usize>,
}

impl Site {
    fn cost(&self, key: usize) -> (i64, i64) {
        match key {
            TIME => (1, 1),
            k if k == 2 * self.base => (self.low, -self.movement),
            k if k == 2 * self.base + 1 => (self.high, self.movement),
            _ => (0, 0),
        }
    }
}

// @ref LLP 0048.007#revision — the condition belongs to this
// particular counter lifetime. A branch target can start another path
// with different flags even if the source immediately above sets Z.
fn delayed(g: &Region, cs: &[Clock], sites: &[Site], branch: usize) -> Option<usize> {
    let mut writes = 0;
    for i in (0..branch).rev() {
        let op = g.code[i].op;
        if let Op::Sub(r, a, _, true) = op {
            let c = cs.iter().find(|c| c.slot == sites[i].dec)?;
            if r != a
                || c.up()
                || c.dest != r
                || !c.live(i)
                || !c.live(branch)
                || writes & (1u64 << r) != 0
                || g.code
                    .iter()
                    .any(|step| matches!(step.op,Op::Branch(_,to) if i<to && to<=branch))
            {
                return None;
            }
            return Some(c.slot);
        }
        if matches!(op, Op::Branch(..) | Op::Ret) || sites[i].dec != NONE {
            return None;
        }
        writes |= flow::effects(op, 0).1;
        if writes & (1u64 << Z) != 0 {
            return None;
        }
    }
    None
}

fn sites(g: &Region, cs: &[Clock]) -> Result<Vec<Site>> {
    let mut sites = Vec::<Site>::new();
    for (pc, i) in g.code.iter().enumerate() {
        let active = |r| {
            cs.iter()
                .find(|c| c.dest == r && (c.born..c.stop).contains(&pc))
        };
        let mut s = Site {
            dec: NONE,
            base: NONE,
            low: 0,
            high: 0,
            movement: 0,
            edges: vec![(pc + 1, 0)],
            positive: 0,
        };
        match i.op {
            Op::Ret => s.edges.clear(),
            Op::Memory(m) => {
                let off = i64::from(m.offset());
                s.base = m.base;
                s.movement = if m.updates() { m.delta.into() } else { 0 };
                s.low = 0.max(-off).max(-s.movement);
                s.high = 0.max(off + m.size() as i64).max(s.movement);
            }
            Op::Sub(r, a, ..) if r == a => {
                s.dec = active(r).filter(|c| !c.up()).map_or(NONE, |c| c.slot)
            }
            Op::AddImm(r, a, _) if r == a => {
                s.dec = active(r).filter(|c| c.up()).map_or(NONE, |c| c.slot)
            }
            Op::Branch(Test::Always, to) => s.edges = vec![(to, 0)],
            Op::Branch(t, to) => {
                let prev = pc.checked_sub(1).map(|i| g.code[i].op);
                let (gain, zero) = match t {
                    Test::Zero(r, width, z) => (
                        cs.iter()
                            .filter(|c| c.observes(pc, prev, r, width))
                            .fold(0, |bits, c| bits | (1u32 << c.slot)),
                        z,
                    ),
                    Test::Bit(Z, z)
                        if pc > 0 && matches!(g.code[pc - 1].op, Op::Sub(_, _, _, true)) =>
                    {
                        ((1u32 << sites[pc - 1].dec) & 0xffff, z)
                    }
                    Test::Bit(flag, z)
                        if (flag == Z || flag == super::super::isa::C && z)
                            && let Some(Op::Cmp(a, b)) = prev =>
                    {
                        (
                            cs.iter()
                                .filter(|c| {
                                    c.up()
                                        && c.window() == (flag != Z)
                                        && c.form != Form::Wide
                                        && c.live(pc)
                                        && pc > c.born
                                        && c.dest == a
                                        && c.input == b
                                })
                                .fold(0, |bits, c| bits | (1 << c.slot)),
                            z,
                        )
                    }
                    Test::Bit(Z, z) => (delayed(g, cs, &sites, pc).map_or(0, |r| 1u32 << r), z),
                    _ => (0, true),
                };
                s.edges = vec![
                    (to, if zero { 0 } else { gain }),
                    (pc + 1, if zero { gain } else { 0 }),
                ]
            }
            _ => (),
        }
        sites.push(s);
    }
    let mut facts = vec![None; sites.len()];
    facts[0] = Some(0u32);
    let mut pending = vec![0];
    while let Some(pc) = pending.pop() {
        let mut after = facts[pc].unwrap() & !(1 << sites[pc].dec);
        for c in cs {
            if matches!(c.form, Form::Child(_) | Form::Window(..)) && c.init == Some(pc) {
                after &= !(1 << c.slot);
            }
        }
        for &(to, gain) in &sites[pc].edges {
            let bits = after | gain;
            let dst = facts.get_mut(to).ok_or("invalid edge")?;
            let merged = Some(dst.unwrap_or(bits) & bits);
            if merged != *dst {
                *dst = merged;
                pending.push(to)
            }
        }
    }
    for (pc, (s, p)) in sites.iter_mut().zip(facts).enumerate() {
        s.positive = p.ok_or("unreachable credit site")?;
        if s.dec != NONE && s.positive & (1 << s.dec) == 0 {
            let reg = cs.iter().find(|c| c.slot == s.dec).unwrap().dest;
            return Err(format!("unproved positive counter x{} at +{}", reg, 4 * pc));
        }
    }
    Ok(sites)
}

// Least bias at each point for fixed rates. A positive-cost cycle
// after charging decrements cannot have a finite solution.
fn margins(
    sites: &[Site],
    cs: &[Clock],
    key: usize,
    live: &[bool],
    rates: &[i64],
) -> Option<Vec<i64>> {
    let dot = |mask: u32| {
        cs.iter()
            .zip(rates)
            .filter(|(c, _)| mask & (1 << c.slot) != 0)
            .map(|(_, k)| *k)
            .sum::<i64>()
    };
    let mut d: Vec<_> = sites
        .iter()
        .map(|s| s.cost(key).0 - dot(s.positive))
        .collect();
    for _ in 0..sites.len() {
        let mut changed = false;
        for (i, s) in sites.iter().enumerate().rev() {
            let charge = s.cost(key).1 - dot(1 << s.dec);
            for &(to, _) in &s.edges {
                if !live[to] {
                    // The current access bound already covers its writeback.
                    continue;
                }
                let want = charge + d[to];
                if d[i] < want {
                    d[i] = want;
                    changed = true
                }
            }
        }
        if !changed {
            return Some(d);
        }
    }
    None
}

// @ref LLP 0049.005#entry-refusal — propose a forward budget
// payable for every length of this view, regardless of the lengths
// of the other views. Never infer a relationship from register order.
fn own_lengths(g: &Region, cs: &[Clock], bases: &[Base], key: usize) -> Vec<(usize, i64)> {
    if key % 2 == 0 || cs.len() < 2 {
        return vec![];
    }
    let Some(base) = bases.iter().find(|b| b.reg == key / 2 && b.root == b.reg) else {
        return vec![];
    };
    let arg = base.arg;
    if !g
        .bindings
        .iter()
        .any(|&(r, s)| r == base.root && matches!(s,Source::Address(i,None) if i==arg))
    {
        return vec![];
    }
    cs.iter()
        .enumerate()
        .filter_map(|(i, c)| {
            let same = c.form == Form::Down
                && c.stride == 1
                && c.mask == 0
                && c.init.is_some()
                && g.bindings
                    .iter()
                    .any(|&(r, s)| r == c.input && matches!(s,Source::Length(i,1) if i==arg));
            same.then_some((i, g.params[arg].bytes as i64))
        })
        .collect()
}

fn budget(sites: &[Site], cs: &[Clock], key: usize, own: &[(usize, i64)]) -> Result<Budget> {
    // Include the whole graph bound and try cheaper rates for loops
    // whose return and error paths are longer than the back edge.
    let n = sites.len() as i64;
    // Exits that can no longer spend this budget need no remaining
    // potential, even if another predecessor did not consume a count.
    let mut live: Vec<_> = sites.iter().map(|s| s.cost(key) != (0, 0)).collect();
    loop {
        let mut changed = false;
        for (pc, s) in sites.iter().enumerate().rev() {
            if !live[pc] && s.edges.iter().any(|&(to, _)| live[to]) {
                live[pc] = true;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    let released: Vec<_> = (0..sites.len()).filter(|&i| !live[i]).collect();
    // Unlike independent affine variables, this one is the
    // buffer's own exact length. Require a zero entry bias and
    // a valid bound at every edge. Otherwise use the old search.
    for &(i, width) in own {
        let mut rates = vec![0; cs.len()];
        rates[i] = width;
        if let Some(margin) = margins(sites, cs, key, &live, &rates)
            && margin[0] == 0
        {
            return Ok(Budget {
                key,
                rates,
                margin,
                released,
            });
        }
    }
    // @ref LLP 0048.006#budgets — start with the previous small-graph
    // certificate. Every refinement must work for every count vector
    // it admitted, including a zero count on either clock.
    let seed = if cs.len() <= 2 {
        small_budget(sites, cs, key, &live, &released)
    } else {
        None
    };
    let failure = || format!("no finite streaming budget for key {key}");
    if key == TIME && cs.len() <= 2 {
        return seed.ok_or_else(failure);
    }
    let cap = seed.as_ref().map_or(i64::MAX, |b| b.margin[0]);
    // @ref LLP 0046.044.002#revision — avoid a Cartesian search
    // over all lifetimes. Larger rates can only decrease the
    // charge on a cycle. Try reducing the widest domains first.
    let peak = sites.iter().map(|s| s.cost(key).0).max().unwrap_or(0);
    let upper = n * peak;
    let mut rates = seed.map_or_else(|| vec![upper; cs.len()], |b| b.rates);
    let mut order = (0..cs.len()).collect::<Vec<_>>();
    order.sort_by_key(|&i| std::cmp::Reverse(cs[i].maximum));

    let fit = |rates: &[i64]| margins(sites, cs, key, &live, rates).filter(|m| m[0] <= cap);
    fit(&rates).ok_or_else(failure)?;
    for i in order {
        let (mut lo, mut hi) = (0, rates[i]);
        while lo < hi {
            let mid = (lo + hi) / 2;
            rates[i] = mid;
            if fit(&rates).is_some() {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        rates[i] = lo;
    }
    let margin = fit(&rates).ok_or_else(failure)?;
    Ok(Budget {
        key,
        rates,
        margin,
        released,
    })
}

fn small_budget(
    sites: &[Site],
    cs: &[Clock],
    key: usize,
    live: &[bool],
    released: &[usize],
) -> Option<Budget> {
    let stride = &[0, 1, 2, 4, 8, 16, 32, 64, 128];
    // Include the whole graph bound and try cheaper rates for loops
    // whose return and error paths are longer than the back edge.
    let n = sites.len() as i64;
    let mut time = vec![0, 1, 2, 4, 8, 12, 16, 24, 32, 48, 64, 96, 128];
    time.retain(|&k| k < n);
    time.push(n);
    let choices = |i| -> &[i64] {
        if i >= cs.len() {
            &[0]
        } else if key == TIME {
            &time
        } else {
            stride
        }
    };
    let mut best = None;
    for &a in choices(0) {
        for &b in choices(1) {
            let rates = [a, b][..cs.len()].to_vec();
            if let Some(margin) = margins(sites, cs, key, live, &rates) {
                let rank = if key == TIME {
                    let worst = cs
                        .iter()
                        .zip(&rates)
                        .map(|(c, k)| i128::from(c.maximum) * i128::from(*k))
                        .sum::<i128>();
                    (worst + i128::from(margin[0]), margin[0], a)
                } else {
                    (i128::from(margin[0]), a + b, a)
                };
                if best.as_ref().is_none_or(|(old, _)| rank < *old) {
                    best = Some((
                        rank,
                        Budget {
                            key,
                            rates,
                            margin,
                            released: released.to_vec(),
                        },
                    ));
                }
            }
        }
    }
    best.map(|(_, b)| b)
}

// Only suggest simple exit tests in a prefix. Lean separately checks
// every intervening word and all the way through each return.
fn early(g: &Region) -> Vec<(Predicate, usize, usize, usize)> {
    let mut out = vec![];
    for (pc, i) in g.code.iter().enumerate() {
        match i.op {
            Op::Move(..) | Op::Sub(_, _, _, false) | Op::Cmp(..) => (),
            Op::AddImm(_, _, 1) => (),
            Op::Branch(Test::Zero(t, Width::X, true), _) if pc > 0 => {
                let Op::AddImm(v, a, 1) = g.code[pc - 1].op else {
                    break;
                };
                if t != v {
                    break;
                }
                out.push((Predicate::Maximum, pc, a, NONE));
            }
            Op::Branch(Test::Bit(Z, false) | Test::Bit(super::super::isa::C, true), _)
                if pc > 0 =>
            {
                let Op::Cmp(a, b) = g.code[pc - 1].op else {
                    break;
                };
                let how = if matches!(i.op, Op::Branch(Test::Bit(Z, false), _)) {
                    Predicate::Unequal
                } else {
                    Predicate::AtLeast
                };
                out.push((how, pc, a, b));
            }
            Op::Branch(Test::BitZero(r, 0, false), _) => out.push((Predicate::Odd, pc, r, NONE)),
            Op::Branch(Test::BitZero(r, k, false), _) if k < 32 => {
                out.push((Predicate::BitSet, pc, r, k as usize))
            }
            _ => break,
        }
    }
    out
}

// @ref LLP 0047.010.000#two-implementations — quote a failing edge
// from RegionBlocks only after Lean rejects validImage.
// This never participates in proposal, selection or execution.
impl Region<'_> {
    #[doc(hidden)]
    pub fn window_rejection_note(&self) -> Option<String> {
        let cs = clocks(self).ok()?;
        let sites = sites(self, &cs).ok()?;
        for c in &cs {
            let (Form::Window(_, paid), Some(start)) = (c.form, c.init) else {
                continue;
            };
            let edges = || {
                sites
                    .iter()
                    .enumerate()
                    .flat_map(|(pc, site)| site.edges.iter().map(move |&(to, _)| (pc, to)))
            };
            let placement = edges().find(|&(pc, to)| paid < to && to <= start && pc + 1 != to);
            // For a window, child is true. This is the last checkWord
            // edge conjunct specialized to that case.
            let lifetime = edges().find(|&(a, b)| {
                a + 1 != b && b < c.stop && b >= start && !(c.live(a) && c.live(b))
            });
            if placement.is_none() && lifetime.is_none() {
                continue;
            }
            let mut message = format!(
                "The w{} load is at word {start} (line {}). Word indices start at zero.",
                c.dest,
                self.code.get(start)?.line
            );
            if let Some((pc, to)) = placement {
                write!(message,
                    " Branch {pc} -> {to} (line {} to {}) violates windowOK. It requires fallthrough after parent step {paid} through the load.",
                    self.code.get(pc)?.line, self.code.get(to)?.line
                ).ok()?;
            }
            if let Some((a, b)) = lifetime {
                write!(message,
                    " Branch {a} -> {b} (line {} to {}) violates the checkWord lifetime rule for x{}.",
                    self.code.get(a)?.line, self.code.get(b)?.line, c.dest
                ).ok()?;
            }
            let ops: Vec<_> = self.code.iter().map(|i| i.op).collect();
            if let Some(path) = super::super::window::unpaid_path(&ops, paid, start) {
                write!(
                    message,
                    " Path {path:?} reaches the load without a fresh visit to designated parent step {paid}."
                )
                .ok()?;
            } else {
                write!(message,
                    " The separate control-flow check found no load missing a visit to designated parent step {paid}.").ok()?;
            }
            message
                .push_str(" This diagnostic establishes no value, lifetime or memory guarantees.");
            return Some(message);
        }
        None
    }
}

pub(super) fn propose(g: &Region, limit: u64) -> Result<(String, String)> {
    if g.code.is_empty() || g.code.len() > 256 {
        return Err("expected 1..256 streaming instructions".into());
    }
    let cs = clocks(g)?;
    let sites = sites(g, &cs)?;
    let bases = lifetime::bases(g)?;
    let mut keys = vec![TIME];
    for &Base { reg: r, .. } in &bases {
        if sites.iter().any(|s| s.base == r) {
            keys.extend([2 * r, 2 * r + 1])
        }
    }
    let claims = keys
        .into_iter()
        .map(|key| budget(&sites, &cs, key, &own_lengths(g, &cs, &bases, key)))
        .collect::<Result<Vec<_>>>()?;
    let exits = early(g);

    // Both renderings use the same immutable clocks, exits and claims.
    // C evaluation is a trusted part of the test adapter.
    let mut proof = String::from(MODEL);
    // Replay from source with no local object dependency.
    proof.push_str(
        BLOCKS
            .strip_prefix("import LaserCheck.RegionCredits\n")
            .expect("model import"),
    );
    proof.push_str(
        BLOCK_TESTS
            .strip_prefix("import LaserCheck.RegionBlocks\n")
            .expect("block test import"),
    );
    proof.push_str(
        FIELDS
            .strip_prefix("import LaserCheck.RegionBlocks\n")
            .expect("model import"),
    );
    // @ref LLP 0047.010.001#revision — keep the original certificate
    // byte for byte when there are no additional obligations.
    if g.events.requested() {
        const EVENTS: &str =
            include_str!("../../../../../lean/LaserCheck/LaserCheck/RegionEvents.lean");
        proof.push_str(
            EVENTS
                .strip_prefix("import LaserCheck.RegionBlocks\n")
                .expect("events import"),
        );
    }
    g.placements.model(&mut proof);
    if let Some(layout) = &g.calls {
        layout.model(&mut proof);
    }
    let words = g.code.iter().map(|i| i.word).collect::<Vec<_>>();
    writeln!(proof,"\nnamespace Laser.RegionCredits\nset_option maxRecDepth 12000\nset_option maxHeartbeats 6000000\ndef image : Words := {words:?}").unwrap();
    // @ref LLP 0048.003#revision — compare typed instructions against
    // independent decoding at exact positions in the linked word list.
    proof.push_str("def vectorSource : List (Nat × VectorOp) := [");
    for (pc, i) in g.code.iter().enumerate() {
        let op = match i.op {
            Op::Lanes(v) => Some(v.claim()),
            Op::Memory(m) => m.vector_claim(),
            Op::Splat(d, n) => Some(format!(".splat {} {n}", d - VECTOR)),
            Op::Extract(x, v, i) => Some(format!(".extract {x} {} {i}", v - VECTOR)),
            Op::Insert(v, x, i) => Some(format!(".insert {} {x} {i}", v - VECTOR)),
            Op::Bits(op, Width::Q, d, a, b) => {
                let kind = match op {
                    Logic::Or => "orBits",
                    Logic::And => "andBits",
                    Logic::Bic => "bic",
                    Logic::Xor => "xor",
                };
                Some(format!(
                    ".logic .{kind} {} {} {}",
                    d - VECTOR,
                    a - VECTOR,
                    b - VECTOR
                ))
            }
            _ => None,
        };
        if let Some(v) = op {
            write!(proof, "({pc},{v}),").unwrap();
        }
    }
    proof.push_str("]\ntheorem vectors : vectorImage image = vectorSource := by decide +kernel\n");
    let bs = bases
        .iter()
        .map(|b| (b.reg, g.params[b.arg].edit))
        .collect::<Vec<_>>();
    writeln!(
        proof,
        "def views : Bases := {bs:?}\ndef clocks : List Clock := ["
    )
    .unwrap();
    let mut guard = format!(
        "#define STATIC_LIMIT {limit}ULL\nstatic __int128 demand;\nstatic int entry(void){{\nint early=0;\n"
    );
    let mut predicates = String::new();
    for &(how, pc, a, b) in &exits {
        let (tag, expr) = how.render(a, b);
        writeln!(guard, "early |= {expr};").unwrap();
        writeln!(predicates, "  ⟨.{tag},{pc},{a},{b}⟩,").unwrap();
    }
    // Forward exits are entirely inside the body and cannot loop.
    writeln!(
        guard,
        "if(early){{ demand={}; return demand>STATIC_LIMIT ? 32 : -1; }}",
        g.code.len()
    )
    .unwrap();
    for &Clock {
        form,
        slot: r,
        input,
        dest,
        stride,
        init,
        mask,
        stop,
        ..
    } in &cs
    {
        if init.is_none() && stride != 1 {
            return Err(format!("entry X counter x{dest} needs unit stride"));
        }
        if stride > 1
            && !exits
                .iter()
                .any(|&(p, _, a, _)| a == input && matches!(p, Predicate::Odd))
        {
            return Err(format!("missing odd exit for x{input}"));
        }
        if stride == 4
            && !exits
                .iter()
                .any(|&(p, _, a, b)| a == input && b == 1 && matches!(p, Predicate::BitSet))
        {
            return Err(format!("missing second bit exit for x{input}"));
        }
        let start = init.map_or_else(|| "none".into(), |pc| format!("some {pc}"));
        writeln!(
            proof,
            "  ⟨{r},{input},{dest},{stride},{start},{mask},{stop},{form}⟩,"
        )
        .unwrap();
        if init.is_none() || form == Form::Wide {
            writeln!(guard, "__int128 c{r}=frame.reg[{input}][0];").unwrap();
            continue;
        }
        let mask = if mask == 0 { u32::MAX } else { mask };
        writeln!(guard,"uint32_t v{r}=(uint32_t)frame.reg[{input}][0]&{mask}u;\nif(v{r}%{stride})return 33;\n__int128 c{r}=v{r}/{stride};").unwrap();
    }
    // @ref LLP 0046.044.003#revision — exactly one fresh local
    // traversal can follow a paid parent step. Both factors are
    // widened before multiplication. Only the time model may use
    // this aggregate in place of a bound on a local index.
    for c in &cs {
        if let Form::Child(parent) = c.form {
            writeln!(guard, "c{}*=c{parent};", c.slot).unwrap();
        }
    }
    // Bound the parent first so even an input with a 64-bit limit
    // and two full W dimensions cannot overflow the weighted sum.
    for c in &cs {
        if let Form::Window(parent, _) = c.form {
            writeln!(
                guard,
                "if(c{parent}>UINT64_MAX)return 32;\nc{}*=c{parent};",
                c.slot
            )
            .unwrap();
        }
    }
    proof.push_str("]\ndef tests : List ExitTest := [\n");
    proof.push_str(&predicates);
    proof.push_str("]\n");
    index::propose(g, &sites, &cs, &bases, &mut proof, &mut guard)?;
    proof.push_str("def graph : List Site := [\n");
    for s in &sites {
        let slots = |bits: u32| (0..16).filter(|r| bits & (1 << r) != 0).collect::<Vec<_>>();
        let pos = slots(s.positive);
        let edges = s
            .edges
            .iter()
            .map(|&(pc, b)| (pc, slots(b)))
            .collect::<Vec<_>>();
        writeln!(
            proof,
            "  ⟨⟨{},{},{},{},{},{:?}⟩,{pos:?}⟩,",
            s.dec, s.base, s.low, s.high, s.movement, edges
        )
        .unwrap();
    }
    proof.push_str("]\ndef claims : List Budget := [\n");
    for b in &claims {
        let key = b.key;
        let rates = cs
            .iter()
            .zip(&b.rates)
            .map(|(c, k)| (c.slot, *k))
            .collect::<Vec<_>>();
        writeln!(
            proof,
            "  ⟨{},{rates:?},{:?},{:?}⟩,",
            b.key, b.margin, b.released
        )
        .unwrap();
        let mut ask = format!("(__int128)({})", b.margin[0]);
        for &(r, k) in &rates {
            write!(ask, "+c{r}*{k}").unwrap()
        }
        if b.released.contains(&0) {
            ask = String::from("0");
        }
        if key == TIME {
            writeln!(
                guard,
                "demand={ask}; if(demand<1 || demand>STATIC_LIMIT)return 32;"
            )
            .unwrap();
            continue;
        }
        let available = {
            let r = key / 2;
            let &Base { arg: i, root, .. } =
                bases.iter().find(|b| b.reg == r).ok_or("unknown stream")?;
            if key % 2 == 0 {
                format!("(__int128)frame.reg[{root}][0]-frame.bounds[{i}][0]")
            } else {
                format!("(__int128)frame.bounds[{i}][1]-frame.reg[{root}][0]")
            }
        };
        writeln!(guard, "if(({ask})>({available}))return {key};").unwrap();
    }
    guard.push_str("return -1;\n}\n");
    proof.push_str("]\ntheorem accepted : validImage image views clocks tests indexing graph claims := by decide +kernel\n");
    let mask = |m: u32, r: usize| {
        if r >= VECTOR {
            m | (1 << (r - VECTOR))
        } else {
            m
        }
    };
    let input = g.bindings.iter().fold(0u32, |m, (r, _)| mask(m, *r));
    let output = g.outputs.iter().fold(0u32, |m, (r, _)| mask(m, *r));
    let live = g
        .report
        .instructions
        .iter()
        .map(|s| s.vector_live)
        .collect::<Vec<_>>();
    writeln!(proof,"def initialized := Initialized image graph {input} {output}\ntheorem vectorInputs : initialized := initializedOnPaths (live:={live:?}) (by decide +kernel)").unwrap();
    // @ref LLP 0048.004#revision — match source ranges and the full
    // external read-before-write set, even for nested expansions.
    // Derive ranges separately from the invocation lines on the final
    // graph. Freeze what instantiation requested before parsing the image.
    let mut uses = Vec::new();
    let mut at = 0;
    for same in g.code.chunk_by(|a, b| a.line == b.line) {
        if same[0].text.starts_with("use ") {
            uses.push((at, same.len()));
        }
        at += same.len();
    }
    writeln!(proof, "def requestedUses : List (Nat × Nat) := {uses:?}").unwrap();
    proof.push_str("def programs : List RegisterProgram := [");
    for p in &g.programs {
        let body = &p.expected;
        writeln!(
            proof,
            "⟨{}, {body:?}, {}, {}⟩,",
            p.start, p.inputs, p.outputs
        )
        .unwrap();
    }
    proof.push_str(
        "]\ntheorem entries : programsOK image graph requestedUses programs := by decide +kernel\n",
    );
    let checked = "(programsOK image graph requestedUses programs ∧ initialized ∧ vectorImage image = vectorSource ∧ Checked image views clocks tests indexing graph claims)";
    let original = "⟨entries, vectorInputs, vectors, certified accepted⟩";
    let (checked, evidence) = if g.events.requested() {
        g.events.emit(&mut proof);
        (
            format!("({checked} ∧ EventHistories image views graph requestedEvents)"),
            format!("⟨{original}, verifiedEvents eventEvidence⟩"),
        )
    } else {
        (checked.to_owned(), original.to_owned())
    };
    // @ref LLP 0047.010.003#revision — conjoin the placement claim
    // with the same image and graph, including optional memory histories.
    let (checked, evidence) = if g.placements.active() {
        g.placements.emit(g, &mut proof);
        (
            format!(
                "({checked} ∧ (allocation.convention assignedInputs assignedOutputs ∧ allocation.shape image ∧ allocation.OnPaths image graph))"
            ),
            format!("⟨{evidence}, placedABI, Placement.follows assignment⟩"),
        )
    } else {
        (checked, evidence)
    };
    let (checked, evidence) = if let Some(layout) = &g.calls {
        layout.emit(g, &mut proof);
        (
            format!(
                "({checked} ∧ Private.valid layout allocation image linkedImage graph ∧ Private.AllReturn layout linkedImage)"
            ),
            format!("⟨{evidence}, mappedCalls, Private.returnsToCaller mappedCalls⟩"),
        )
    } else {
        (checked, evidence)
    };
    if g.rows.is_empty() {
        writeln!(proof, "theorem checked : {checked} := {evidence}").unwrap();
    } else {
        proof.push_str("def requested : List (Table × Nat) := [");
        for t in &g.rows {
            writeln!(
                proof,
                "(⟨{},{},{},{}⟩,{}),",
                t.root, t.cap, t.bytes, t.bits, g.params[t.arg].bytes
            )
            .unwrap();
        }
        writeln!(
            proof,
            "]\ntheorem requestedOK : exactRows image indexing requested := by decide +kernel"
        )
        .unwrap();
        writeln!(proof, "theorem checked : {checked} ∧ exactRows image indexing requested ∧ \
            fixedRows image graph requested ∧ RowAddresses image indexing graph clocks requested := \
            ⟨{evidence}, requestedOK, by decide +kernel, exactAt (certified accepted) requestedOK⟩").unwrap();
    }
    proof.push_str("#print axioms checked\nend Laser.RegionCredits\n");
    Ok((proof, guard))
}

// @ref LLP 0048.006#budgets — two debits may share a cycle.
// The size bound for one count must not shift to the other.
#[test]
fn preserve_affine_entry_for_every_pair_of_counts() {
    let clock = |slot, maximum| Clock {
        form: Form::Down,
        slot,
        input: slot,
        dest: slot,
        maximum,
        stride: 1,
        init: None,
        mask: 0,
        born: 0,
        stop: 4,
    };
    let step = |dec, positive, movement, to| Site {
        dec,
        positive,
        base: 3,
        high: movement,
        movement,
        low: 0,
        edges: vec![(to, 0)],
    };
    for cs in [[clock(0, 64), clock(1, 1)], [clock(0, 1), clock(1, 64)]] {
        for width in [3, 4, 17, 48, 96] {
            let graph = [
                step(NONE, 0, 0, 1),
                step(NONE, 3, width, 2),
                step(0, 3, 0, 3),
                step(1, 2, 0, 1),
            ];
            let old = small_budget(&graph, &cs, 7, &[true; 4], &[]).unwrap();
            let new = budget(&graph, &cs, 7, &[]).unwrap();
            assert_eq!(new.rates.iter().sum::<i64>(), width);
            for a in [0, 1, 64] {
                for b in [0, 1, 64] {
                    let demand = |q: &Budget| q.margin[0] + a * q.rates[0] + b * q.rates[1];
                    assert!(demand(&new) <= demand(&old));
                }
            }
        }
    }
}

// @ref LLP 0049.005#entry-refusal — distinguish the abstract
// count domain from actual capacities of directly bound slices.
#[test]
fn match_source_units_and_all_copies() {
    let source = include_str!("../../../../../examples/crossing/paired.lsrk");
    let beam = laser_syntax::compact::lower_selection(source).unwrap().0;
    let module = laser_ir::elaborate_k("region", &beam, &[], None).0;
    let (mut g, _) = Region::place_locals(&module, "pair_edit,a=x0,b=x3").unwrap();
    let mut cs = clocks(&g).unwrap();
    let bases = lifetime::bases(&g).unwrap();
    // x1 is now the first cursor, x4 the first count. Reverse
    // the clock order and introduce another lifetime of the same input.
    assert_eq!(own_lengths(&g, &cs, &bases, 3), vec![(0, 8)]);
    cs.reverse();
    assert!(own_lengths(&g, &cs, &bases, 2).is_empty());
    assert_eq!(own_lengths(&g, &cs, &bases, 3), vec![(1, 8)]);
    assert_eq!(own_lengths(&g, &cs, &bases, 5), vec![(0, 8)]);
    cs[0].input = cs[1].input;
    assert_eq!(own_lengths(&g, &cs, &bases, 3), vec![(0, 8), (1, 8)]);
    cs[0].mask = 255;
    cs[1].stride = 2;
    assert!(own_lengths(&g, &cs, &bases, 3).is_empty());
    cs[1].stride = 1;
    let slot = g
        .bindings
        .iter()
        .position(|&(r, _)| r == cs[1].input)
        .unwrap();
    g.bindings[slot].1 = Source::Length(0, 2);
    assert!(own_lengths(&g, &cs, &bases, 3).is_empty());
    g.bindings[slot].1 = Source::Length(0, 1);
    let root = g.bindings.iter().position(|&(r, _)| r == 1).unwrap();
    g.bindings[root].1 = Source::Address(0, Some(1));
    assert!(own_lengths(&g, &cs, &bases, 3).is_empty());
}

#[test]
fn exact_capacities_preserve_admission_and_reject_a_positive_bias() {
    let clock = |slot| Clock {
        form: Form::Down,
        slot,
        input: slot,
        dest: slot,
        maximum: u32::MAX.into(),
        stride: 1,
        init: Some(0),
        mask: 0,
        born: 1,
        stop: 4,
    };
    let cs = [clock(0), clock(1)];
    let site = |dec, positive, movement, to| Site {
        dec,
        positive,
        base: 3,
        high: movement,
        movement,
        low: 0,
        edges: vec![(to, 0)],
    };
    for width in [1, 2, 4, 8] {
        let mut graph = [
            site(NONE, 0, 0, 1),
            site(NONE, 3, width, 2),
            site(0, 3, 0, 3),
            site(1, 2, 0, 1),
        ];
        let old = budget(&graph, &cs, 7, &[]).unwrap();
        for i in 0..2 {
            let own = [(i, width)];
            let new = budget(&graph, &cs, 7, &own).unwrap();
            assert_eq!(new.rates[i], width);
            for a in [0, 1, 64, u32::MAX as i64] {
                for b in [0, 1, 64, u32::MAX as i64] {
                    let available = [a, b][i] * width;
                    let admits =
                        |q: &Budget| q.margin[0] + q.rates[0] * a + q.rates[1] * b <= available;
                    assert!(!admits(&old) || admits(&new));
                    assert!(admits(&new));
                }
            }
        }
        // A second access beyond the present word needs extra
        // headroom. The zero-bias proposal must be discarded.
        graph[1].high += width;
        let fallback = budget(&graph, &cs, 7, &[(0, width)]).unwrap();
        let previous = budget(&graph, &cs, 7, &[]).unwrap();
        assert_eq!(fallback.margin, previous.margin);
        assert_eq!(fallback.rates, previous.rates);
        // One element in both buffers is insufficient. The old
        // search can charge extra bytes as a rate or an entry bias.
        assert!(fallback.margin[0] + fallback.rates.iter().sum::<i64>() > width);
        graph[1].high = width;
        graph[2].dec = NONE;
        let other = budget(&graph, &cs, 7, &[(0, width), (1, width)]).unwrap();
        assert_eq!(other.rates, [0, width]);
    }
}
