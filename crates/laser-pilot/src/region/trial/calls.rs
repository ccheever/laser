//! @ref LLP 0046.044.004#proposal — a transcript of the actual Pilot
//! calls, including the outer allocation and offset of each nested loan.
use super::super::{Param, Region, Result, params, replay};
use super::LIMIT;
use crate::{ExecOutcome, PilotState, PilotTrap, SliceRef, Val};
use laser_ir::{FnId, IrFunction, LocalId, PureExpr, ScalarTy, Ty};
use laser_syntax::ParamMode;
use std::fmt::Write;

const SNAPSHOTS: usize = 16 << 20;
const CALLS: usize = 4096;

#[derive(Clone, Copy)]
struct Origin {
    root: usize,
    offset: usize, // in elements
}

struct Invocation {
    origins: Vec<Origin>,
    line: String,
}

pub(crate) struct Calls {
    target: FnId,
    locals: Vec<Option<Origin>>,
    active: bool,
    records: Vec<Invocation>,
    remaining: usize,
}

pub(crate) struct Frame {
    saved: Vec<Option<Origin>>,
    selected: bool,
}

fn reject(why: &str) -> PilotTrap {
    PilotTrap::Unsupported(format!("region caller: {why}"))
}

impl Calls {
    fn new(entry: &IrFunction, target: FnId) -> Self {
        let mut locals = vec![None; entry.locals.len()];
        for (root, id) in entry.params.iter().enumerate() {
            if matches!(entry.locals[id.0 as usize].ty, Ty::Slice { .. }) {
                locals[id.0 as usize] = Some(Origin { root, offset: 0 });
            }
        }
        Self {
            target,
            locals,
            active: false,
            records: vec![],
            remaining: SNAPSHOTS,
        }
    }

    pub(crate) fn project(&mut self, dst: LocalId, parent: Option<LocalId>, at: usize) {
        self.locals[dst.0 as usize] = parent.and_then(|id| {
            let mut origin = self.locals[id.0 as usize]?;
            origin.offset = origin.offset.checked_add(at)?;
            Some(origin)
        });
    }

    pub(crate) fn enter(
        &mut self,
        f: &IrFunction,
        actual: &[(ParamMode, PureExpr)],
        values: &[Val],
    ) -> std::result::Result<Frame, PilotTrap> {
        let selected = f.id == self.target;
        let mut next = vec![None; f.locals.len()];
        for (id, (_, arg)) in f.params.iter().zip(actual) {
            if let PureExpr::Local(src, Ty::Slice { .. }, _) = arg {
                next[id.0 as usize] = self.locals[src.0 as usize];
            }
        }
        if selected {
            if self.active || self.records.len() >= CALLS {
                return Err(reject("recursive region or call limit"));
            }
            let mut origins = vec![];
            let mut line = String::new();
            for (id, v) in f.params.iter().zip(values) {
                if matches!(f.locals[id.0 as usize].ty, Ty::Slice { .. }) {
                    origins
                        .push(next[id.0 as usize].ok_or_else(|| reject("unknown slice origin"))?);
                }
                field(&mut self.remaining, &mut line, v)?;
            }
            self.records.push(Invocation { origins, line });
            self.active = true;
        }
        Ok(Frame {
            saved: std::mem::replace(&mut self.locals, next),
            selected,
        })
    }

    pub(crate) fn leave(
        &mut self,
        frame: Frame,
        actual: &[(ParamMode, PureExpr)],
        values: &[Val],
        outcome: &ExecOutcome,
    ) -> std::result::Result<(), PilotTrap> {
        self.locals = frame.saved;
        if frame.selected {
            self.active = false;
            let ExecOutcome::Return(value) = outcome else {
                return Err(reject("region did not return"));
            };
            let line = &mut self.records.last_mut().unwrap().line;
            line.push_str("=> ");
            field(&mut self.remaining, line, value)?;
            for ((mode, _), v) in actual.iter().zip(values) {
                if *mode == ParamMode::InOut {
                    field(&mut self.remaining, line, v)?;
                }
            }
        }
        Ok(())
    }
}

fn field(left: &mut usize, line: &mut String, v: &Val) -> std::result::Result<(), PilotTrap> {
    let slice = v.slice();
    // Bound temporary formatting too. One u64 occupies at most 20 digits.
    let cost = 24usize.saturating_mul(slice.as_ref().map_or(1, |s| s.len().saturating_add(1)));
    *left = left
        .checked_sub(cost)
        .ok_or_else(|| reject("snapshot limit"))?;
    let int = |v: &Val| match v {
        Val::Int(n) if u64::try_from(*n).is_ok() => Ok(*n as u64),
        _ => Err(reject("expected unsigned integer")),
    };
    if let Some(s) = slice {
        line.push('[');
        for i in 0..s.len() {
            if i != 0 {
                line.push(',');
            }
            let n = match s {
                SliceRef::Values(xs) => int(&xs[i])?,
                SliceRef::Bytes(xs) => u64::from(xs[i]),
            };
            write!(line, "{n}").unwrap();
        }
        line.push(']');
    } else {
        write!(line, "{}", int(v)?).unwrap();
    }
    line.push(' ');
    Ok(())
}

pub struct CallerSample {
    pub bytes: Vec<u8>,
    pub steps: u64,
    pub calls: usize,
}

fn word(buf: &mut Vec<u8>, n: u64) {
    buf.extend_from_slice(&n.to_le_bytes());
}

pub(super) fn scalar(f: &IrFunction) -> Result<()> {
    if matches!(f.ret_ty, Ty::Scalar(ScalarTy::U32 | ScalarTy::U64)) {
        Ok(())
    } else {
        Err("region caller and target need u32 or u64 results".into())
    }
}

