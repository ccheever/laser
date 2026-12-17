//! Backward requirements are sparse. Each (pc, physical) pair can
//! acquire at most one required name, even on a cyclic graph.
use super::*;
use crate::region::{flow, isa::Op};
use std::collections::VecDeque;

fn mask(tags: &[Tag]) -> u64 {
    tags.iter().fold(0, |m, t| m | (1 << t.reg()))
}

fn name_at(tags: &[Tag], reg: Reg) -> Tag {
    tags.iter()
        .find(|t| t.reg() == reg)
        .copied()
        .unwrap_or(Tag(reg))
}

impl Places {
    pub fn check(&mut self, code: &[Instruction], inputs: u64, outputs: u64) -> Result<()> {
        if !self.active() {
            return Ok(());
        }
        if mask(&self.bindings) != inputs || mask(&self.results) != outputs {
            return Err("placement header disagrees with typed registers".into());
        }
        let tracked = self.names.values().fold(0u64, |m, t| m | (1 << t.reg()));
        let mut predecessors = vec![Vec::new(); code.len()];
        let mut work = VecDeque::new();
        let mut used: Vec<Tag> = self
            .bindings
            .iter()
            .copied()
            .filter(|t| t.index() != 0)
            .collect();
        for (pc, i) in code.iter().enumerate() {
            for (_, to) in flow::successors(i.op, pc) {
                if let Some(pred) = predecessors.get_mut(to) {
                    pred.push(pc)
                }
            }
            let (r, w) = flow::effects(i.op, outputs);
            let reads = r & tracked;
            let writes = w & tracked;
            let tags = if matches!(i.op, Op::Ret) {
                self.results.as_slice()
            } else {
                self.lines
                    .get(&i.line)
                    .map(Vec::as_slice)
                    .unwrap_or_default()
            };
            let named: Vec<_> = tags
                .iter()
                .copied()
                .filter(|t| t.index() != 0 && (reads | writes) & (1 << t.reg()) != 0)
                .collect();
            used.extend_from_slice(&named);
            let mut pending = reads;
            while pending != 0 {
                let reg = pending.trailing_zeros() as Reg;
                work.push_back((pc, name_at(&named, reg), pc));
                pending &= pending - 1;
            }
            self.facts.push(Fact {
                writes,
                named,
                before: vec![],
            })
        }
        for tag in self.names.values() {
            if !used.contains(tag) {
                return Err(format!("unused placement {}", self.describe(*tag)));
            }
        }
        self.propagate(code, &predecessors, work)
    }

    fn propagate(
        &mut self,
        code: &[Instruction],
        pred: &[Vec<usize>],
        mut work: VecDeque<(usize, Tag, usize)>,
    ) -> Result<()> {
        let site = |pc: usize| format!("line {} (+{})", code[pc].line, 4 * pc);
        while let Some((pc, tag, read)) = work.pop_front() {
            let reg = tag.reg();
            let required = || format!("{}: read requires {}", site(read), self.describe(tag));
            if let Some(&other) = self.facts[pc].before.iter().find(|t| t.reg() == reg) {
                if other != tag {
                    return Err(format!(
                        "{}, but {} also needs {}",
                        required(),
                        site(pc),
                        self.describe(other)
                    ));
                }
                continue;
            }
            if pc == 0 {
                let Some(&input) = self.bindings.iter().find(|t| t.reg() == reg) else {
                    return Err(format!("{}, unbound at entry", required()));
                };
                if input != tag {
                    return Err(format!(
                        "{}, entry supplies {}",
                        required(),
                        self.describe(input)
                    ));
                }
            }
            for &prev in &pred[pc] {
                let f = &self.facts[prev];
                if f.writes & (1 << reg) == 0 {
                    work.push_back((prev, tag, read));
                } else {
                    let supplied = name_at(&f.named, reg);
                    if supplied != tag {
                        return Err(format!(
                            "{}, but {} writes {} on edge to {}",
                            required(),
                            site(prev),
                            self.describe(supplied),
                            site(pc)
                        ));
                    }
                }
            }
            self.facts[pc].before.push(tag);
        }
        Ok(())
    }
}
