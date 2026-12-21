//! @ref LLP 0049.019.003#obligations — a must analysis over decoded
//! definitions. Roots are permissions, never evidence of address bounds.
use super::{
    Access, Effects, FLAGS, Index, IrModule, Plan, Result, Transfer, V,
    address::Facts,
    allowed,
    decode::{Arg, Mem, Op, decode},
    names,
    registers::{Convention, Slots},
};
use laser_ir::{ScalarTy, Ty};
use laser_syntax::ParamMode;
use std::collections::VecDeque;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
struct Root {
    bytes: u32,
    writable: bool,
}

impl Root {
    fn quoted(self) -> bool {
        self.bytes == 4
    }

    // The original u32 ABI permits interleaved result and view
    // accesses. Extending quotation need not extend this policy.
    fn after_publication(self) -> bool {
        self.bytes == 4
    }

    fn permits(self, lane: u32) -> bool {
        match self.bytes {
            1 => lane == 1,
            4 => matches!(lane, 4 | 8 | 16),
            8 => matches!(lane, 8 | 16),
            _ => false,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Val {
    Unset,
    Data,
    Zero,
    Range(u32, u32),
    Clz(usize, usize),
    View(usize, Root),
    // Unprojected address bits are neither scalars nor view roots.
    AlignmentBits,
    // A projected low field may steer iteration counts, but it
    // cannot be published as data or become an address.
    Residue,
    Rounded(usize, Root, u32),
    Out(u32),
    Bounded(Index),
    Code(usize),
    Symbolic, // address pending a path-sensitive scalar replay
}
use Val::*;
impl Val {
    fn scalar(self) -> bool {
        matches!(self, Data | Range(..) | Clz(..) | Bounded(_) | Zero)
    }
    fn bounds(self) -> (u32, u32) {
        match self {
            Range(a, b) => (a, b),
            Bounded(index) => index.bounds(),
            Zero => (0, 0),
            _ => (0, u32::MAX),
        }
    }
    fn join(self, other: Self) -> Self {
        if self == other {
            self
        } else if (self == Residue && other.scalar()) || (other == Residue && self.scalar()) {
            Residue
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
    Alignment,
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
// @ref LLP 0049.019.004#carry-a-prefix-through-an-edit — companion
// sources obey the same public signature and physical slot bound.
pub fn check_source_abi(m: &IrModule, name: &str) -> Result<()> {
    let state = State::initial(m, name, None)?;
    // The portable entry quotation still has word-addressed views.
    if state
        .g
        .iter()
        .any(|v| matches!(v, View(_, root) if !root.quoted()))
    {
        return Err("unsupported portable parameter".into());
    }
    Ok(())
}

impl State {
    fn initial(m: &IrModule, name: &str, convention: Option<&Convention>) -> Result<Self> {
        let f = m
            .functions
            .iter()
            .find(|f| f.name == name)
            .ok_or_else(|| format!("missing specification {name}"))?;
        // @ref LLP 0049.017.014#register-returns — only public slot
        // assignment needs an exported specification. A portable export
        // may also have a separately inspected private implementation.
        if (convention.is_none() && (!f.is_pub || !f.export_abi))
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
            if convention.is_some() {
                return Err("expected plain fn, no_gc, certify no_alloc".into());
            }
            return Err("expected plain @export_abi pub fn, no_gc, certify no_alloc".into());
        }
        let mut g = [Unset; 18];
        let mut dirty = 0;
        let mut slots = Slots {
            convention,
            count: 0,
        };
        for id in &f.params {
            let arg = &f.locals[id.0 as usize];
            match (arg.ty, arg.mode) {
                (Ty::Scalar(ScalarTy::U64), ParamMode::In) => g[slots.next(true)?] = Data,
                (Ty::Scalar(ScalarTy::U32), ParamMode::In) => {
                    let i = slots.next(false)?;
                    g[i] = Data;
                    dirty |= 1 << i;
                }
                // @ref LLP 0049.017.010.001#byte-inputs-and-register-schedules
                (Ty::Slice { elem, writable }, mode) => {
                    let bytes = match (elem, writable, mode) {
                        (ScalarTy::U8, false, ParamMode::In) => 1,
                        (ScalarTy::U32, false, ParamMode::In)
                        | (ScalarTy::U32, true, ParamMode::InOut) => 4,
                        (ScalarTy::U64, false, ParamMode::In) => 8,
                        _ => return Err("expected read-only u8/u64 or u32 views".into()),
                    };
                    let root = slots.next(true)?;
                    g[root] = View(root, Root { bytes, writable });
                    let i = slots.next(false)?;
                    g[i] = Data;
                    dirty |= 1 << i;
                }
                _ => {
                    return Err("expected u32, u64 or u32 views, or immutable u8/u64 inputs".into());
                }
            }
        }
        let bytes = match f.ret_ty {
            Ty::Scalar(ScalarTy::U32) => 4,
            Ty::Scalar(ScalarTy::U64) => 8,
            _ => return Err("entry must return u32 or u64".into()),
        };
        if let Some(i) = slots.output(bytes == 8)? {
            g[i] = Out(bytes);
        }
        Ok(Self {
            g,
            vector: 0,
            dirty,
            flags: None,
            stored: false,
        })
    }

    fn join(&mut self, other: &Self, facts: &mut Facts) -> Result<bool> {
        if self.stored != other.stored {
            return Err("inconsistent result write at join".into());
        }
        let old = *self;
        for (x, y) in self.g.iter_mut().zip(other.g) {
            *x = match (*x, y) {
                (Code(a), Code(b)) => Code(facts.union(a, b)?),
                _ => x.join(y),
            }
        }
        self.vector &= other.vector;
        self.dirty |= other.dirty;
        if self.flags != other.flags {
            self.flags = match (self.flags, other.flags) {
                (Some(Test::Alignment), Some(_)) | (Some(_), Some(Test::Alignment)) => {
                    Some(Test::Alignment)
                }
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
    facts: &'a mut Facts,
    symbolic: bool,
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
            FLAGS if self.state.flags == Some(Test::Alignment) => Residue,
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
            FLAGS if v == Residue => self.state.flags = Some(Test::Alignment),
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
            View(root, kind) | Rounded(root, kind, _) => {
                if self.state.stored && !kind.after_publication() {
                    return Err(format!("{}-byte read after result publication", kind.bytes));
                }
                // @ref LLP 0049.017.014#chunk-contracts — compare lane
                // widths before a pair doubles the reported access size.
                if !kind.permits(m.bytes) {
                    return Err(format!("access width disagrees with view at x{root}"));
                }
                if !m.load && !kind.writable {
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
            alignment_slack: if let Rounded(_, _, slack) = base {
                slack
            } else {
                0
            },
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
        // Even when discarding the destination, flags could expose an
        // absolute address via a later select or conditional branch.
        if flags && (matches!(left, View(..)) || matches!(right, View(..))) {
            return Err("flags from view arithmetic".into());
        }
        let val = match (left, right, rhs) {
            (Symbolic, v, Arg::Reg(..)) if wide && !sub && !flags && v.scalar() => Symbolic,
            (Code(id), v, Arg::Reg(_, shift)) if wide && !sub && !flags => {
                let index = match v {
                    Clz(source, pc) => {
                        let (lo, hi) = self.state.g[source].bounds();
                        Index::Zeros { pc, source, lo, hi }
                    }
                    Bounded(index) => index,
                    _ => return Err("unresolved dispatch index".into()),
                };
                Code(
                    self.facts
                        .extend(id, Transfer::Add(self.pc, index, shift))?,
                )
            }
            (Code(_), _, _) => return Err("unsupported dispatch arithmetic".into()),
            (View(a, _), View(b, _), Arg::Reg(_, 0)) if wide && sub && a == b => Data,
            (View(..), v, _) if wide && v.scalar() => left,
            (Residue, v, _) | (v, Residue, _) if !wide && (v.scalar() || v == Residue) => Residue,
            (v, u, _) if v.scalar() && u.scalar() => Data,
            _ => return Err("incompatible address arithmetic".into()),
        };
        if flags {
            self.write(FLAGS, val)?;
            if val != Residue
                && dst == 31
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
            // UMADDL consumes both multiplicands at W width. Its
            // accumulator observes all bits even when it aliases a factor.
            Op::Umaddl(_, _, _, acc) => touches & (1 << acc) != 0,
            Op::Ret => self.plan.convention.as_ref().is_none_or(|c| c.result.wide),
            Op::Copy(_, _, false)
            | Op::Select(_, _, _, false, _)
            | Op::And(..)
            | Op::Field(..)
            | Op::Difference(..)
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
            Op::Mask { wide, bits, .. } => wide && bits > u32::MAX as u64,
            Op::Data(d, _, _) if d >= V => {
                matches!(
                    word & 0xfffffc00,
                    0x4e080c00 | 0x4e081c00 | 0x4e181c00 | 0x9e670000
                )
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

    fn step(&mut self, op: Op, word: u32) -> Result<()> {
        let next = self.pc + 1;
        match op {
            Op::Nop => (),
            Op::Mov(d, v) => self.write(
                d,
                if v == 0 {
                    Zero
                } else if word & 0x7f800000 == 0x52800000 && v <= u64::from(u32::MAX) {
                    Bounded(Index::Literal {
                        pc: self.pc,
                        value: v as u32,
                    })
                } else {
                    Range(v as u32, v as u32)
                },
            )?,
            Op::Copy(d, a, wide) => {
                let x = self.read(a)?;
                let v = match x {
                    Code(id) if wide => Code(self.facts.extend(id, Transfer::Move(self.pc))?),
                    View(..) | Symbolic if wide => x,
                    Clz(..) | Bounded(_) if d != a => Data,
                    _ if x.scalar() => x,
                    _ => return Err("cannot copy address as data".into()),
                };
                self.write(d, v)?
            }
            Op::And(d, a, b) => {
                let (l, r) = (self.data(a)?, self.data(b)?);
                let mut result = Data;
                for (v, source, left) in [(l, b, true), (r, a, false)] {
                    if let Bounded(Index::Literal {
                        pc: literal,
                        value: mask,
                    }) = v
                    {
                        result = Bounded(Index::Mask {
                            pc: self.pc,
                            source,
                            literal,
                            mask,
                            left,
                        });
                        break;
                    }
                }
                self.write(d, result)?
            }
            // @ref LLP 0049.017.013.015#physical-control
            Op::Lanes(d, inputs) => {
                for r in inputs.into_iter().flatten() {
                    self.data(r)?;
                }
                self.write(d, Data)?
            }
            Op::Difference(d, a, b) => {
                let v = match (self.read(a)?, self.read(b)?) {
                    (Zero | View(..), View(..)) | (View(..), Zero) => AlignmentBits,
                    (l, r) if l.scalar() && r.scalar() => Data,
                    _ => return Err("invalid operands for word difference".into()),
                };
                self.write(d, v)?
            }
            Op::Field(d, a, start, end) => {
                let v = match self.read(a)? {
                    AlignmentBits | View(..) if start <= end && end < 12 => Residue,
                    v if v.scalar() => Data,
                    _ => return Err("expected word or low address field".into()),
                };
                self.write(d, v)?
            }
            Op::Mask {
                dst,
                src,
                bits,
                wide,
            } => {
                let v = match self.read(src)? {
                    AlignmentBits | View(..) if bits < 4096 => Residue,
                    // A full-width mask clearing only low bits preserves
                    // the originating view. Bounds remain unproved.
                    View(root, kind)
                        if wide
                            && dst.is_some()
                            && !bits < 4096
                            && (!bits + 1).is_power_of_two() =>
                    {
                        Rounded(root, kind, !bits as u32)
                    }
                    v if v.scalar() => Data,
                    _ => return Err("expected scalar, alignment test or alignment down".into()),
                };
                self.write(dst.unwrap_or(FLAGS), v)?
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
            Op::Adr(d, _) if self.symbolic => self.write(d, Symbolic)?,
            Op::Adr(d, addr) => {
                let id = self.facts.initial(self.pc, addr)?;
                self.write(d, Code(id))?
            }
            Op::Arith { .. } => self.arith(op)?,
            Op::Mem(m) => self.memory(m)?,
            Op::Umaddl(d, a, b, acc) => {
                self.data(a)?;
                self.data(b)?;
                self.data(acc)?;
                self.write(d, Data)?
            }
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
                let v = if wide
                    && plain
                    && let (Code(a), Code(b)) = (l, r)
                {
                    let x = self.facts.extend(a, Transfer::Choose(self.pc, true))?;
                    let y = self.facts.extend(b, Transfer::Choose(self.pc, false))?;
                    Code(self.facts.union(x, y)?)
                } else if l.scalar() && r.scalar() {
                    match l.join(r) {
                        Clz(..) | Bounded(_) => Data,
                        v if plain => v,
                        _ => Data,
                    }
                } else if wide && plain && l == r && matches!(l, View(..) | Symbolic) {
                    l
                } else {
                    return Err("incompatible select operands".into());
                };
                self.write(d, v)?
            }
            Op::Either(to, reg, _) => {
                let value = self.read(reg.unwrap_or(FLAGS))?;
                if !value.scalar() && value != Residue {
                    return Err("branch needs scalar data or a count".into());
                }
                self.effects.edges.push(to)
            }
            Op::Jump(to) => {
                self.effects.edges.push(to);
                return Ok(());
            }
            Op::Dispatch(reg) => {
                let address = self.read(reg)?;
                if address == Symbolic {
                    self.effects.needs_scalar_proof = true;
                    self.effects.edges = self.plan.rows[self.pc].targets.clone();
                    return Ok(());
                }
                let Code(id) = address else {
                    return Err("unresolved dispatch address".into());
                };
                let evidence = self.facts.get(id);
                self.effects.edges = evidence.destinations()?;
                let declared = &self.plan.rows[self.pc].targets;
                if self
                    .effects
                    .edges
                    .iter()
                    .any(|t| declared.binary_search(t).is_err())
                {
                    return Err(format!(
                        "dispatch reaches words {:?}, differs from declared targets",
                        self.effects.edges
                    ));
                }
                self.effects.dispatch = Some(evidence.clone());
                return Ok(());
            }
            Op::Ret => {
                self.effects.reads |= 1 << 30;
                if let Some(c) = &self.plan.convention {
                    self.data(c.result.n)?;
                } else if self.read(0)? != Zero || !self.state.stored {
                    return Err("return needs full zero status and exactly one result write".into());
                }
                return Ok(());
            }
        }
        self.effects.edges.push(next);
        Ok(())
    }
}

pub(super) fn analyze(
    plan: &Plan,
    m: &IrModule,
    words: &[u32],
    symbolic: bool,
) -> Result<Vec<Effects>> {
    let n = words.len();
    let mut states = vec![None; n];
    states[0] = Some(State::initial(m, plan.name(), plan.convention.as_ref())?);
    let mut queue = VecDeque::from([0]);
    let mut report: Vec<_> = (0..n).map(|_| Effects::default()).collect();
    let mut steps = 0;
    let mut facts = Facts::default();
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
            facts: &mut facts,
            symbolic,
        };
        let raw = &plan.body.rows[pc];
        let error = |e: String| raw.error(&format!("word {pc}: {e}"));
        // @ref LLP 0049.019.005#flags-and-stopping-rules — invalidate
        // incoming flags before any step. At a common exit, the innermost
        // contract runs first. A clobber cannot restore old caller facts.
        if raw.calls.iter().any(|site| site.entering()) {
            s.state.flags = None;
        }
        let op = decode(pc, words[pc]).map_err(error)?;
        // @ref LLP 0050.001.008#checking-both-choices — even a jump
        // to the very next instruction is a transfer, not fallthrough.
        if raw.layout_arm {
            match op {
                Op::Nop
                | Op::Mov(..)
                | Op::Copy(..)
                | Op::Arith { .. }
                | Op::Ccmp(..)
                | Op::Select(..)
                | Op::Clz(..)
                | Op::And(..)
                | Op::Data(..)
                | Op::Mask { .. }
                | Op::Field(..)
                | Op::Difference(..)
                | Op::Umaddl(..)
                | Op::Lanes(..)
                | Op::Mem(..) => (),
                Op::Ret | Op::Jump(..) | Op::Either(..) | Op::Dispatch(..) | Op::Adr(..) => {
                    return Err(error("expected ordinary instruction in layout arm".into()));
                }
            }
        }
        raw.check_exit(
            &plan.body.labels,
            match op {
                Op::Either(to, ..) => Some((to, true)),
                Op::Jump(to) => Some((to, false)),
                _ => None,
            },
            words[pc],
        )?;
        s.step(op, words[pc]).map_err(error)?;
        s.upper(op, words[pc]).map_err(error)?;
        for (i, &to) in s.effects.edges.iter().enumerate() {
            if to >= n {
                return Err(error("entry falls through or branches outside".into()));
            }
            let mut next = s.state;
            if let Op::Either(_, None, cond) = op {
                next.refine(cond ^ (i as u32))
            }
            // @ref LLP 0049.017.010.002#passing-exits-to-machine-helpers
            // The first edge is taken. It unwinds all nested contracts.
            // Apply the branch fact before forgetting clobbered flags.
            let escape = i == 0 && raw.direct.exit.is_some();
            for site in &raw.calls {
                if site.kills(escape) {
                    next.flags = None;
                }
                if site.exports(escape) && next.flags.is_none() {
                    return Err(error(site.error("missing exported nzcv")));
                }
            }
            let changed = match &mut states[to] {
                None => {
                    states[to] = Some(next);
                    true
                }
                Some(prev) => prev.join(&next, s.facts).map_err(error)?,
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
