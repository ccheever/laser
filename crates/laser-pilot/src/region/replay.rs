//! @ref LLP 0046.045#3-execute-the-assumptions — an isolated, bounded
//! experiment. Never export addresses or run the requested native words.
mod interval;
#[cfg(test)]
mod tuples;
use super::isa::{Access, C, Logic, N, Test, V, Width, Z};
use super::trial::Capture;
use super::{Op, Param, Region, Result, Source, Span, SpanCheck};
use crate::{ExecOutcome, PilotState, Val};
use laser_ir::Ty;

pub(super) fn number(s: &str, bytes: usize) -> Result<u64> {
    let n = s
        .parse::<u64>()
        .map_err(|_| format!("expected unsigned decimal, saw {s}"))?;
    if bytes < 8 && n >= 1 << (8 * bytes) {
        return Err(format!("{s} exceeds {} bits", bytes * 8));
    }
    Ok(n)
}
pub(super) fn argument(p: &Param, s: &str) -> Result<(Val, Vec<u8>)> {
    if !p.slice {
        return Ok((Val::Int(number(s, p.bytes)? as i128), vec![]));
    }
    let body = s
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .ok_or_else(|| format!("expected slice {}", p.name))?;
    let mut vals = vec![];
    let mut data = vec![];
    if !body.is_empty() {
        for s in body.split(',') {
            let n = number(s, p.bytes)?;
            vals.push(Val::Int(n as i128));
            data.extend_from_slice(&n.to_le_bytes()[..p.bytes])
        }
    }
    if vals.len() > u32::MAX as usize {
        return Err("K slice too long".into());
    }
    Ok((Val::Slice(vals), data))
}

fn load(bytes: &[u8]) -> u128 {
    let mut b = [0; 16];
    b[..bytes.len()].copy_from_slice(bytes);
    u128::from_le_bytes(b)
}

