//! @ref LLP 0049.019.003#obligations — a must analysis over decoded
//! definitions. Roots are permissions, never evidence of address bounds.
use super::{
    Access, Dispatch, Effects, FLAGS, IrModule, Plan, Result, V, allowed,
    decode::{Arg, Mem, Op, decode},
    names,
};
use laser_ir::{ScalarTy, Ty};
use laser_syntax::ParamMode;
use std::collections::VecDeque;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Val {
    Unset,
    Data,
    Zero,
    Range(u32, u32),
    Clz(usize, usize),
    View(usize, bool),
    Out(u32),
    Pc(usize, i64),
    Table {
        adr: usize,
        add: usize,
        base: i64,
        clz: usize,
        lo: u32,
        hi: u32,
        shift: u32,
    },
}
use Val::*;
impl Val {
    fn scalar(self) -> bool {
        matches!(self, Data | Range(..) | Clz(..) | Zero)
    }
    fn bounds(self) -> (u32, u32) {
        match self {
            Range(a, b) => (a, b),
            Zero => (0, 0),
            _ => (0, u32::MAX),
        }
    }
    fn join(self, other: Self) -> Self {
        if self == other {
            self
        } else if let (
            Table {
                adr,
                add,
                clz,
                base,
                shift,
                lo,
                hi,
            },
            Table {
                adr: a,
                add: b,
                clz: c,
                base: z,
                shift: s,
                lo: l,
                hi: h,
            },
        ) = (self, other)
            && (adr, add, clz, base, shift) == (a, b, c, z, s)
        {
            // The same calculation reaches the join with a wider range
            // as more predecessors arrive. Keep the reaching definitions.
            Table {
                adr,
                add,
                clz,
                base,
                shift,
                lo: lo.min(l),
                hi: hi.max(h),
            }
        } else if self.scalar() && other.scalar() {
            let (a, b) = self.bounds();
            let (c, d) = other.bounds();
            if a.min(c) == 0 && b.max(d) == u32::MAX {
                Data
            } else {
                Range(a.min(c), b.max(d))
            }
        } else {
            Unset
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Test {
    Other,
    Compare(usize, u32),
    Upper(usize, u32),
}
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
struct State {
    g: [Val; 18],
    dirty: u32,
    vector: u32,
    flags: Option<Test>,
    stored: bool,
}
impl State {
    fn initial(m: &IrModule, name: &str) -> Result<Self> {
        let f = m
            .functions
            .iter()
            .find(|f| f.name == name)
            .ok_or_else(|| format!("missing specification {name}"))?;
        if !f.is_pub
            || !f.export_abi
            || !f.facets.no_gc
            || !f.certify.no_alloc
            || f.facets.raw
            || f.facets.may_gc
            || f.facets.fail_sum.is_some()
            || f.facets.preserve_none
            || f.operation.is_some()
            || f.facets.must_tail
            || !f.requires.is_empty()
            || !f.ensures.is_empty()
            || !f.validated.is_empty()
            || f.view_method
        {
            return Err("expected plain @export_abi pub fn, no_gc, certify no_alloc".into());
        }
        let mut g = [Unset; 18];
        let mut dirty = 0;
        let mut i = 0;
        for id in &f.params {
            let arg = &f.locals[id.0 as usize];
            match (arg.ty, arg.mode) {
                (Ty::Scalar(ScalarTy::U64), ParamMode::In) => g[i] = Data,
                (Ty::Scalar(ScalarTy::U32), ParamMode::In) => {
                    g[i] = Data;
                    dirty |= 1 << i;
                }
                (
                    Ty::Slice {
                        elem: ScalarTy::U32,
                        writable,
                    },
                    mode,
                ) if matches!(
                    (writable, mode),
                    (true, ParamMode::InOut) | (false, ParamMode::In)
                ) =>
                {
                    g[i] = View(i, writable);
                    i += 1;
                    g[i] = Data;
                    dirty |= 1 << i;
                }
                _ => return Err("expected u32, u64 or u32 views".into()),
            }
            i += 1;
            if i >= 8 {
                return Err("result pointer must fit in x0..x7".into());
            }
        }
        g[i] = Out(match f.ret_ty {
            Ty::Scalar(ScalarTy::U32) => 4,
            Ty::Scalar(ScalarTy::U64) => 8,
            _ => return Err("entry must return u32 or u64".into()),
        });
        Ok(Self {
            g,
            vector: 0,
            dirty,
            flags: None,
            stored: false,
        })
    }

    fn join(&mut self, other: &Self) -> Result<bool> {
        if self.stored != other.stored {
            return Err("inconsistent result write at join".into());
        }
        let old = *self;
        for (x, y) in self.g.iter_mut().zip(other.g) {
            *x = x.join(y)
        }
        self.vector &= other.vector;
        self.dirty |= other.dirty;
        if self.flags != other.flags {
            self.flags = match (self.flags, other.flags) {
                (Some(_), Some(_)) => Some(Test::Other),
                _ => None,
            }
        }
        Ok(old != *self)
    }

    // Branch refinements apply only to a still-live definition. A
    // lower bound on a W input never constrains the high half of X.
    fn refine(&mut self, cond: u32) {
        let (r, lo, hi) = match (self.flags, cond) {
            (Some(Test::Compare(r, k)), 2) => (r, k, u32::MAX),
            (Some(Test::Compare(r, k)), 3) if k > 0 => (r, 0, k - 1),
            (Some(Test::Compare(r, k)), 0) => (r, k, k),
            (Some(Test::Compare(r, k) | Test::Upper(r, k)), 9) => (r, 0, k),
            _ => return,
        };
        if let Data | Range(..) = self.g[r] {
            let (a, b) = self.g[r].bounds();
            let (l, h) = (lo.max(a), hi.min(b));
            if l <= h {
                self.g[r] = Range(l, h);
            }
        }
    }
}

struct Step<'a> {
    state: State,
    effects: Effects,
    plan: &'a Plan<'a>,
    pc: usize,
}

impl Step<'_> {
    fn read(&mut self, n: usize) -> Result<Val> {
        if n == 31 {
            return Ok(Zero);
        }
        if !allowed(n) {
            return Err(format!("preserved register {}", names(1 << n)[0]));
        }
        self.effects.reads |= 1 << n;
        let v = match n {
            0..=17 => self.state.g[n],
            FLAGS if self.state.flags.is_some() => Data,
            V..=63 if self.state.vector & (1 << (n - V)) != 0 => Data,
            _ => Unset,
        };
        if v == Unset {
            return Err(format!("undefined or inconsistent {}", names(1 << n)[0]));
        }
        Ok(v)
    }
    fn data(&mut self, n: usize) -> Result<Val> {
        let v = self.read(n)?;
        if !v.scalar() {
            return Err(format!("expected data in {}", names(1 << n)[0]));
        }
        Ok(v)
    }
    fn write(&mut self, n: usize, v: Val) -> Result<()> {
        if n == 31 {
            return Err("unexpected write to register 31".into());
        }
        if !allowed(n) || self.plan.clobber & (1 << n) == 0 {
            return Err(format!("undeclared clobber {}", names(1 << n)[0]));
        }
        self.effects.writes |= 1 << n;
        match n {
            FLAGS => self.state.flags = Some(Test::Other),
            V.. => self.state.vector |= 1 << (n - V),
            _ => {
                for item in &mut self.state.g {
                    if matches!(*item,Clz(r,_) if r==n) {
                        *item = Data
                    }
                }
                if matches!(self.state.flags,Some(Test::Compare(r,_)|Test::Upper(r,_)) if r==n) {
                    self.state.flags = Some(Test::Other)
                }
                self.state.g[n] = if matches!(v,Clz(r,_) if r==n) {
                    Data
                } else {
                    v
                };
            }
        }
        Ok(())
    }
    fn memory(&mut self, m: Mem) -> Result<()> {
        let base = self.read(m.base)?;
        if let Some(i) = m.index {
            self.data(i)?;
        }
        let root = match base {
            View(root, write) => {
                if !m.load && !write {
                    return Err(format!(
                        "store via x{} through read-only root x{root}",
                        m.base
                    ));
                }
                root
            }
            Out(bytes)
                if !m.load
                    && !m.writeback
                    && m.offset == 0
                    && m.index.is_none()
                    && m.b.is_none()
                    && bytes == m.bytes
                    && !self.state.stored =>
            {
                self.state.stored = true;
                m.base
            }
            _ => return Err("expected view or one exact-width result store".into()),
        };
        self.effects.access = Some(Access {
            root,
            base: m.base,
            index: m.index,
            scale: m.scale,
            uxtw: m.uxtw,
            offset: m.offset,
            post: m.writeback,
            store: !m.load,
            bytes: m.bytes * (1 + u32::from(m.b.is_some())),
        });
        for reg in std::iter::once(m.a).chain(m.b) {
            if m.load {
                self.write(reg, Data)?
            } else {
                self.data(reg)?;
            }
        }
        if m.writeback {
            self.write(m.base, base)?
        }
        Ok(())
    }

    fn arith(&mut self, op: Op) -> Result<()> {
        let Op::Arith {
            dst,
            lhs,
            rhs,
            sub,
            flags,
            wide,
        } = op
        else {
            unreachable!()
        };
        let left = self.read(lhs)?;
        let right = match rhs {
            Arg::Imm(_) => Data,
            Arg::Reg(n, _) | Arg::Extended(n) | Arg::Other(n) => self.read(n)?,
        };
        let val = match (left, right, rhs) {
            (Pc(adr, base), Clz(src, clz), Arg::Reg(_, shift))
                if wide && !sub && !flags && shift <= 12 =>
            {
                let (lo, hi) = self.state.g[src].bounds();
                Table {
                    adr,
                    clz,
                    lo,
                    hi,
                    add: self.pc,
                    base,
                    shift,
                }
            }
            (Pc(..), _, _) => {
                return Err("unresolved dispatch arithmetic, expected a live CLZ index".into());
            }
            (View(a, _), View(b, _), Arg::Reg(_, 0)) if wide && sub && a == b => Data,
            (View(..), v, _) if wide && v.scalar() => left,
            (v, u, _) if v.scalar() && u.scalar() => Data,
            _ => return Err("incompatible address arithmetic".into()),
        };
        if flags {
            self.write(FLAGS, Data)?;
            if dst == 31
                && !wide
                && sub
                && let Arg::Imm(k) = rhs
            {
                self.state.flags = Some(Test::Compare(lhs, k));
            }
        }
        if dst != 31 {
            self.write(dst, val)?
        }
        Ok(())
    }

    // At the raw ABI, data in xN above a u32 argument is unspecified.
    // Propagate this through closed low-word operations. An address,
    // right shift, flag result, 64-bit output or branch may observe it.
    fn upper(&mut self, op: Op, word: u32) -> Result<()> {
        let touches = self.state.dirty & self.effects.reads as u32;
        let written = self.effects.writes as u32;
        self.state.dirty &= !written;
        if touches == 0 {
            return Ok(());
        }
        let observes = match op {
            Op::Copy(_, _, false)
            | Op::Select(_, _, _, false, _)
            | Op::Clz(..)
            | Op::Ccmp(..)
            | Op::Arith { wide: false, .. } => false,
            Op::Mem(m) => {
                (!m.uxtw && m.index.is_some_and(|i| touches & (1 << i) != 0))
                    || (!m.load
                        && m.bytes == 8
                        && std::iter::once(m.a)
                            .chain(m.b)
                            .any(|r| touches & (1 << r) != 0))
            }
            Op::Either(..) => word >> 31 != 0,
            Op::Arith {
                lhs, rhs, flags, ..
            } => {
                if matches!(rhs, Arg::Extended(_)) && touches & (1 << lhs) == 0 {
                    return Ok(());
                }
                if flags
                    || matches!(rhs, Arg::Other(_))
                    || matches!(self.state.g[lhs], View(..))
                    || (0..18)
                        .any(|r| written & (1 << r) != 0 && matches!(self.state.g[r], View(..)))
                {
                    true
                } else {
                    self.state.dirty |= written;
                    false
                }
            }
            Op::Copy(..) | Op::Select(..) => {
                self.state.dirty |= written;
                false
            }
            Op::Data(d, _, _) if d >= V => {
                matches!(word & 0xfffffc00, 0x4e080c00 | 0x4e081c00 | 0x4e181c00)
            }
            Op::Data(..) if word >> 31 == 0 => false,
            Op::Data(..) if word & 0x7f800000 == 0x72800000 || word & 0x1fc00000 == 0x0a000000 => {
                self.state.dirty |= written;
                false
            }
            _ => true,
        };
        if observes {
            return Err(format!(
                "unspecified upper bits of {:?}",
                names(touches as u128)
            ));
        }
        Ok(())
    }

    fn step(&mut self, op: Op) -> Result<()> {
        let next = self.pc + 1;
        match op {
            Op::Nop => (),
            Op::Mov(d, v) => self.write(
                d,
                if v == 0 {
                    Zero
                } else {
                    Range(v as u32, v as u32)
                },
            )?,
            Op::Copy(d, a, wide) => {
                let x = self.read(a)?;
                if !x.scalar() && !matches!((wide, x), (true, View(..))) {
                    return Err("cannot copy address as data".into());
                }
                self.write(
                    d,
                    if matches!(x, Clz(..)) && d != a {
                        Data
                    } else {
                        x
                    },
                )?
            }
            Op::Data(d, a, b) => {
                self.data(a)?;
                if let Some(b) = b {
                    self.data(b)?;
                }
                self.write(d, Data)?
            }
            Op::Clz(d, a) => {
                self.data(a)?;
                self.write(d, if a == 31 { Data } else { Clz(a, self.pc) })?;
            }
            Op::Adr(d, addr) => self.write(d, Pc(self.pc, addr))?,
            Op::Arith { .. } => self.arith(op)?,
            Op::Mem(m) => self.memory(m)?,
            Op::Ccmp(a, b, cond, fallback) => {
                self.data(FLAGS)?;
                self.data(a)?;
                self.data(b)?;
                let before = self.state.flags;
                self.write(FLAGS, Data)?;
                // LS after CCMP implies both comparisons succeeded
                // when the fallback has C set and Z clear.
                if cond == 9
                    && fallback & 6 == 2
                    && a != 31
                    && b != 31
                    && let Some(Test::Compare(r, k)) = before
                    && b == r
                {
                    self.state.flags = Some(Test::Upper(a, k))
                }
            }
            Op::Select(d, a, b, wide, plain) => {
                self.data(FLAGS)?;
                let l = self.read(a)?;
                let r = self.read(b)?;
                let v = if l.scalar() && r.scalar() {
                    if plain { l.join(r) } else { Data }
                } else if wide && plain && l == r && matches!(l, View(..)) {
                    l
                } else {
                    return Err("incompatible select operands".into());
                };
                self.write(d, v)?
            }
            Op::Either(to, reg, _) => {
                self.data(reg.unwrap_or(FLAGS))?;
                self.effects.edges.push(to)
            }
            Op::Jump(to) => {
                self.effects.edges.push(to);
                return Ok(());
            }
            Op::Dispatch(reg) => {
                let Table {
                    adr,
                    clz,
                    lo,
                    hi,
                    add,
                    base,
                    shift,
                } = self.read(reg)?
                else {
                    return Err("unresolved dispatch address".into());
                };
                let (min, max) = (hi.leading_zeros(), lo.leading_zeros());
                for k in min..=max {
                    let addr = base + (i64::from(k) << shift);
                    if addr < 0 || addr % 4 != 0 {
                        return Err("dispatch leaves procedure or misses alignment".into());
                    }
                    self.effects.edges.push(addr as usize / 4);
                }
                if self
                    .effects
                    .edges
                    .iter()
                    .any(|t| !self.plan.rows[self.pc].targets.contains(t))
                {
                    return Err(format!(
                        "dispatch range {min}..={max} reaches words {:?}, differs from declared targets",
                        self.effects.edges
                    ));
                }
                self.effects.dispatch = Some(Dispatch {
                    clz,
                    lo,
                    hi,
                    adr,
                    add,
                    min,
                    max,
                });
                return Ok(());
            }
            Op::Ret => {
                self.effects.reads |= 1 << 30;
                if self.read(0)? != Zero || !self.state.stored {
                    return Err("return needs full zero status and exactly one result write".into());
                }
                return Ok(());
            }
        }
        self.effects.edges.push(next);
        Ok(())
    }
}

pub(super) fn analyze(plan: &Plan, m: &IrModule, words: &[u32]) -> Result<Vec<Effects>> {
    let n = words.len();
    let mut states = vec![None; n];
    states[0] = Some(State::initial(m, plan.name())?);
    let mut queue = VecDeque::from([0]);
    let mut report: Vec<_> = (0..n).map(|_| Effects::default()).collect();
    let mut steps = 0;
    while let Some(pc) = queue.pop_front() {
        steps += 1;
        if steps > n * 128 {
            return Err("entry analysis did not converge".into());
        }
        let mut s = Step {
            state: states[pc].unwrap(),
            effects: Effects::default(),
            plan,
            pc,
        };
        let error = |e: String| format!("machine line {} (word {pc}): {e}", plan.rows[pc].line);
        let op = decode(pc, words[pc]).map_err(error)?;
        s.step(op).map_err(error)?;
        s.upper(op, words[pc]).map_err(error)?;
        for (i, &to) in s.effects.edges.iter().enumerate() {
            if to >= n {
                return Err(error("entry falls through or branches outside".into()));
            }
            let mut next = s.state;
            if let Op::Either(_, None, cond) = op {
                next.refine(cond ^ (i as u32))
            }
            let changed = match &mut states[to] {
                None => {
                    states[to] = Some(next);
                    true
                }
                Some(prev) => prev.join(&next).map_err(error)?,
            };
            if changed {
                queue.push_back(to)
            }
        }
        report[pc] = s.effects;
    }
    for (pc, state) in states.iter().enumerate() {
        if report[pc].dispatch.is_some() && report[pc].edges != plan.rows[pc].targets {
            return Err(format!(
                "machine line {}: surplus dispatch targets",
                plan.rows[pc].line
            ));
        }
        if state.is_none() && !plan.body.padding.contains(&pc) {
            return Err(format!(
                "machine line {}: unreachable instruction",
                plan.rows[pc].line
            ));
        }
    }
    if !words.contains(&0xd65f03c0) {
        return Err("no return".into());
    }
    let used = report.iter().fold(0, |bits, e| bits | e.writes);
    if used != plan.clobber {
        return Err(format!("unused clobbers {:?}", names(plan.clobber & !used)));
    }
    Ok(report)
}
