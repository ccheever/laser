//! @ref LLP 0046.044#check-an-exact-body-at-entry — propose a certificate.
//! This search is untrusted. A successful search cannot enable execution.
mod index;
use super::super::flow;
use super::super::isa::{Logic, Op, Test, Width, Z};
use super::{Region, Result, Source};
use std::fmt::Write;

const NONE: usize = 16;
const TIME: usize = 32;
const ENTRY: usize = 256;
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
const BLOCKS: &str = include_str!("../../../../../lean/LaserCheck/LaserCheck/RegionBlocks.lean");
const MODEL: &str = include_str!("../../../../../lean/LaserCheck/LaserCheck/RegionCredits.lean");

struct Clock {
    reg: usize,
    maximum: u64,
    stride: u32,
    init: usize,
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
    edges: Vec<(usize, usize)>,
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

// Count logical groups. A stride of two requires an independent
// register-only odd exit. Retirement permits the physical register
// to hold data only if no path leads back to a use of this clock.
fn clocks(g: &Region) -> Result<Vec<Clock>> {
    let mut out = vec![];
    for &(reg, source) in &g.bindings {
        if !matches!(
            source,
            Source::Length(..) | Source::Value(..) | Source::Groups(..)
        ) {
            continue;
        }
        let normalized = g
            .code
            .iter()
            .position(|s| matches!(s.op,Op::Lsr(r,a,0) if r==reg && a==r));
        let native = match source {
            Source::Groups(..) => true,
            Source::Value(i) => g.params[i].bytes == 8,
            _ => false,
        };
        let init = match normalized {
            Some(n) => n,
            None if !g
                .code
                .iter()
                .any(|s| matches!(s.op,Op::Sub(d,a,..) if d==reg && a==reg)) =>
            {
                continue;
            }
            None if native => ENTRY,
            None => return Err(format!("missing W normalization for counter x{reg}")),
        };
        let mask = match (
            g.code.get(init + 1).map(|s| s.op),
            g.code.get(init + 2).map(|s| s.op),
        ) {
            (Some(Op::Move(v, k)), Some(Op::Bits(Logic::And, Width::X, r, a, b)))
                if r == reg && a == r && b == v =>
            {
                k
            }
            _ => 0,
        };
        let born = if init == ENTRY {
            0
        } else {
            init + if mask == 0 { 1 } else { 3 }
        };
        // Follow the normalized value until a different definition
        // replaces it. Later arithmetic can use the same register.
        let mut stride = None;
        let mut stop = born;
        let mut seen = vec![false; g.code.len()];
        let mut pending = vec![born];
        while let Some(pc) = pending.pop() {
            let op = g.code.get(pc).ok_or("clock reaches end of graph")?.op;
            if seen[pc] {
                continue;
            }
            seen[pc] = true;
            match op {
                Op::Sub(d, a, k, _) if d == reg && a == reg => {
                    if !(1..=2).contains(&k) || stride.is_some_and(|s| s != k) {
                        return Err(format!("mixed or unsupported steps in x{reg}"));
                    }
                    stride = Some(k);
                    stop = stop.max(pc + 1);
                }
                Op::Branch(Test::Zero(r, ..), _) if r == reg => stop = stop.max(pc + 1),
                _ if flow::effects(op, 0).1 & (1 << reg) != 0 => continue,
                _ => (),
            }
            pending.extend(flow::successors(op, pc).into_iter().map(|(_, to)| to));
        }
        // A zero-tested tail can pay for one last access without
        // decrementing the register. Its contribution never decreases.
        if stop == born {
            continue;
        }
        let stride = stride.unwrap_or(1);
        // Nested back edges can extend the lifetime transitively.
        while let Some(i) = g.code[stop..]
            .iter()
            .rposition(|s| matches!(s.op,Op::Branch(_,to) if to<stop))
        {
            stop += i + 1;
        }
        // Prefer bounds that hold across the declared input domain.
        // A second, independent counter can dominate a huge X limit.
        let maximum = match source {
            _ if mask != 0 => u64::from(mask),
            Source::Value(_) if init == ENTRY => u64::MAX,
            Source::Groups(_, _, d) | Source::Length(_, d) => u64::from(u32::MAX / d),
            _ => u64::from(u32::MAX),
        } / u64::from(stride);
        out.push(Clock {
            reg,
            maximum,
            stride,
            init,
            mask,
            born,
            stop,
        });
    }
    if out.len() > 2 {
        return Err("at most two clocks in the streaming trial".into());
    }
    out.sort_by_key(|c| c.reg);
    Ok(out)
}

fn sites(g: &Region, cs: &[Clock]) -> Result<Vec<Site>> {
    let mut sites = Vec::<Site>::new();
    for (pc, i) in g.code.iter().enumerate() {
        let active = |r| {
            cs.iter()
                .any(|c| c.reg == r && (c.born..c.stop).contains(&pc))
        };
        let mut s = Site {
            dec: NONE,
            base: NONE,
            low: 0,
            high: 0,
            movement: 0,
            edges: vec![(pc + 1, NONE)],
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
            Op::Sub(r, a, ..) if r == a && active(r) => s.dec = r,
            Op::Branch(Test::Always, to) => s.edges = vec![(to, NONE)],
            Op::Branch(t, to) => {
                let (r, zero) = match t {
                    Test::Zero(r, _, z) if active(r) => (r, z),
                    Test::Bit(Z, z)
                        if pc > 0 && matches!(g.code[pc - 1].op, Op::Sub(_, _, _, true)) =>
                    {
                        (sites[pc - 1].dec, z)
                    }
                    _ => (NONE, true),
                };
                s.edges = vec![
                    (to, if zero { NONE } else { r }),
                    (pc + 1, if zero { r } else { NONE }),
                ];
            }
            _ => (),
        }
        sites.push(s);
    }
    let mut facts = vec![None; sites.len()];
    facts[0] = Some(0u32);
    let mut pending = vec![0];
    while let Some(pc) = pending.pop() {
        let after = facts[pc].unwrap() & !(1 << sites[pc].dec);
        for &(to, gain) in &sites[pc].edges {
            let bits = (after | (1 << gain)) & 0xffff;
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
            return Err(format!(
                "unproved positive counter x{} at +{}",
                s.dec,
                4 * pc
            ));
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
    released: &[usize],
    rates: &[i64],
) -> Option<Vec<i64>> {
    let dot = |mask: u32| {
        cs.iter()
            .zip(rates)
            .filter(|(c, _)| mask & (1 << c.reg) != 0)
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
                if released.contains(&to) {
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

fn budget(sites: &[Site], cs: &[Clock], key: usize) -> Result<Budget> {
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
    let mut best = None;
    for &a in choices(0) {
        for &b in choices(1) {
            let rates = [a, b][..cs.len()].to_vec();
            if let Some(margin) = margins(sites, cs, key, &released, &rates) {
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
                            released: released.clone(),
                        },
                    ));
                }
            }
        }
    }
    best.map(|(_, b)| b)
        .ok_or_else(|| format!("no finite streaming budget for key {key}"))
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

pub(super) fn propose(g: &Region) -> Result<(String, String)> {
    if g.code.is_empty() || g.code.len() > 256 {
        return Err("expected 1..256 streaming instructions".into());
    }
    let cs = clocks(g)?;
    let sites = sites(g, &cs)?;
    let bases: Vec<_> = g
        .bindings
        .iter()
        .filter_map(|&(reg, src)| match src {
            Source::Address(i, _) => Some((reg, i)),
            _ => None,
        })
        .collect();
    let mut keys = vec![TIME];
    for &(r, _) in &bases {
        keys.extend([2 * r, 2 * r + 1])
    }
    let claims = keys
        .into_iter()
        .map(|key| budget(&sites, &cs, key))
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
        FIELDS
            .strip_prefix("import LaserCheck.RegionBlocks\n")
            .expect("model import"),
    );
    let words = g.code.iter().map(|i| i.word).collect::<Vec<_>>();
    writeln!(proof,"\nnamespace Laser.RegionCredits\nset_option maxRecDepth 12000\nset_option maxHeartbeats 6000000\ndef image : Words := {words:?}").unwrap();
    let bs = bases
        .iter()
        .map(|&(r, i)| (r, g.params[i].edit))
        .collect::<Vec<_>>();
    writeln!(
        proof,
        "def views : Bases := {bs:?}\ndef clocks : List Clock := ["
    )
    .unwrap();
    let mut guard = String::from("static int entry(void){\nint early=0;\n");
    let mut predicates = String::new();
    for &(how, pc, a, b) in &exits {
        let (tag, expr) = how.render(a, b);
        writeln!(guard, "early |= {expr};").unwrap();
        writeln!(predicates, "  ⟨.{tag},{pc},{a},{b}⟩,").unwrap();
    }
    guard.push_str("if(early)return -1;\n");
    for &Clock {
        reg: r,
        stride,
        init,
        mask,
        stop,
        ..
    } in &cs
    {
        if init == ENTRY && stride != 1 {
            return Err(format!("entry X counter x{r} needs unit stride"));
        }
        if stride > 1
            && !exits
                .iter()
                .any(|&(p, _, a, _)| a == r && matches!(p, Predicate::Odd))
        {
            return Err(format!("missing odd exit for x{r}"));
        }
        writeln!(proof, "  ⟨{r},{stride},{init},{mask},{stop}⟩,").unwrap();
        if init == ENTRY {
            writeln!(guard, "__int128 c{r}=frame.reg[{r}][0];").unwrap();
            continue;
        }
        let mask = if mask == 0 { u32::MAX } else { mask };
        writeln!(guard,"uint32_t v{r}=(uint32_t)frame.reg[{r}][0]&{mask}u;\nif(v{r}%{stride})return 33;\n__int128 c{r}=v{r}/{stride};").unwrap();
    }
    proof.push_str("]\ndef tests : List ExitTest := [\n");
    proof.push_str(&predicates);
    proof.push_str("]\n");
    index::propose(g, &sites, &cs, &mut proof, &mut guard)?;
    proof.push_str("def graph : List Site := [\n");
    for s in &sites {
        let pos: Vec<_> = (0..16).filter(|r| s.positive & (1 << r) != 0).collect();
        writeln!(
            proof,
            "  ⟨⟨{},{},{},{},{},{:?}⟩,{pos:?}⟩,",
            s.dec, s.base, s.low, s.high, s.movement, s.edges
        )
        .unwrap();
    }
    proof.push_str("]\ndef claims : List Budget := [\n");
    for b in &claims {
        let key = b.key;
        let rates = cs
            .iter()
            .zip(&b.rates)
            .map(|(c, k)| (c.reg, *k))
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
        let available = if key == TIME {
            "LIMIT".into()
        } else {
            let r = key / 2;
            let &(_, i) = bases
                .iter()
                .find(|&&(reg, _)| reg == r)
                .ok_or("unknown stream")?;
            if key % 2 == 0 {
                format!("(__int128)frame.reg[{r}][0]-frame.bounds[{i}][0]")
            } else {
                format!("(__int128)frame.bounds[{i}][1]-frame.reg[{r}][0]")
            }
        };
        writeln!(guard, "if(({ask})>({available}))return {key};").unwrap();
    }
    guard.push_str("return -1;\n}\n");
    proof.push_str("]\ntheorem accepted : validImage image views clocks tests indexing graph claims := by decide +kernel\ntheorem checked : Checked image views clocks tests indexing graph claims := certified accepted\n#print axioms checked\nend Laser.RegionCredits\n");
    Ok((proof, guard))
}