// Track the actual dynamic load, even when the values in the two lanes
// are equal. An indexed store consumes its trace before writing a byte.
#[derive(Clone, Copy)]
struct Reload {
    pc: usize,
    source: usize,
    byte: usize,
    lane: usize,
    value: u128,
    confirmed: u64,
    add: Option<usize>,
}
struct Machine {
    trace: [Option<Reload>; 16],
    bits: [u128; V + 1],
    // Pointer registers contain byte offsets into one owned argument.
    origin: [Option<usize>; 16],
    data: Vec<Vec<u8>>,
    versions: Vec<u64>,
}
impl Machine {
    fn start(region: &Region, args: &[Val], data: Vec<Vec<u8>>) -> Result<Self> {
        let mut m = Self {
            bits: [0; V + 1],
            trace: [None; 16],
            origin: [None; 16],
            data,
            versions: vec![0; args.len()],
        };
        let scalar = |i: usize| match args[i] {
            Val::Int(n) => n as u128,
            _ => unreachable!(),
        };
        for &(r, src) in &region.bindings {
            m.bits[r] = match src {
                Source::Value(i) => scalar(i),
                Source::Pair(a, b) => scalar(a) | (scalar(b) << 64),
                Source::Address(i, index) => {
                    let offset = index.map_or(0, scalar) * region.params[i].bytes as u128;
                    if offset > m.data[i].len() as u128 {
                        return Err(format!(
                            "entry x{r}: {} offset {offset} beyond {} bytes",
                            region.params[i].name,
                            m.data[i].len()
                        ));
                    }
                    m.origin[r] = Some(i);
                    offset
                }
                Source::Length(i, d) => {
                    (m.data[i].len() / region.params[i].bytes) as u128 / d as u128
                }
                Source::MinLength(mask) => super::members(mask)
                    .map(|i| m.data[i].len() / region.params[i].bytes)
                    .min()
                    .ok_or("empty minlen")? as u128,
                Source::Groups(lo, hi, d) => {
                    let n = scalar(hi)
                        .checked_sub(scalar(lo))
                        .ok_or("reversed group interval")?;
                    if n % d as u128 != 0 {
                        return Err(format!("entry x{r}: incomplete group of {d}"));
                    }
                    n / d as u128
                }
            }
        }
        for &row in &region.rows {
            if m.bits[row.cap] * row.bytes as u128 != m.data[row.arg].len() as u128 {
                return Err(format!("row extent: {}", region.row_premise(row)));
            }
        }
        Ok(m)
    }
    fn write(&mut self, r: usize, n: u128) {
        self.bits[r] = n;
        if r < 16 {
            self.trace[r] = None;
            self.origin[r] = None
        }
    }
    // Re-evaluate an announced relation in concrete bytes. This path
    // intentionally doesn't call the analyzer's transfer or covers().
    fn validate_span(
        &self,
        m: Access,
        span: &Span,
        args: &[Val],
        params: &[Param],
        confirmed: u64,
    ) -> Result<()> {
        let i = self.origin[m.base].ok_or("missing span origin")?;
        let width = params[i].bytes as i128;
        let extent = self.data[i].len() as i128;
        let p = self.bits[m.base] as i128;
        let arg = |j: usize| match args[j] {
            Val::Int(n) => n * width,
            _ => unreachable!(),
        };
        let (lo, hi, valid) = match span.check {
            SpanCheck::Elements {
                arg,
                remaining,
                published,
            } => (
                0,
                extent,
                published & !confirmed == 0
                    && i == arg
                    && p % width == 0
                    && extent - p >= width * i128::from(remaining),
            ),
            SpanCheck::Counted {
                count,
                stride,
                interval,
                positive,
                adjustment,
                other,
            } => {
                let n = if interval.is_some() {
                    self.bits[count] as i128
                } else {
                    self.bits[count] as u32 as i128
                };
                let (lo, hi) = interval.map_or((0, extent), |(a, b)| (arg(a), arg(b)));
                let (front, back) = if interval.is_some() {
                    (p - lo, hi - p)
                } else {
                    (hi - p, p - lo)
                };
                (
                    lo,
                    hi,
                    (!positive || n > 0)
                        && front >= stride as i128 * n + adjustment as i128
                        && back >= other as i128,
                )
            }
            SpanCheck::Indexed {
                index,
                divisor,
                scale,
            } => {
                let n = self.bits[index] as i128;
                (
                    0,
                    extent,
                    n < extent / width / i128::from(divisor) && p == n * i128::from(scale),
                )
            }
        };
        let start = p + i128::from(m.offset());
        let end = start + m.size() as i128;
        let next = p + i128::from(m.delta);
        if !valid
            || lo < 0
            || hi > extent
            || p < lo
            || p > hi
            || start < lo
            || end > hi
            || next < lo
            || next > hi
        {
            return Err(format!(
                "{} v{} failed {} at offset {p}, access {start}..{end}, next {next}, span {lo}..{hi}",
                params[i].name, self.versions[i], span.requires
            ));
        }
        Ok(())
    }
    // Re-read each field of every complete record independently of
    // the range solver. Only immutable inputs can have a publication.
    fn validate_contents(&self, pass: &super::flow::Validation, params: &[Param]) -> Result<()> {
        let view = &params[pass.arg];
        let bytes = &self.data[pass.arg];
        let size = pass.stride * 4;
        if view.edit || view.bytes != 4 || self.versions[pass.arg] != 0 || bytes.len() % size != 0 {
            return Err(format!("invalid immutable extent for {}", pass.view));
        }
        for (row, chunk) in bytes.chunks_exact(size).enumerate() {
            let field = |slot: usize| load(&chunk[4 * slot..4 * slot + 4]) as u32;
            for f in &pass.fields {
                let x = field(f.slot);
                for (unless_max, a) in [(false, f.always), (true, f.unless_max)] {
                    if unless_max && x == u32::MAX {
                        continue;
                    }
                    if x & u32::from(a.zero) != 0 {
                        return Err(format!(
                            "{} record {row} field {} fails bit mask",
                            pass.view, f.slot
                        ));
                    }
                    for (j, &i) in pass.args.iter().enumerate() {
                        let n = self.data[i].len() / params[i].bytes;
                        if (a.below & (1 << j) != 0 && x as usize >= n)
                            || (a.within & (1 << j) != 0 && x as usize > n)
                        {
                            return Err(format!(
                                "{} record {row} field {} violates extent of {}",
                                pass.view, f.slot, params[i].name
                            ));
                        }
                    }
                }
            }
            for &(a, b) in &pass.ordered {
                if field(a) > field(b) {
                    return Err(format!(
                        "{} record {row} fields {a} and {b} out of order",
                        pass.view
                    ));
                }
            }
        }
        Ok(())
    }

