//! @ref LLP 0047.010.004#revision — an edit still owes a fresh
//! definition. No entry value counts in the intersection of writes.
use super::{Region, Result, flow, isa, source::Definition};

#[derive(Default)]
pub(super) struct Contract {
    pub inputs: u64,
    pub writes: u64,
    pub outputs: u64,
    pub tags: Vec<usize>,
    pub ordered: Vec<usize>,
    pub defined: Vec<u64>,
}

impl Contract {
    pub fn parse(g: &Region, def: &Definition) -> Result<Self> {
        let mut c = Self::default();
        for arg in def.signature.split(',') {
            let (kind, reg) = arg
                .trim()
                .split_once(' ')
                .ok_or("expected procedure role and register")?;
            let reg = reg.trim();
            let mask = if reg == "nzcv" && kind == "scratch" {
                isa::FLAGS
            } else {
                let t = g.placements.handle(reg)?;
                if matches!(kind, "edit" | "out") {
                    if t < 64 {
                        return Err("procedure results must be named placements".into());
                    }
                    c.ordered.push(t);
                }
                c.tags.push(t);
                1 << (t % 64)
            };
            if (c.inputs | c.writes) & mask != 0 {
                return Err(format!("overlapping procedure register {reg}"));
            }
            if matches!(kind, "in" | "edit" | "take") {
                c.inputs |= mask;
            }
            if matches!(kind, "edit" | "out") {
                c.outputs |= mask;
            }
            match kind {
                "edit" | "out" | "take" | "scratch" => c.writes |= mask,
                "in" => (),
                _ => return Err(format!("unknown procedure role {kind}")),
            }
        }
        if c.outputs == 0 {
            return Err("procedure requires at least one named output".into());
        }
        Ok(c)
    }

    pub fn infer(&mut self, g: &Region, start: usize, end: usize) -> Result<()> {
        let mut incoming = vec![None; end - start + 1];
        incoming[0] = Some(0u64);
        let mut needed = 0;
        let mut writes = 0;
        for pc in start..end {
            let defined = incoming[pc - start].ok_or("unreachable instruction in procedure")?;
            let inst = &g.code[pc];
            if matches!(inst.op, isa::Op::Memory(_) | isa::Op::Ret)
                || g.report.instructions[pc].origin.is_some()
            {
                return Err(format!("expected register-only body at {}", inst.text));
            }
            let (r, w) = flow::effects(inst.op, 0);
            let undeclared = (r & !defined & !self.inputs) | (w & !self.writes);
            if undeclared != 0 {
                return Err(format!(
                    "undeclared read or clobber of {} in {}",
                    isa::name(undeclared.trailing_zeros() as usize),
                    inst.text
                ));
            }
            for &t in &self.tags {
                let reg = t % 64;
                if (r | w) & (1 << reg) != 0 && g.placements.occurrence(pc, reg) != t {
                    return Err(format!(
                        "wrong procedure name for {} in {}",
                        isa::name(reg),
                        inst.text
                    ));
                }
            }
            needed |= r & !defined;
            writes |= w;
            for (_, to) in flow::successors(inst.op, pc) {
                if to <= pc || to > end {
                    return Err("procedure requires forward local branches".into());
                }
                let at = &mut incoming[to - start];
                *at = Some(at.unwrap_or(u64::MAX) & (defined | w));
            }
        }
        let last = incoming[end - start].ok_or("no procedure exit")?;
        if last & self.outputs != self.outputs {
            return Err("missing fresh result on a procedure path".into());
        }
        if writes != self.writes || needed != self.inputs {
            return Err("declared roles differ from procedure effects".into());
        }
        self.defined = incoming.into_iter().flatten().collect();
        Ok(())
    }

    pub fn at_call(&self, g: &Region, results: &[String], next: usize) -> Result<()> {
        let requested = results
            .iter()
            .map(|s| g.placements.handle(s))
            .collect::<Result<Vec<_>>>()?;
        if self.ordered != requested {
            return Err("call must name the ordered procedure results".into());
        }
        let conflict = g.report.instructions[next].live & self.writes & !self.outputs;
        if conflict != 0 {
            return Err(format!(
                "procedure clobbers live {} at continuation +{}",
                isa::name(conflict.trailing_zeros() as usize),
                4 * next
            ));
        }
        Ok(())
    }
}