impl Region<'_> {
    pub(in crate::region) fn caller(&self, name: &str) -> Result<(&IrFunction, Vec<Param>)> {
        let entry = self
            .module
            .functions
            .iter()
            .find(|f| f.name == name)
            .ok_or("unknown K caller")?;
        if entry.id == self.function.id || !self.module.imported_fns.is_empty() {
            return Err("expected a distinct K caller in one module".into());
        }
        if !entry.validated.is_empty() {
            return Err("outer caller cannot itself require validation".into());
        }
        scalar(entry)?;
        scalar(self.function)?;
        Ok((entry, params(entry)?))
    }

    pub fn caller_sample(&mut self, name: &str, line: &str) -> Result<CallerSample> {
        let (entry, outer) = self.caller(name)?;
        let (args, oracle) = line
            .split_once("=>")
            .ok_or("caller needs an explicit expectation")?;
        let fields = args.split_whitespace().collect::<Vec<_>>();
        if fields.len() != outer.len() {
            return Err("wrong caller argument count".into());
        }
        let mut bytes = Vec::new();
        let mut values = vec![];
        for (p, arg) in outer.iter().zip(&fields) {
            let (v, data) = replay::argument(p, arg)?;
            if p.slice {
                word(&mut bytes, data.len() as u64);
                bytes.extend(data);
            } else if let Val::Int(n) = v {
                word(&mut bytes, n as u64);
            }
            values.push(v);
        }
        let mut state = PilotState::new(self.module, LIMIT);
        state.region_calls = Some(Box::new(Calls::new(entry, self.function.id)));
        let result = state.eval_fn(name, &mut values);
        let mut expected = oracle.split_whitespace();
        let want = replay::number(expected.next().ok_or("missing caller return")?, 8)?;
        if result != ExecOutcome::Return(Val::Int(want.into())) {
            return Err(format!("caller expected {want}, Pilot {result:?}"));
        }
        let mut after = vec![];
        word(&mut after, want);
        for (i, p) in outer.iter().enumerate().filter(|(_, p)| p.slice) {
            let spelling = if p.edit {
                expected.next().ok_or("missing caller edit")?
            } else {
                fields[i]
            };
            let (arg, data) = replay::argument(p, spelling)?;
            if arg != values[i] {
                return Err(format!("caller view {} differs from expectation", p.name));
            }
            after.extend(data);
        }
        if expected.next().is_some() {
            return Err("extra caller expectation".into());
        }
        let records = state.region_calls.take().unwrap().records;
        let calls = records.len();
        word(&mut bytes, calls as u64);
        let mut steps = 0;
        for (j, call) in records.into_iter().enumerate() {
            for o in call.origins {
                word(&mut bytes, o.root as u64);
                word(&mut bytes, o.offset as u64);
            }
            let mut sample = super::Capture::default();
            self.compare_inner(&call.line, LIMIT - steps, LIMIT, Some(&mut sample))
                .map_err(|e| format!("call {}: {e}", j + 1))?;
            let n = sample.trace.len() as u64;
            steps += n;
            word(&mut bytes, n);
            bytes.extend(sample.input);
            for event in sample.trace {
                word(&mut bytes, event)
            }
            bytes.extend(sample.expected);
        }
        bytes.extend(after);
        Ok(CallerSample {
            bytes,
            steps,
            calls,
        })
    }
}

impl Region<'_> {
    pub fn guarded_caller(&self, name: &str) -> Result<super::Trial> {
        self.render_for(None, Some(name), false)
    }

    pub fn exact_caller(&self, name: &str, limit: u64) -> Result<(String, super::Trial)> {
        self.bound_caller(name, limit, false)
    }

    // @ref LLP 0046.044.005#review-revision — same numeric obligations
    // for both handoffs. The CLI checks equality before its second link.
    pub fn direct_caller(&self, name: &str, limit: u64) -> Result<(String, super::Trial)> {
        self.bound_caller(name, limit, true)
    }

    fn bound_caller(&self, name: &str, limit: u64, registers: bool) -> Result<(String, super::Trial)> {
        if !(1..=LIMIT).contains(&limit) {
            return Err("caller step limit out of range".into());
        }
        let (proof, guard) = super::credit::propose(self, limit)?;
        Ok((proof, self.render_for(Some(guard), Some(name), registers)?))
    }

    pub(super) fn composition(&self, name: &str) -> Result<String> {
        let (_, outer) = self.caller(name)?;
        let mut c = format!("#define OUTER {}\n", outer.len());
        for (set, prefix) in [(&outer, "outer_"), (&self.params, "")] {
            let mut array = |name: &str, value: fn(&Param) -> usize| {
                let values = set
                    .iter()
                    .map(|p| value(p).to_string())
                    .chain(["0".to_owned()])
                    .collect::<Vec<_>>();
                writeln!(
                    c,
                    "static const unsigned {prefix}{name}[]={{{}}};",
                    values.join(",")
                )
                .unwrap();
            };
            array("width", |p| if p.slice { p.bytes } else { 0 });
            array("edit", |p| usize::from(p.edit));
            if !prefix.is_empty() {
                array("scalar", |p| p.bytes);
            }
        }
        let &[(r, w @ (super::Width::X | super::Width::W))] = self.outputs.as_slice() else {
            return Err("expected one scalar result register".into());
        };
        let ret = format!("(uint{}_t)frame.reg[{r}][0]", w.bytes() * 8);
        c.push_str(&include_str!("caller.c").replace("/* RETURN */", &ret));
        Ok(c)
    }
}