    // @ref LLP 0047.001#follow-the-validated-field — validate the
    // concrete connection independently of the symbolic positions.
    fn check_loan(
        &self,
        pc: usize,
        loan: &super::flow::Loan,
        m: Access,
        params: &[Param],
    ) -> Result<()> {
        let r = self.trace[m.base].ok_or("missing reloaded index")?;
        let src = loan.immutable;
        let dst = loan.destination;
        if pc * 4 != loan.access
            || r.source != src
            || params[src].edit
            || self.versions[src] != 0
            || r.pc * 4 != loan.reload
            || r.lane != loan.lane
            || r.byte % (4 * loan.stride) != 0
            || r.confirmed & (1u64 << loan.validation) == 0
            || self.data[src].is_empty()
            || load(&self.data[src][r.byte..r.byte + 4]) != r.value
            || r.add.map(|n| n * 4) != Some(loan.add)
            || self.origin[m.base] != Some(dst)
            || params[dst].bytes != loan.element_bytes
            || self.bits[m.base] != r.value * loan.element_bytes as u128
            || self.bits[m.base] + m.size() as u128 > self.data[dst].len() as u128
        {
            return Err(format!(
                "invalid {} lane {} to {} loan",
                loan.source, loan.lane, loan.target
            ));
        }
        Ok(())
    }

    fn access(
        &mut self,
        pc: usize,
        confirmed: u64,
        m: Access,
        params: &[Param],
        claim: Option<&str>,
    ) -> Result<()> {
        let i = self.origin[m.base].ok_or("address has no live loan")?;
        let p = &params[i];
        if claim != Some(p.name.as_str()) {
            return Err(format!("expected {claim:?}, reached {}", p.name));
        }
        if !m.load && !p.edit {
            return Err(format!("{} is read-only", p.name));
        }
        let old = self.bits[m.base] as i128;
        let offset = old + m.offset() as i128;
        let end = offset + m.size() as i128;
        let next = old + m.delta as i128;
        let extent = self.data[i].len() as i128;
        // Check the entire group and writeback before the first effect.
        if !(0..=extent).contains(&old)
            || offset < 0
            || end > extent
            || !(0..=extent).contains(&next)
        {
            return Err(format!(
                "{} version {} byte range {offset}..{end}, next {next}, extent 0..{extent}",
                p.name, self.versions[i]
            ));
        }
        // @ref LLP 0048.006#proposal — memory order varies the field
        // first for LDn/STn and the lane first for an LD1/ST1 list.
        if let super::isa::Layout::Tuple { fields, lane, .. } = m.layout {
            for (j, r) in m.registers().enumerate() {
                let mut v = if m.load {
                    [0u8; 16]
                } else {
                    self.bits[r].to_le_bytes()
                };
                for (k, part) in v[..m.bytes].chunks_exact_mut(lane).enumerate() {
                    let relative = if fields == 1 {
                        j * m.bytes + k * lane
                    } else {
                        (fields * k + j) * lane
                    };
                    let start = offset as usize + relative;
                    let bytes = &mut self.data[i][start..start + lane];
                    if m.load {
                        part.copy_from_slice(bytes)
                    } else {
                        bytes.copy_from_slice(part)
                    }
                }
                if m.load {
                    self.write(r, u128::from_le_bytes(v));
                }
            }
        } else {
            for (j, r) in m.registers().enumerate() {
                let start = offset as usize + j * m.bytes;
                let bytes = &mut self.data[i][start..start + m.bytes];
                if m.load {
                    let value = load(bytes);
                    self.write(r, value);
                    if r < 16 && m.bytes == 4 && !p.edit {
                        self.trace[r] = Some(Reload {
                            pc,
                            source: i,
                            byte: start,
                            lane: j,
                            value,
                            confirmed,
                            add: None,
                        });
                    }
                } else {
                    bytes.copy_from_slice(&self.bits[r].to_le_bytes()[..m.bytes]);
                }
            }
        }
        if !m.load {
            self.versions[i] += 1
        }
        if m.updates() {
            self.trace[m.base] = None;
            self.bits[m.base] = next as u128
        }
        Ok(())
    }
    fn arithmetic(&mut self, a: u128, b: u128, w: Width, subtract: bool) -> u128 {
        let sign = 1 << (w.bytes() * 8 - 1);
        let b = if subtract { !b & w.mask() } else { b };
        let sum = a + b + subtract as u128;
        self.bits[N] = (sum & sign != 0) as u128;
        self.bits[Z] = (sum & w.mask() == 0) as u128;
        self.bits[C] = (sum > w.mask()) as u128;
        self.bits[V] = ((a ^ sum) & (b ^ sum) & sign != 0) as u128;
        sum & w.mask()
    }

