//! @ref LLP 0047.001#follow-the-validated-field — recover a precise
//! dependency from one indexed access. Only attach to an already covered
//! access. Failure here never removes a guard or creates a new premise.
use super::super::super::isa::Mode;
use super::super::spans::previous;
use super::{Access, C, Cell, Op, Program, Reg, State, Test, Validation, Width, Z, bit};

#[derive(Debug)]
pub struct Loan {
    pub source: String,
    pub target: String,
    pub start: usize,
    pub exit: usize,
    pub stride: usize,
    pub reload: usize,
    pub lane: usize,
    pub add: usize,
    pub access: usize,
    pub element_bytes: usize,
    pub(crate) scan: Scan,
    pub(crate) immutable: usize,
    pub(crate) destination: usize,
    pub(crate) validation: usize,
}

// Register roles at the scan cutpoint. These are inputs to the word
// checker, never facts about what these instructions do.
#[derive(Debug)]
pub(crate) struct Scan {
    pub cursor: Reg,
    pub index: Reg,
    pub cap: Reg,
    pub counter: Reg,
    pub reject: usize,
    pub skip: Option<usize>,
}

fn scan(
    p: &Program,
    states: &[State],
    pass: &Validation,
    dest: usize,
    group: usize,
) -> Option<Scan> {
    let head = pass.start / 4;
    let end = pass.exit / 4;
    let Op::Memory(first) = p.r.code[head].op else {
        return None;
    };
    if first.count() != 1 || !matches!(first.mode, Mode::Post) {
        return None;
    }
    let cursor = first.base;
    let index = first.a;
    let mut compare = None;
    let mut reject = None;
    let mut sub = None;
    let mut branch = false;
    // Deliberately narrower than ordinary validation discovery. Check
    // every word in a straight-line successful iteration, including the
    // rejection destination and all prologue/loop-carried registers.
    for pc in head + 1..end {
        let exit = match p.r.code[pc].op {
            Op::Branch(Test::BitZero(a, k, false), to) if a == index && k < 8 => to,
            Op::Cmp(a, b) if a == index && compare.is_none() => {
                let s = &states[pc];
                let cap = p.v.cap(dest);
                if s.num.bound(b, cap) > 0 || s.num.bound(cap, b) > 0 {
                    return None;
                }
                compare = Some((pc, b));
                continue;
            }
            Op::Branch(Test::Bit(C, true), to) if !branch => {
                if p.g[pc].incoming?.guard(p.r, C)? != compare?.0 {
                    return None;
                }
                branch = true;
                to
            }
            Op::Sub(d, a, k, _) if a == d && k as usize == pass.stride && sub.is_none() => {
                sub = Some((pc, d));
                continue;
            }
            _ => return None,
        };
        if (head..=end + 1).contains(&exit) || reject.is_some_and(|r| r != exit) {
            return None;
        }
        reject = Some(exit);
    }
    let (dec, counter) = sub?;
    let (_, cap) = compare?;
    if !branch || [cap, index, cursor].contains(&counter) || [index, cursor].contains(&cap) {
        return None;
    }
    match p.r.code[end].op {
        Op::Branch(Test::Bit(Z, false), h)
            if h == head && p.g[end].incoming?.guard(p.r, Z)? == dec =>
        {
            ()
        }
        Op::Branch(Test::Zero(a, Width::X, false), h) if h == head && a == counter => (),
        _ => return None,
    }
    let s = &states[head];
    let extent = p.v.cap(pass.arg);
    // Cursor + counter = input extent. On the first iteration cursor
    // is zero. Each post-increment consumes exactly one decrement.
    let left = p.v.left(cursor);
    if s.whole & bit(counter) == 0
        || s.num.bound(counter, left) > 0
        || s.num.bound(left, counter) > 0
        || s.num.min(counter) < pass.stride as i64
        || s.num.bits[extent].residue(pass.stride) != Some(0)
        || s.num.bits[p.v.cap(dest)].residue(group) != Some(0)
    {
        return None;
    }
    // validation::walk already checks cursor zero separately on every
    // entry except the back edge. Exempt at most one shortcut, only
    // where all 64 bits still equal the source extent.
    let mut skip = None;
    for (pc, state) in states.iter().enumerate().take(head) {
        if let Op::Branch(Test::Zero(reg, Width::X, true), to) = p.r.code[pc].op
            && reg == counter
            && to == end + 1
        {
            if skip.is_some()
                || state.whole & bit(reg) == 0
                || state.num.bound(reg, extent) > 0
                || state.num.bound(extent, reg) > 0
            {
                return None;
            }
            skip = Some(pc);
        }
    }
    Some(Scan {
        skip,
        cursor,
        index,
        cap,
        counter,
        reject: reject? * 4,
    })
}

// Walk the sole incoming fallthrough path. No back edge, interior jump
// or ambiguous reaching definition can supply an instruction here.
fn definition(p: &Program, mut pc: usize, r: Reg) -> Option<usize> {
    loop {
        let pred = previous(p.g, pc)?;
        if pred + 1 != pc || p.g[pred].edges.as_slice() != [("fallthrough", pc)] {
            return None;
        }
        if p.g[pred].writes & bit(r) != 0 {
            return Some(pred);
        }
        pc = pred;
    }
}

pub(super) fn find(p: &Program, states: &[State], pc: usize, m: Access) -> Option<Loan> {
    if m.updates() || m.offset() != 0 || p.validations.is_empty() {
        return None;
    }
    let add = definition(p, pc, m.base)?;
    let Op::Add(_, base, index, k) = p.r.code[add].op else {
        return None;
    };
    let Cell::Address(dest, true) = p.g[add].incoming?.cell[base] else {
        return None;
    };
    let width = p.r.params[dest].bytes;
    if 1usize << k != width || m.size() % width != 0 || !m.load && !p.r.params[dest].edit {
        return None;
    }
    let group = m.size() / width;
    let reload = definition(p, add, index)?;
    let Op::Memory(read) = p.r.code[reload].op else {
        return None;
    };
    if !read.load
        || read.bytes != 4
        || read.offset() != 0
        || !matches!(read.mode, Mode::Offset | Mode::Post)
    {
        return None;
    }
    let lane = if read.a == index {
        0
    } else if read.pair() == Some(index) {
        1
    } else {
        return None;
    };
    let s = &states[reload];
    let source = s.footprint(p, reload, read)?;
    if p.r.params[source].edit
        || p.r.params[source].bytes != 4
        || states[add].whole & bit(index) == 0
    {
        return None;
    }
    let target_slot = p.v.args.iter().position(|&a| a == dest)?;
    for (j, pass) in p.validations.iter().enumerate() {
        if pass.arg != source
            || s.published & bit(j) == 0
            || !s.num.bits[read.base]
                .residue(pass.stride)
                .is_some_and(|i| (i + lane) % pass.stride == 0)
        {
            continue;
        }
        let Some(f) = pass.fields.iter().find(|f| f.slot == 0) else {
            continue;
        };
        if f.always.below & (1 << target_slot) == 0
            || usize::from(f.always.zero) & (group - 1) != group - 1
        {
            continue;
        }
        let Some(scan) = scan(p, states, pass, dest, group) else {
            continue;
        };
        return Some(Loan {
            source: p.r.params[source].name.clone(),
            target: p.r.params[dest].name.clone(),
            start: pass.start,
            exit: pass.exit,
            stride: pass.stride,
            reload: reload * 4,
            lane,
            add: add * 4,
            access: pc * 4,
            element_bytes: width,
            scan,
            immutable: source,
            destination: dest,
            validation: j,
        });
    }
    None
}
