//! @ref LLP 0047.010.004#revision — one linked body, separate
//! continuations. The charged graph is also the guarded control.
use super::{IrModule, Region, Result, flow, identifier, isa};
use contract::Contract;
use isa::{Op, Test};
use std::fmt::Write;

mod contract;
mod proof;
mod source;

const SAVE: u32 = 0xaa1e03f1;
const RESTORE: u32 = 0xaa1103fe;
const RETURN: u32 = 0xd65f03c0;

struct Routine {
    base: usize,
    size: usize,
    contract: Contract,
}

struct Call {
    save: usize,
    procedure: usize,
    requested: Vec<usize>,
}

pub(super) struct Layout {
    pub words: Vec<u32>,
    at: Vec<usize>,
    routines: Vec<Routine>,
    calls: Vec<Call>,
    operations: Vec<Physical>,
}

enum Physical {
    Save,
    Invoke(usize),
    Restore,
    Data(Op),
}

impl Physical {
    fn word(&self, w: u32, here: usize) -> u32 {
        match self {
            Self::Save => SAVE,
            Self::Restore => RESTORE,
            Self::Invoke(to) => 0x94000000 | (to.wrapping_sub(here) as u32 & 0x03ffffff),
            Self::Data(Op::Ret) => RETURN,
            Self::Data(Op::Branch(test, to)) => {
                // Both images have at most 4096 words, inside the
                // signed range of even a 14-bit conditional branch.
                let (mask, k) = match test {
                    Test::Always => (0x3ffffff, 0),
                    Test::BitZero(..) => (0x3fff, 5),
                    _ => (0x7ffff, 5),
                };
                (w & !(mask << k)) | ((to.wrapping_sub(here) as u32 & mask) << k)
            }
            Self::Data(_) => w,
        }
    }
}

impl Layout {
    pub fn assembly(&self, out: &mut String, spell: fn(Op) -> String) {
        for (pc, op) in self.operations.iter().enumerate() {
            let text = match op {
                Physical::Save => "mov x17, x30".to_owned(),
                Physical::Invoke(to) => format!("bl Lpc{to}"),
                Physical::Restore => "mov x30, x17".to_owned(),
                Physical::Data(op) => spell(*op),
            };
            writeln!(out, "Lpc{pc}:\n{text}").unwrap();
        }
    }
}

impl Region<'_> {
    /// For each word of the charged expansion, the corresponding
    /// proposed physical word index. Shared bodies have multiple preimages.
    pub fn call_map(&self) -> Option<&[usize]> {
        self.calls.as_ref().map(|p| p.at.as_slice())
    }

    /// Pilot visits to each private call, keyed by physical BL index.
    /// These are replay counts, not hardware counters.
    pub fn procedure_visits(&self) -> Vec<(usize, u64)> {
        self.calls
            .iter()
            .flat_map(|p| {
                p.calls.iter().map(|c| {
                    let pc = c.save + 1;
                    (p.at[pc], self.report.instructions[pc].visits)
                })
            })
            .collect()
    }

    /// Proposed direct image, distinct from the guarded expansion.
    pub fn call_image(&self) -> Option<&[u32]> {
        self.calls.as_ref().map(|p| p.words.as_slice())
    }
}

pub(super) fn parse<'a>(module: &'a IrModule, src: &str) -> Result<Region<'a>> {
    let (text, mut plan) = source::Plan::prepare(src)?;
    let mut g = Region::parse_graph(module, &text, true).map_err(|e| plan.diagnostic(e))?;
    plan.locate(&mut g)?;
    let n = g.code.len();
    let mut main = vec![true; n];
    let mut at = vec![0; n];
    for u in &plan.uses {
        main[u.save + 2..u.restore].fill(false);
    }
    let mut order = vec![];
    for (i, &root) in main.iter().enumerate() {
        if root {
            at[i] = order.len();
            order.push(i);
        }
    }
    let mut routines = vec![];
    for (id, def) in plan.defs.iter().enumerate() {
        let u = plan
            .uses
            .iter()
            .find(|u| u.routine == id)
            .ok_or_else(|| format!("unused proc {}", def.name))?;
        let mut contract = Contract::parse(&g, def)?;
        let start = u.save + 2;
        let end = u.restore - 1;
        contract
            .infer(&g, start, end)
            .map_err(|e| format!("proc {}: {e}", def.name))?;
        let base = order.len();
        order.extend(start..=end);
        routines.push(Routine {
            base,
            size: end - start,
            contract,
        });
    }
    let mut calls = vec![];
    for u in plan.uses {
        let p = &routines[u.routine];
        let def = &plan.defs[u.routine];
        p.contract
            .at_call(&g, &u.results, u.restore + 1)
            .map_err(|e| format!("line {}: {}: {e}", u.line, def.name))?;
        let start = u.save + 2;
        if u.restore - start != p.size + 1 {
            return Err("procedure expansion length changed".into());
        }
        for off in 0..=p.size {
            let pc = start + off;
            at[pc] = p.base + off;
            if g.code[pc].word != g.code[order[p.base + off]].word {
                return Err("inconsistent procedure bodies".into());
            }
        }
        let requested = u
            .results
            .iter()
            .map(|s| g.placements.handle(s))
            .collect::<Result<_>>()?;
        g.report.premises.push(format!(
            "line {} call {} at word {} to {}, return to {}, results {}, clobber mask {:#x}",
            u.line,
            def.name,
            at[u.save + 1],
            p.base,
            at[u.restore],
            u.results.join(", "),
            p.contract.writes
        ));
        calls.push(Call {
            save: u.save,
            procedure: u.routine,
            requested,
        });
    }
    let mut words = Vec::new();
    let mut operations = Vec::new();
    for pc in order {
        let i = &g.code[pc];
        let op = match i.text.as_str() {
            "__proc_save" => Physical::Save,
            "__proc_call" => Physical::Invoke(at[pc + 1]),
            "__proc_leave" => Physical::Data(Op::Ret),
            "__proc_restore" => Physical::Restore,
            _ => {
                if matches!(i.op,Op::Branch(_,to) if to>=n) {
                    return Err("invalid procedure destination".into());
                }
                let op = if let Op::Branch(test, to) = i.op {
                    if main[pc]
                        && (!main[to]
                            || matches!(g.code[to].text.as_str(), "__proc_call" | "__proc_restore"))
                    {
                        return Err("branch enters private call".into());
                    }
                    Op::Branch(test, at[to])
                } else {
                    i.op
                };
                Physical::Data(op)
            }
        };
        words.push(op.word(i.word, at[pc]));
        operations.push(op);
    }
    g.report.premises.push(format!(
        "charged expansion {} words, private image {} words, link saved in x17",
        n,
        words.len()
    ));
    g.calls = Some(Layout {
        words,
        at,
        routines,
        calls,
        operations,
    });
    Ok(g)
}
