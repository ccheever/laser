//! @ref LLP 0046.044.002#proposal — infer the entry source, physical
//! location and logical budget separately. Lean checks all three.
use super::{
    Clock, Logic, Op, Region, Result, Source, Test, Width, flow,
    induction::{self, Form},
};
use std::fmt::Write;

fn countdown(
    g: &Region,
    input: usize,
    source: Source,
    dest: usize,
    init: Option<usize>,
) -> Result<Option<Clock>> {
    let mask = match init.and_then(|i| Some((g.code.get(i + 1)?.op, g.code.get(i + 2)?.op))) {
        Some((Op::Move(v, k), Op::Bits(Logic::And, Width::X, r, a, b)))
            if r == dest && a == r && b == v =>
        {
            k
        }
        _ => 0,
    };
    let born = init.map_or(0, |i| i + if mask == 0 { 1 } else { 3 });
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
            Op::Sub(d, a, k, _) if d == dest && d == a => {
                if !matches!(k, 1 | 2 | 4) || stride.is_some_and(|s| s != k) {
                    return Err(format!("mixed or unsupported steps in x{dest}"));
                }
                stride = Some(k);
                stop = stop.max(pc + 1);
            }
            Op::Branch(Test::Zero(r, ..), _) if r == dest => stop = stop.max(pc + 1),
            _ if flow::effects(op, 0).1 & (1 << dest) != 0 => continue,
            _ => (),
        }
        pending.extend(flow::successors(op, pc).into_iter().map(|(_, to)| to));
    }
    // A normalized, zero-tested tail may pay for one last item.
    if stop == born || (init.is_none() && stride.is_none()) {
        return Ok(None);
    }
    let stride = stride.unwrap_or(1);
    stop = induction::extend(g, stop);
    let maximum = match source {
        _ if mask != 0 => u64::from(mask),
        Source::Value(_) if init.is_none() => u64::MAX,
        Source::Groups(_, _, d) | Source::Length(_, d) => u64::from(u32::MAX / d),
        _ => u64::from(u32::MAX),
    } / u64::from(stride);
    Ok(Some(Clock {
        form: Form::Down,
        slot: dest,
        input,
        dest,
        maximum,
        stride,
        init,
        mask,
        born,
        stop,
    }))
}

fn assign_slots(cs: &mut [Clock], mut used: u32) -> Result<u32> {
    if cs.len() + used.count_ones() as usize > 16 {
        return Err("at most sixteen count lifetimes per trial".into());
    }
    for c in cs {
        if used & (1 << c.dest) != 0 {
            c.slot = (!used).trailing_zeros() as usize;
        }
        used |= 1 << c.slot;
    }
    Ok(used)
}

pub(super) fn clocks(g: &Region) -> Result<Vec<Clock>> {
    let mut cs = vec![];
    for &(input, source) in &g.bindings {
        let native = match source {
            Source::Value(i) => g.params[i].bytes == 8,
            Source::Length(..) | Source::MinLength(_) => false,
            Source::Groups(..) => true,
            _ => continue,
        };
        if native && let Some(c) = countdown(g, input, source, input, None)? {
            cs.push(c);
        }
        for (pc, i) in g.code.iter().enumerate() {
            if let Op::Lsr(dest, a, 0) = i.op
                && a == input
                && let Some(c) = countdown(g, input, source, dest, Some(pc))?
            {
                cs.push(c);
            }
            if flow::effects(i.op, 0).1 & (1 << input) != 0
                && !matches!(i.op,Op::Lsr(r,a,0) if r==input && a==input)
            {
                break;
            }
        }
    }
    induction::discover(g, &mut cs);
    // Keep the ordinary slot number for single-use registers. New
    // lifetimes of the same location must spend a different budget.
    let used = assign_slots(&mut cs, 0)?;
    induction::children(g, &mut cs);
    let previous = cs.len();
    induction::windows(g, &mut cs);
    assign_slots(&mut cs[previous..], used)?;
    cs.sort_by_key(|c| c.slot);
    // Diagnose a missing conversion on an entry countdown, without
    // treating an unrelated subtraction after replacement as a use.
    for &(r, src) in &g.bindings {
        if matches!(
            src,
            Source::Length(..) | Source::MinLength(_) | Source::Value(..)
        ) && !cs.iter().any(|c| c.dest == r)
        {
            let first = g
                .code
                .iter()
                .find(|i| flow::effects(i.op, 0).1 & (1 << r) != 0);
            if first
                .is_some_and(|i| matches!(i.op,Op::Sub(d,a,..) | Op::Lsr(d,a,_) if d==r && a==r))
                && g.code
                    .iter()
                    .any(|i| matches!(i.op,Op::Sub(d,a,..) if d==r && a==r))
            {
                return Err(format!("missing W normalization for counter x{r}"));
            }
        }
    }
    Ok(cs)
}

// Each copy has its own pair of cursor budgets. Never read an
// uninitialized destination from the adapter when computing them.
#[derive(Clone, Copy)]
pub(super) struct Base {
    pub reg: usize,
    pub arg: usize,
    pub root: usize,
    pub copy: Option<usize>,
}

pub(super) fn bases(g: &Region) -> Result<Vec<Base>> {
    let mut out = g
        .bindings
        .iter()
        .filter_map(|&(r, b)| match b {
            Source::Address(arg, _) => Some(Base {
                reg: r,
                arg,
                root: r,
                copy: None,
            }),
            _ => None,
        })
        .collect::<Vec<_>>();
    for (pc, i) in g.code.iter().enumerate() {
        if let Op::AddImm(d, r, 0) = i.op
            && let Some(&from) = out.iter().find(|b| b.reg == r && b.copy.is_none())
        {
            if out.iter().any(|b| b.reg == d) {
                return Err(format!("repeated cursor x{d}"));
            }
            out.push(Base {
                reg: d,
                arg: from.arg,
                root: r,
                copy: Some(pc),
            });
        }
    }
    Ok(out)
}

pub(super) fn root_of(bs: &[Base], reg: usize) -> Result<usize> {
    bs.iter()
        .find(|b| b.reg == reg)
        .map(|b| b.root)
        .ok_or_else(|| "unknown stream".into())
}

pub(super) fn copies(proof: &mut String, bs: &[Base]) {
    proof.push_str("],[");
    for b in bs {
        if let Some(pc) = b.copy {
            write!(proof, "⟨{},{},{pc}⟩,", b.reg, b.root).unwrap();
        }
    }
}