    fn add_offset(&mut self, d: usize, a: usize, scaled: u128, params: &[Param]) -> Result<()> {
        let origin = self.origin[a];
        // Scalar ADD wraps at 64 bits. An address must fit without truncation.
        let value = self.bits[a] + scaled;
        if origin.is_some() && value > Width::X.mask() {
            return Err("address computation would wrap".into());
        }
        if let Some(i) = origin
            && value > self.data[i].len() as u128
        {
            return Err(format!(
                "{} scaled address {value} exceeds {} bytes",
                params[i].name,
                self.data[i].len()
            ));
        }
        self.bits[d] = value & Width::X.mask();
        self.trace[d] = None;
        self.origin[d] = origin;
        Ok(())
    }

    // Edge 0 is taken for an unconditional instruction. A conditional
    // branch uses index 1 for fallthrough even when the targets coincide.
    fn step(
        &mut self,
        pc: usize,
        confirmed: u64,
        op: Op,
        params: &[Param],
        claim: Option<&str>,
    ) -> Result<usize> {
        use Op::*;
        let x = Width::X.mask();
        match op {
            Ret => (),
            Branch(test, _) => {
                let taken = match test {
                    Test::Always => true,
                    Test::Zero(r, w, zero) => (self.bits[r] & w.mask() == 0) == zero,
                    Test::BitZero(r, n, zero) => (self.bits[r] & (1u128 << n) == 0) == zero,
                    Test::Bit(r, value) => (self.bits[r] != 0) == value,
                };
                return Ok((!taken) as usize);
            }
            Memory(m) => self.access(pc, confirmed, m, params, claim)?,
            Move(d, k) => self.write(d, k as u128),
            Lsr(d, a, k) => self.write(d, ((self.bits[a] as u32) >> k) as u128),
            Add(d, a, b, k) => {
                let index = self.trace[b];
                let root = self.origin[a].is_some() && self.bits[a] == 0;
                self.add_offset(d, a, self.bits[b] << k, params)?;
                if let Some(mut r) = index
                    && root
                    && r.add.is_none()
                {
                    r.add = Some(pc);
                    self.trace[d] = Some(r);
                }
            }
            AddImm(d, a, k) => self.add_offset(d, a, k as u128, params)?,
            Lsl(d, a, b) => self.write(d, (self.bits[a] << (self.bits[b] & 63)) & x),
            Lanes(v) => {
                let (d, bits) = v.eval(&self.bits);
                self.write(d, bits)
            }
            Splat(d, byte) => self.write(d, u128::from_le_bytes([byte; 16])),
            Extract(d, a, n) => self.write(d, (self.bits[a] >> (64 * n)) & x),
            Insert(d, a, n) => {
                let shift = 64 * n;
                self.write(
                    d,
                    (self.bits[d] & !(x << shift)) | ((self.bits[a] & x) << shift),
                )
            }
            Sub(d, a, k, flags) => {
                let value = if flags {
                    self.arithmetic(self.bits[a], k as u128, Width::X, true)
                } else {
                    self.bits[a].wrapping_sub(k as u128) & x
                };
                self.write(d, value)
            }
            Cmp(a, b) => {
                self.arithmetic(
                    self.bits[a] & u32::MAX as u128,
                    self.bits[b] & u32::MAX as u128,
                    Width::W,
                    true,
                );
            }
            Cmn(a, k) => {
                self.arithmetic(self.bits[a] & u32::MAX as u128, k as u128, Width::W, false);
            }
            Bits(f, w, d, a, b) => {
                let (a, b) = (self.bits[a], self.bits[b]);
                let v = match f {
                    Logic::Or => a | b,
                    Logic::And => a & b,
                    Logic::Bic => a & !b,
                    Logic::Xor => a ^ b,
                };
                self.write(d, v & w.mask())
            }
        }
        Ok(0)
    }
}

