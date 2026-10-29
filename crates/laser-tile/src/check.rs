//! Exact, fail-closed checks on the final program. See ../CHECKER.md.
use crate::check_affine::{Affine, Checked, Region};
use crate::collective::{self, CollectiveOperation, Participants};
use crate::lowered::*;
use crate::{Access, Diagnostic, ElementType, Result};
use std::collections::BTreeMap;

#[path = "check_clipped.rs"]
mod clipped;

#[derive(Clone, Copy, Debug)]
pub struct CheckLimits {
    /// Includes expression evaluation, iteration, footprint cells, and alias
    /// comparisons, including abandoned attempts before symbolic splits.
    pub max_work: usize,
    pub max_regions: usize,
}
impl Default for CheckLimits {
    fn default() -> Self {
        Self {
            max_work: 20_000_000,
            max_regions: 4096,
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct CheckReport {
    pub work: usize,
    pub regions: usize,
    pub enumerated_threadgroups: bool,
}

pub(super) enum Failure {
    Reject(Diagnostic),
    Split(usize),
}
impl Failure {
    pub fn at(self, site: &str) -> Self {
        match self {
            Self::Reject(d) => {
                Self::Reject(Diagnostic::new(d.code, format!("{site}: {}", d.message)))
            }
            x => x,
        }
    }
}
impl From<Diagnostic> for Failure {
    fn from(d: Diagnostic) -> Self {
        Self::Reject(d)
    }
}
pub(super) fn error(code: &'static str, message: impl Into<String>) -> Failure {
    Failure::Reject(Diagnostic::new(code, message))
}
pub(super) struct Work {
    used: usize,
    limit: usize,
}
impl Work {
    #[cfg(test)]
    pub fn for_test(limit: usize) -> Self {
        Self { used: 0, limit }
    }
    pub fn tick(&mut self, amount: usize) -> Checked<()> {
        self.used = self
            .used
            .checked_add(amount)
            .ok_or_else(|| error("E_CHECK_LIMIT", "work counter overflow"))?;
        if self.used > self.limit {
            Err(error(
                "E_CHECK_LIMIT",
                format!(
                    "exact checker work cap {} reached; kernel rejected",
                    self.limit
                ),
            ))
        } else {
            Ok(())
        }
    }
}

// @ref LLP 0010#573-the-path — checking the final scheduled representation is
// mandatory; neither a successful earlier check nor ownership metadata is a receipt.
pub fn check(program: &ThreadgroupProgram) -> Result<CheckReport> {
    check_with_limits(program, CheckLimits::default())
}
pub fn check_with_limits(program: &ThreadgroupProgram, limits: CheckLimits) -> Result<CheckReport> {
    let result = run_check(program, limits);
    result.map_err(|e| match e {
        Failure::Reject(d) => d,
        Failure::Split(_) => Diagnostic::new("E_CHECK_PATTERN", "unresolved symbolic expression"),
    })
}

fn run_check(program: &ThreadgroupProgram, limits: CheckLimits) -> Checked<CheckReport> {
    let mut work = Work {
        used: 0,
        limit: limits.max_work,
    };
    let domain = crate::check_pattern::validate(program, &mut work)?;
    let enumerate = program
        .device_buffers
        .iter()
        .any(|b| b.access == Access::Write && b.output_tile.is_none());
    let mut queue = Vec::new();
    if enumerate {
        let groups = (program.grid[0] as u128) * (program.grid[1] as u128);
        if groups > limits.max_regions as u128 {
            return Err(error(
                "E_CHECK_LIMIT",
                format!(
                    "{groups} threadgroups exceed enumeration cap {}; supply checked output ownership or reduce the grid",
                    limits.max_regions
                ),
            ));
        }
        for x in 0..program.grid[0] as i64 {
            for y in 0..program.grid[1] as i64 {
                queue.push([[x, x], [y, y]]);
            }
        }
    } else {
        queue.push(domain);
    }
    let mut regions = 0;
    let mut concrete_writes = Log::default();
    while let Some(region) = queue.pop() {
        if regions + queue.len() + 1 > limits.max_regions {
            return Err(error(
                "E_CHECK_LIMIT",
                format!("symbolic region cap {} reached", limits.max_regions),
            ));
        }
        let mut executor = Executor {
            program,
            region,
            work: &mut work,
            threadgroup: Log::default(),
            device: Log::default(),
            concrete_writes: if enumerate {
                Some(&mut concrete_writes)
            } else {
                None
            },
            epoch: 0,
        };
        let mut lanes = vec![BTreeMap::new(); program.options.threads_per_threadgroup];
        let active = (0..lanes.len()).collect::<Vec<_>>();
        match executor.block(&program.body, &active, &mut lanes, "body") {
            Ok(()) => regions += 1,
            Err(Failure::Split(axis)) => {
                let [lo, hi] = region[axis];
                if lo == hi {
                    return Err(error(
                        "E_CHECK_PATTERN",
                        "cannot split a concrete threadgroup",
                    ));
                }
                let mid = lo + (hi - lo) / 2;
                let (mut left, mut right) = (region, region);
                left[axis][1] = mid;
                right[axis][0] = mid + 1;
                queue.push(right);
                queue.push(left);
            }
            Err(e) => return Err(e),
        }
    }
    Ok(CheckReport {
        work: work.used,
        regions,
        enumerated_threadgroups: enumerate,
    })
}

type Locals = BTreeMap<String, Affine>;

struct Executor<'a> {
    program: &'a ThreadgroupProgram,
    region: Region,
    work: &'a mut Work,
    threadgroup: Log,
    device: Log,
    concrete_writes: Option<&'a mut Log>,
    epoch: usize,
}

impl Executor<'_> {
    fn index(&mut self, e: &Expression, tid: usize, env: &Locals) -> Checked<Affine> {
        self.work.tick(1)?;
        use Expression::*;
        let value = match e {
            Index32(value) => {
                crate::gemv_check::index32(self.index(value, tid, env)?, self.region)?
            }
            Int(n) => Affine::constant(*n),
            Variable(n) => *env.get(n).ok_or_else(|| {
                error(
                    "E_CHECK_PATTERN",
                    format!("'{n}' is not an immutable index"),
                )
            })?,
            Builtin(b) => match b {
                self::Builtin::ProgramId(axis @ (0 | 1)) => Affine::pid(*axis),
                self::Builtin::ThreadIndex => Affine::constant(tid as i64),
                self::Builtin::SimdGroupIndex => Affine::constant((tid / 32) as i64),
                self::Builtin::SimdLaneIndex => Affine::constant((tid % 32) as i64),
                _ => return Err(error("E_CHECK_PATTERN", "invalid program id")),
            },
            Index { op, lhs, rhs } => {
                let a = self.index(lhs, tid, env)?;
                if *op == IndexOp::And && !a.truth(self.region)? {
                    return Ok(Affine::constant(0));
                }
                let b = self.index(rhs, tid, env)?;
                return a.apply(*op, b, self.region);
            }
            Cast {
                to: ScalarType::Index,
                value,
            } => self.index(value, tid, env)?,
            Select { condition, yes, no } => {
                let c = self.index(condition, tid, env)?.truth(self.region)?;
                self.index(if c { yes } else { no }, tid, env)?
            }
            _ => {
                return Err(error(
                    "E_CHECK_PATTERN",
                    "non-index expression used as index or control",
                ));
            }
        };
        value.normalize(self.region)
    }
    fn data(&mut self, e: &Expression, tid: usize, env: &Locals, site: &str) -> Checked<()> {
        self.work.tick(1)?;
        use Expression::*;
        match e {
            Index32(value) => {
                crate::gemv_check::index32(self.index(value, tid, env)?, self.region)?;
            }
            Numeric(n) => {
                crate::gemv_check::alignment(n, self.region, |index| self.index(index, tid, env))?;
                for operand in n.operands() {
                    self.data(&operand, tid, env, site)?;
                }
            }
            Load { buffer, index } => {
                let address = self.index(index, tid, env)?;
                self.access(buffer, address, Access::Read, self.owner(tid), site)?;
            }
            Index { lhs, rhs, .. } | Arithmetic { lhs, rhs, .. } => {
                self.data(lhs, tid, env, site)?;
                self.data(rhs, tid, env, site)?;
            }
            Cast { value, .. } | Convert { value, .. } => self.data(value, tid, env, site)?,
            Select { condition, yes, no } => {
                let c = self.index(condition, tid, env)?.truth(self.region)?;
                self.data(if c { yes } else { no }, tid, env, site)?;
            }
            _ => (),
        }
        Ok(())
    }
    fn owner(&self, tid: usize) -> Owner {
        Owner::Thread {
            tid,
            gid: self
                .concrete_writes
                .as_ref()
                .map(|_| [self.region[0][0], self.region[1][0]]),
        }
    }
    fn access(
        &mut self,
        buffer: &str,
        address: Affine,
        access: Access,
        owner: Owner,
        site: &str,
    ) -> Checked<()> {
        self.work.tick(1)?;
        let address = address.normalize(self.region)?;
        let write = access == Access::Write;
        let witness = Witness {
            owner,
            write,
            site: site.into(),
        };
        let (lo, hi) = address.range(self.region)?;
        if let Some(b) = self
            .program
            .threadgroup_buffers
            .iter()
            .find(|b| b.name == buffer)
        {
            if lo < 0 || hi >= b.len as i128 {
                return Err(error(
                    "E_CHECK_BOUNDS",
                    format!(
                        "{buffer}: index range [{lo}, {hi}] outside [0, {}), thread {owner:?}, grid {:?}",
                        b.len, self.region
                    ),
                ));
            }
            self.threadgroup.insert(
                buffer,
                address,
                witness,
                self.region,
                self.work,
                "E_CHECK_RACE",
                self.epoch,
            )?;
        } else if let Some(b) = self
            .program
            .device_buffers
            .iter()
            .find(|b| b.name == buffer)
        {
            let units = if b.element == ElementType::Q4B32 {
                18
            } else {
                1
            };
            let len = b.shape[0] as i128 * b.shape[1] as i128 * units;
            if lo < 0 || hi >= len {
                return Err(error(
                    "E_CHECK_BOUNDS",
                    format!(
                        "{buffer}: device index range [{lo}, {hi}] outside [0, {len}), grid {:?}",
                        self.region
                    ),
                ));
            }
            if write {
                if let Some(tile) = b.output_tile {
                    self.ownership(buffer, address, b.shape, tile, units)?;
                }
                if let Some(log) = &mut self.concrete_writes {
                    log.insert(
                        buffer,
                        address,
                        witness,
                        self.region,
                        self.work,
                        "E_CHECK_DEVICE_RACE",
                        0,
                    )?;
                } else {
                    self.device.insert(
                        buffer,
                        address,
                        witness,
                        self.region,
                        self.work,
                        "E_CHECK_DEVICE_RACE",
                        0,
                    )?;
                }
            }
        } else {
            return Err(error(
                "E_CHECK_PATTERN",
                format!("unknown buffer '{buffer}'"),
            ));
        }
        Ok(())
    }
    // @ref LLP 0010#574-if-the-tile-compiler-is-built — actual final writes must
    // stay in the pid*tile rectangle of Tile.IR.whole_kernel_exactly_once.
    // That theorem proves IR ownership, not refinement of this lowering.
    fn ownership(
        &mut self,
        buffer: &str,
        address: Affine,
        shape: [usize; 2],
        tile: [usize; 2],
        units: i128,
    ) -> Checked<()> {
        let block = address.apply(IndexOp::Div, Affine::constant(units as i64), self.region)?;
        let row = block.apply(IndexOp::Div, Affine::constant(shape[1] as i64), self.region)?;
        let col = block.apply(IndexOp::Rem, Affine::constant(shape[1] as i64), self.region)?;
        for (axis, coordinate) in [row, col].into_iter().enumerate() {
            let local = coordinate.difference(Affine::pid(axis).scale(tile[axis] as i128)?)?;
            let (lo, hi) = local.range(self.region)?;
            if lo < 0 || hi >= tile[axis] as i128 {
                return Err(error(
                    "E_CHECK_OWNERSHIP",
                    format!(
                        "{buffer}: final write escapes output tile on axis {axis}; local range [{lo}, {hi}], tile {tile:?}, grid {:?}",
                        self.region
                    ),
                ));
            }
        }
        Ok(())
    }
    fn collective(
        &mut self,
        op: CollectiveOperation<'_>,
        active: &[usize],
        lanes: &[Locals],
        site: &str,
    ) -> Checked<()> {
        let total = self.program.options.threads_per_threadgroup;
        let mut groups = Vec::new();
        match op.participants {
            Participants::SimdGroup => {
                for first in (0..total).step_by(32) {
                    let participants = (first..(first + 32).min(total))
                        .filter(|t| active.binary_search(t).is_ok())
                        .collect::<Vec<_>>();
                    if participants.is_empty() {
                        continue;
                    }
                    if participants.len() != 32 {
                        return Err(error(
                            "E_CHECK_COLLECTIVE",
                            format!(
                                "SIMD group {} has {} of 32 participants",
                                first / 32,
                                participants.len()
                            ),
                        ));
                    }
                    groups.push(participants);
                }
            }
            Participants::SimdGroupSet { first, count } => {
                let end = first
                    .checked_add(count)
                    .and_then(|n| n.checked_mul(32))
                    .ok_or_else(|| error("E_CHECK_COLLECTIVE", "participant set overflow"))?;
                let start = first
                    .checked_mul(32)
                    .ok_or_else(|| error("E_CHECK_COLLECTIVE", "participant set overflow"))?;
                if count == 0 || end > total || active != (start..end).collect::<Vec<_>>() {
                    return Err(error(
                        "E_CHECK_COLLECTIVE",
                        "collective requires exactly its declared complete SIMD-group set",
                    ));
                }
                groups.push(active.to_vec());
            }
        }
        for participants in groups {
            self.work.tick(1)?;
            let owner = Owner::Collective(self.work.used);
            for f in &op.footprints {
                if let Some(region) = f.clipping {
                    self.clipped_footprint(f, region, &participants, lanes, owner, site)?;
                    continue;
                }
                let storage = self
                    .program
                    .threadgroup_buffers
                    .iter()
                    .find(|b| b.name == f.buffer)
                    .map(|b| b.element)
                    .or_else(|| {
                        self.program
                            .device_buffers
                            .iter()
                            .find(|b| b.name == f.buffer)
                            .map(|b| ScalarType::storage(b.element))
                    });
                if storage != Some(f.element) {
                    return Err(error(
                        "E_CHECK_COLLECTIVE",
                        format!("{}: collective footprint storage type mismatch", f.buffer),
                    ));
                }
                let first = participants[0];
                let offset = self.index(f.offset, first, &lanes[first])?;
                for &tid in &participants[1..] {
                    if self.index(f.offset, tid, &lanes[tid])? != offset {
                        return Err(error(
                            "E_CHECK_COLLECTIVE",
                            "collective participants disagree about footprint offset",
                        ));
                    }
                }
                for r in 0..f.rows {
                    for c in 0..f.columns {
                        let delta = r
                            .checked_mul(f.stride)
                            .and_then(|n| n.checked_add(c))
                            .and_then(|n| i64::try_from(n).ok())
                            .ok_or_else(|| {
                                error("E_CHECK_OVERFLOW", "collective footprint offset overflow")
                            })?;
                        let address = offset.sum(Affine::constant(delta))?;
                        self.access(f.buffer, address, f.access, owner, site)?;
                    }
                }
            }
        }
        Ok(())
    }
    fn block(
        &mut self,
        body: &[Instruction],
        active: &[usize],
        lanes: &mut [Locals],
        path: &str,
    ) -> Checked<()> {
        if active.is_empty() {
            return Ok(());
        }
        let mut declared = Vec::new();
        for (i, stmt) in body.iter().enumerate() {
            self.work.tick(1)?;
            let site = format!("{path}/{i}");
            let result = (|| {
                if let Some(op) = collective::operation(stmt) {
                    return self.collective(op, active, lanes, &site);
                }
                use Instruction::*;
                match stmt {
                    Let {
                        name,
                        ty: ScalarType::Index,
                        value,
                    } => {
                        for &tid in active {
                            let value = self.index(value, tid, &lanes[tid])?;
                            lanes[tid].insert(name.clone(), value);
                        }
                        declared.push(name.clone());
                    }
                    Let { value, .. } | Assign { value, .. } => {
                        for &tid in active {
                            self.data(value, tid, &lanes[tid], &site)?;
                        }
                    }
                    Store {
                        buffer,
                        index,
                        value,
                    } => {
                        for &tid in active {
                            let address = self.index(index, tid, &lanes[tid])?;
                            self.data(value, tid, &lanes[tid], &site)?;
                            self.access(buffer, address, Access::Write, self.owner(tid), &site)?;
                        }
                    }
                    If {
                        condition,
                        then_body,
                        else_body,
                    } => {
                        let (mut yes, mut no) = (Vec::new(), Vec::new());
                        for &tid in active {
                            if self
                                .index(condition, tid, &lanes[tid])?
                                .truth(self.region)?
                            {
                                yes.push(tid);
                            } else {
                                no.push(tid);
                            }
                        }
                        self.block(then_body, &yes, lanes, &format!("{site}/then"))?;
                        self.block(else_body, &no, lanes, &format!("{site}/else"))?;
                    }
                    For {
                        index,
                        start,
                        end,
                        step,
                        body,
                    } => {
                        let tid = active[0];
                        let a = self.index(start, tid, &lanes[tid])?;
                        let b = self.index(end, tid, &lanes[tid])?;
                        let s = self.index(step, tid, &lanes[tid])?;
                        let (Some(mut a), Some(b), Some(s)) =
                            (a.as_constant(), b.as_constant(), s.as_constant())
                        else {
                            let split = [a, b, s]
                                .into_iter()
                                .find(|v| v.as_constant().is_none())
                                .unwrap();
                            return Err(split.split(self.region));
                        };
                        if s <= 0 {
                            return Err(error("E_CHECK_PATTERN", "loop step must be positive"));
                        }
                        while a < b {
                            self.work.tick(active.len())?;
                            for &tid in active {
                                lanes[tid].insert(index.clone(), Affine::constant(a));
                            }
                            self.block(body, active, lanes, &site)?;
                            a = a.checked_add(s).ok_or_else(|| {
                                error("E_CHECK_OVERFLOW", "loop increment overflows i64")
                            })?;
                        }
                        for &tid in active {
                            lanes[tid].remove(index);
                        }
                    }
                    Barrier => {
                        if active.len() != lanes.len() {
                            return Err(error(
                                "E_CHECK_UNIFORMITY",
                                "not every thread reaches the barrier",
                            ));
                        }
                        self.threadgroup = Log::default();
                        self.epoch += 1;
                    }
                    MatrixDeclare { .. } => (),
                    CooperativeMatmul { .. }
                    | Prefill(_)
                    | Layer(_)
                    | Attention(_)
                    | SimdSum { .. }
                    | MatrixLoad { .. }
                    | MatrixStore { .. }
                    | MatrixMultiplyAccumulate { .. } => {
                        unreachable!("collective adapter is exhaustive")
                    }
                }
                Ok(())
            })();
            result.map_err(|e| e.at(&site))?;
        }
        for name in declared {
            for &tid in active {
                lanes[tid].remove(&name);
            }
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Owner {
    Thread { gid: Option<[i64; 2]>, tid: usize },
    Collective(usize),
}
#[derive(Clone)]
struct Witness {
    owner: Owner,
    write: bool,
    site: String,
}
impl Witness {
    fn conflicts(&self, other: &Self) -> bool {
        (self.write || other.write)
            && !(self.owner == other.owner && matches!(self.owner, Owner::Thread { .. }))
    }
}
#[derive(Default)]
struct Cell {
    reads: Vec<Witness>,
    write: Option<Witness>,
}
impl Cell {
    fn conflict(&self, w: &Witness) -> Option<&Witness> {
        self.write
            .iter()
            .chain(self.reads.iter())
            .find(|p| p.conflicts(w))
    }
    fn add(&mut self, w: Witness) {
        // Any scalar writer differs from at least one of two distinct reader
        // owners. A collective writer conflicts with even one reader. Keeping
        // more witnesses cannot change the conflict decision for this address.
        if w.write {
            if self.write.is_none() {
                self.write = Some(w);
            }
        } else if self.reads.len() < 2 && !self.reads.iter().any(|r| r.owner == w.owner) {
            self.reads.push(w);
        }
    }
}
type Coefficients = BTreeMap<[i128; 2], BTreeMap<i128, Cell>>;
#[derive(Default)]
struct Log {
    buffers: BTreeMap<String, Coefficients>,
}
impl Log {
    #[allow(clippy::too_many_arguments)]
    fn insert(
        &mut self,
        buffer: &str,
        address: Affine,
        w: Witness,
        region: Region,
        work: &mut Work,
        code: &'static str,
        epoch: usize,
    ) -> Checked<()> {
        let coefficients = self.buffers.entry(buffer.into()).or_default();
        let reject = |previous: &Witness| {
            error(
                code,
                format!(
                    "{buffer}: conflicting {} by {:?} at {} and {} by {:?} at {}; address {address:?}, barrier interval {epoch}, grid {region:?}",
                    if previous.write { "write" } else { "read" },
                    previous.owner,
                    previous.site,
                    if w.write { "write" } else { "read" },
                    w.owner,
                    w.site
                ),
            )
        };
        for (a, offsets) in coefficients.iter() {
            if *a == address.a {
                if let Some(previous) = offsets.get(&address.c).and_then(|cell| cell.conflict(&w)) {
                    return Err(reject(previous));
                }
            } else {
                for (c, cell) in offsets {
                    work.tick(1)?;
                    if let Some(previous) = cell.conflict(&w)
                        && address
                            .difference(Affine { c: *c, a: *a })?
                            .has_zero(region, work)?
                    {
                        return Err(reject(previous));
                    }
                }
            }
        }
        coefficients
            .entry(address.a)
            .or_default()
            .entry(address.c)
            .or_default()
            .add(w);
        Ok(())
    }
}

#[cfg(test)]
#[path = "check_tests.rs"]
mod tests;