impl Region<'_> {
    /// Compare a complete successful call, including every byte of every
    /// edit. An optional independent expected result follows `=>`.
    #[cfg(test)]
    pub(super) fn replay(&mut self, line: &str, budget: u64) -> Result<bool> {
        self.compare(line, budget, budget)
    }
    pub fn compare(&mut self, line: &str, budget: u64, pilot_budget: u64) -> Result<bool> {
        self.standalone()?;
        self.compare_inner(line, budget, pilot_budget, None)
    }
    pub(super) fn compare_inner(
        &mut self,
        line: &str,
        budget: u64,
        pilot_budget: u64,
        mut capture: Option<&mut Capture>,
    ) -> Result<bool> {
        if !self.report.diagnostics.is_empty() {
            return Err(self.report.diagnostics.join("\n"));
        }
        let (input, oracle) = line
            .split_once("=>")
            .map_or((line, None), |(a, b)| (a, Some(b)));
        let fields = input.split_whitespace().collect::<Vec<_>>();
        if fields.len() != self.params.len() {
            return Err(format!("expected {} arguments", self.params.len()));
        }
        let mut args = vec![];
        let mut data = vec![];
        for (p, s) in self.params.iter().zip(fields) {
            let (arg, bytes) = argument(p, s)?;
            args.push(arg);
            data.push(bytes)
        }
        // @ref LLP 0046.040.002.000#review-revision — validated
        // targets only reach this point via a caller capture. Recheck
        // the exact captured argument order before interpreting a word.
        for fact in &self.function.validated {
            let mut views = Vec::new();
            for id in &fact.inputs {
                let slot = self
                    .function
                    .params
                    .iter()
                    .position(|v| v == id)
                    .ok_or("validator refers to a nonparameter")?;
                views.push(args[slot].clone());
            }
            let mut pilot = PilotState::new(self.module, pilot_budget);
            if pilot.eval_owned(fact.validator, &mut views) != ExecOutcome::Return(Val::Bool(true))
            {
                return Err(format!(
                    "captured inputs failed {}",
                    fact.describe(self.module, self.function)
                ));
            }
        }
        let mut machine = Machine::start(self, &args, data)
            .map_err(|e| format!("outside region entry domain: {e}"))?;
        if let Some(c) = capture.as_deref_mut() {
            for (i, p) in self.params.iter().enumerate() {
                if p.slice {
                    c.input
                        .extend_from_slice(&(machine.data[i].len() as u64).to_le_bytes());
                    c.input.extend_from_slice(&machine.data[i]);
                } else if let Val::Int(n) = args[i] {
                    c.input.extend_from_slice(&(n as u64).to_le_bytes());
                } else {
                    return Err("nonscalar trial argument".into());
                }
            }
        }
        let mut visits = interval::Visits::default();
        let mut pc = 0;
        let mut left = budget;
        // Only an empty immutable view starts with a vacuous witness.
        // Every other claimed validation must actually have completed
        // on this call, even if an individual access happens to fit.
        let mut confirmed = 0u64;
        for (j, pass) in self.report.validations.iter().enumerate() {
            if machine.data[pass.arg].is_empty() && !self.params[pass.arg].edit {
                confirmed |= 1 << j;
            }
        }
        loop {
            let site = &mut self.report.instructions[pc];
            if left == 0 {
                return Err(format!(
                    "instruction budget exhausted at line {}",
                    site.line
                ));
            }
            left -= 1;
            if let Some(w) = &self.watch {
                visits
                    .observe(w, &machine, pc)
                    .map_err(|e| format!("interval at +{}: {e}", pc * 4))?;
            }
            let span = site
                .memory
                .as_ref()
                .and_then(|foot| foot.conditional.as_ref());
            let report_error = |e: String| format!("line {} (+{}): {e}", site.line, pc * 4);
            if let (Op::Memory(m), Some(span)) = (self.code[pc].op, span) {
                machine
                    .validate_span(m, span, &args, &self.params, confirmed)
                    .map_err(report_error)?;
                if let Some(loan) = &site.loan {
                    machine
                        .check_loan(pc, loan, m, &self.params)
                        .map_err(report_error)?;
                }
            } else if site.loan.is_some() {
                return Err(report_error("field loan without a covered access".into()));
            }
            if let Some(c) = capture.as_deref_mut() {
                // @ref LLP 0046.044#a-bounded-hardware-trial — log
                // the cursor before any load or base writeback.
                let offset = match self.code[pc].op {
                    Op::Memory(m) => machine.bits[m.base],
                    _ => 0,
                };
                if offset >= 1 << 48 {
                    return Err("trace cursor too wide".into());
                }
                c.trace.push(((offset as u64) << 16) | pc as u64);
            }
            let index = machine
                .step(
                    pc,
                    confirmed,
                    self.code[pc].op,
                    &self.params,
                    site.memory.as_ref().and_then(|m| m.view.as_deref()),
                )
                .map_err(|e| format!("line {} (+{}): {e}", site.line, pc * 4))?;
            site.visits += 1;
            let edge = &mut site.edges[index];
            edge.visits += 1;
            if edge.kind == "fallthrough" {
                for (j, pass) in self.report.validations.iter_mut().enumerate() {
                    if pass.latch == pc && confirmed & (1 << j) == 0 {
                        machine
                            .validate_contents(pass, &self.params)
                            .map_err(|e| format!("validation at +{} failed: {e}", pass.exit))?;
                        pass.replays += 1;
                        confirmed |= 1 << j;
                    }
                }
            }
            for view in &edge.nonempty {
                let index = self
                    .params
                    .iter()
                    .position(|p| &p.name == view)
                    .ok_or("unknown view")?;
                if machine.data[index].is_empty() {
                    return Err(format!(
                        "line {} {}: nonempty claim for {view} failed",
                        site.line, edge.kind
                    ));
                }
            }
            if matches!(self.code[pc].op, Op::Ret) {
                break;
            }
            pc = edge.to.ok_or("missing successor")?;
        }
        if let Some(w) = &self.watch {
            visits.complete(w, machine.data[w.table].len() / 4)?;
        }
        let mut values = vec![];
        for &(r, w) in &self.outputs {
            let n = machine.bits[r] & w.mask();
            values.push(Val::Int(n as u64 as i128));
            if w == Width::Q {
                values.push(Val::Int((n >> 64) as i128))
            }
        }
        let mut expected = oracle.unwrap_or("").split_whitespace();
        if oracle.is_some() {
            for (i, value) in values.iter().enumerate() {
                let n = number(expected.next().ok_or("missing oracle result")?, 8)?;
                if *value != Val::Int(n as i128) {
                    return Err(format!("result {i}: graph {value:?}, oracle {n}"));
                }
            }
        }
        let result = match self.function.ret_ty {
            Ty::Record(id) => Val::Record(id, values),
            _ => values.remove(0),
        };
        let pilot =
            PilotState::new(self.module, pilot_budget).eval_owned(self.function.id, &mut args);
        if !matches!(&pilot,ExecOutcome::Return(v) if v==&result) {
            return Err(format!("graph returned {result:?}, Pilot {pilot:?}"));
        }
        for (i, p) in self.params.iter().enumerate().filter(|(_, p)| p.edit) {
            let Val::Slice(pilot) = &args[i] else {
                return Err(format!("Pilot lost edit {}", p.name));
            };
            let mut stored = machine.data[i].chunks_exact(p.bytes);
            if stored.len() != pilot.len() {
                return Err(format!("length differs for {}", p.name));
            }
            for (j, (raw, value)) in stored.by_ref().zip(pilot).enumerate() {
                let n = load(raw);
                if *value != Val::Int(n as i128) {
                    return Err(format!("{}[{j}]: graph {n}, Pilot {value:?}", p.name));
                }
            }
            if oracle.is_some() {
                let (_, want) = argument(p, expected.next().ok_or("missing oracle edit")?)?;
                if want != machine.data[i] {
                    return Err(format!("{} differs from oracle", p.name));
                }
            }
        }
        if expected.next().is_some() {
            return Err("extra oracle fields".into());
        }
        if let Some(c) = capture {
            for &(r, w) in &self.outputs {
                c.expected
                    .extend_from_slice(&machine.bits[r].to_le_bytes()[..w.bytes()]);
            }
            for bytes in &machine.data {
                c.expected.extend_from_slice(bytes);
            }
        }
        Ok(oracle.is_some())
    }
}
