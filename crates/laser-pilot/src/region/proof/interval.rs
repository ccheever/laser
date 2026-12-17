//! @ref LLP 0047.001#compose-a-validated-interval-with-a-field-loan
//! Infer a candidate from the validation, entry bindings and both loop
//! headers. This pass supplies data only. The Lean projection checks
//! operand identity, clobbers, all outgoing edges and interior entries.
use super::super::isa::{C, Op, Reg, Test, Width, Z};
use super::super::{Region, Result, Source};
use super::Loan;
use std::collections::VecDeque;

const MODEL: &str = include_str!("../../../../../lean/LaserCheck/LaserCheck/RegionInterval.lean");
const PROOF: &str = r#"
set_option maxRecDepth 16000
set_option maxHeartbeats 4000000
theorem checkedInterval : Result plan scan claim words := by
  refine ⟨by decide +kernel, ?_, ?_⟩
  · refine ⟨exampleRoute, ⟨.work,0,0,4⟩, by decide +kernel⟩
  · intro start now size n cap path t input run
    exact compose checkedLoan (by decide) (by decide) (by decide) (by decide)
      (by decide) input run

#print axioms checkedInterval
"#;

// Correspond to number in RegionInterval. A phase describes what
// must survive between the end of one block and the start of another.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Phase {
    Initial,
    Scan,
    Checks,
    Close,
    Ready,
    Rows,
    Enter,
    UsePair,
    Work,
    Commit,
}
use Phase::*;

#[derive(Clone, Copy)]
struct Block {
    phase: Phase,
    words: usize,
    // First is fallthrough. The other is the taken edge if present.
    out: Phase,
    branch: Option<Phase>,
}

pub(crate) struct Watch {
    pub table: usize,
    pub width: usize,
    pub source: usize,
    pub seed: usize,
    pub row: usize,
    pub read: usize,
    pub enter: usize,
    pub commit: usize,
    pub reload: usize,
    pub cursor: usize,
    pub address: usize,
    pub first: usize,
    pub limit: usize,
    pub position: usize,
    pub reverse: bool,
    pub full: bool,
}
struct Interval {
    watch: Watch,
    table: usize,
    width: usize,
    reverse: bool,
    full: bool,
    base: Reg,
    items: Reg,
    size: Reg,
    extent: Reg,
    count: Reg,
    last: Reg,
    cursor: Reg,
    left: Reg,
    right: Reg,
    position: Reg,
    address: Reg,
    first: Reg,
    limit: Reg,
    edits: Vec<Reg>,
    joins: Vec<usize>,
    tags: Vec<usize>,
    example: Vec<usize>,
}

fn only(mut found: impl Iterator<Item = usize>) -> Option<usize> {
    let pc = found.next()?;
    found.next().is_none().then_some(pc)
}

impl Interval {
    pub(crate) fn propose(r: &Region, l: &Loan, view: &str, full: bool) -> Option<Self> {
        let table = r
            .params
            .iter()
            .position(|p| p.name == view && p.slice && !p.edit && p.bytes == 4)?;
        if table == l.immutable || l.stride != 2 || l.lane != 0 {
            return None;
        }
        let pass = r.report.validations.iter().find(|v| v.arg == table)?;
        let width = pass.stride;
        if !matches!(width, 2 | 4) {
            return None;
        }
        let lookup = |arg, len| {
            r.bindings.iter().find_map(|&(reg, src)| match src {
                Source::Length(i, 1) if i == arg && len => Some(reg),
                Source::Address(i, None) if i == arg && !len => Some(reg),
                _ => None,
            })
        };
        let base = lookup(table, false)?;
        let size = lookup(table, true)?;
        let items = lookup(l.immutable, false)?;
        let extent = lookup(l.immutable, true)?;
        let edits = r
            .bindings
            .iter()
            .filter_map(|&(reg, src)| match src {
                Source::Address(i, None) if r.params[i].edit && r.params[i].bytes == 8 => Some(reg),
                _ => None,
            })
            .collect();
        let op = |pc: usize| r.code.get(pc).map(|i| i.op);
        let scan = pass.start / 4;
        let close = pass.exit / 4 + 1;
        let checks = close.checked_sub(11)?;
        let init = scan.checked_sub(width / 2 + 7)?;
        let Op::Memory(bounds) = op(scan + width / 2 - 1)? else {
            return None;
        };
        let (left, right, cursor) = (bounds.a, bounds.pair()?, bounds.base);
        let Op::Cmp(count, _) = op(close - 2)? else {
            return None;
        };
        let Op::Move(last, 0) = op(scan - 3)? else {
            return None;
        };
        let entry = (l.reload / 4).checked_sub(1)?;
        let Op::Add(_, _, first, 2) = op(entry)? else {
            return None;
        };
        let selects =
            |pc: usize| matches!(op(pc),Some(Op::Branch(Test::Bit(Z|C,false),to)) if to==entry);
        let enter = only((close..entry).filter(|&pc| selects(pc)))?.checked_sub(1)?;
        let back = only((entry + 1..r.code.len()).filter(|&pc| selects(pc)))?.checked_sub(2)?;
        let Op::Cmp(_, limit) = op(enter)? else {
            return None;
        };
        // Match the pair by its value registers and input identity.
        let load = only((close..enter).filter(|&pc| {
            matches!(op(pc),Some(Op::Memory(m))
            if m.load && m.bytes==4 && m.a==first && m.pair()==Some(limit))
        }))?;
        let addr = load.checked_sub(width / 2)?;
        let Op::Add(address, b, position, 2) = op(addr)? else {
            return None;
        };
        if b != base {
            return None;
        }
        let reverse =
            matches!(op(addr.checked_sub(1)?)?,Op::Sub(d,s,_,false) if d==position&&s==position);
        let rows = addr - usize::from(reverse);
        let setup = only((close..rows).filter(|&pc| match (op(pc), op(pc + 1)) {
            (Some(Op::Move(d, 0)), Some(Op::Branch(Test::Zero(a, Width::X, true), _))) => {
                !reverse && d == position && a == size
            }
            (Some(Op::Lsr(d, a, 0)), Some(Op::Branch(Test::Zero(b, Width::X, true), _))) => {
                reverse && d == position && a == size && b == position
            }
            _ => false,
        }))?;
        let commit = only(
            (rows..r.code.len()).filter(|&pc| matches!(op(pc),Some(Op::Branch(_,to)) if to==rows)),
        )?
        .checked_sub(if reverse { 0 } else { 2 })?;
        let done = if full { Close } else { Ready };
        let mut blocks = vec![None; r.code.len()];
        let mut mark = |pc: usize, phase, words, out, branch| {
            let slot = blocks.get_mut(pc)?;
            if slot.is_some() || pc.checked_add(words)? > r.code.len() {
                return None;
            }
            *slot = Some(Block {
                phase,
                words,
                out,
                branch,
            });
            Some(())
        };
        mark(init, Initial, scan - init, Scan, Some(done))?;
        mark(scan, Scan, width / 2, Checks, None)?;
        mark(checks, Checks, 11, done, Some(Scan))?;
        if full {
            let end = only((close..setup).filter(|&pc| {
                matches!(op(pc),Some(Op::Cmp(a,b)) if a==last && b==extent)
                    && matches!(op(pc + 1), Some(Op::Branch(Test::Bit(Z, false), _)))
            }))?;
            mark(end, Close, 2, Ready, None)?;
        }
        mark(setup, Ready, 2, Rows, None)?;
        mark(rows, Rows, load + 1 - rows, Enter, None)?;
        mark(enter, Enter, 2, Commit, Some(UsePair))?;
        mark(entry, UsePair, 1, Work, None)?;
        mark(back, Work, 3, Commit, Some(UsePair))?;
        mark(
            commit,
            Commit,
            if reverse { 1 } else { 3 },
            Ready,
            Some(Rows),
        )?;
        let (tags, joins, example) = color(r, &blocks, l)?;
        let Op::Memory(pair) = op(l.reload / 4)? else {
            return None;
        };
        Some(Self {
            watch: Watch {
                table,
                width,
                source: l.immutable,
                seed: setup,
                row: rows,
                read: load,
                enter,
                commit,
                reload: l.reload / 4,
                cursor: pair.base,
                address,
                first,
                limit,
                position,
                reverse,
                full,
            },
            table,
            width,
            reverse,
            full,
            base,
            items,
            size,
            extent,
            count,
            last,
            cursor,
            left,
            right,
            position,
            address,
            first,
            limit,
            edits,
            joins,
            tags,
            example,
        })
    }

    fn render(&self) -> String {
        let model = MODEL.replace("import LaserCheck.RegionLoan", "");
        let Self {
            table,
            width,
            reverse,
            full,
            base,
            items,
            size,
            extent,
            count,
            last,
            cursor,
            left,
            right,
            position,
            address,
            first,
            limit,
            edits,
            joins,
            tags,
            example,
            ..
        } = self;
        format!(
            r#"
{model}
-- Projected interval composition. Assumes ABI bindings, immutable
-- table and item bytes, disjoint edits of the declared extent, no
-- wrap, and the earlier scan trace. PCs count words. The route is
-- an existence check in the projection, not a hardware execution.
open Laser.RegionInterval
def plan : Plan := ⟨⟨{table}, {width}, {reverse}, {full}⟩,
  {base}, {items}, {size}, {extent}, {count}, {last}, {cursor}, {left}, {right},
  {position}, {address}, {first}, {limit}, {edits:?}, {joins:?}, {tags:?}⟩
def exampleRoute : List Nat := {example:?}
example : plan.layout.full = {full} := by decide
{PROOF}"#
        )
    }
}

// Restrict to PCs with a path to this reload. Mark each internal
// instruction separately so a jump into a block cannot silently join.
fn color(
    r: &Region,
    blocks: &[Option<Block>],
    l: &Loan,
) -> Option<(Vec<usize>, Vec<usize>, Vec<usize>)> {
    let sites = &r.report.instructions;
    let goal = l.reload / 4;
    let mut incoming = vec![vec![]; sites.len()];
    for (pc, site) in sites.iter().enumerate() {
        for to in site.edges.iter().filter_map(|e| e.to) {
            incoming[to].push(pc)
        }
    }
    let mut live = vec![false; sites.len()];
    let mut work = vec![goal];
    while let Some(pc) = work.pop() {
        if !std::mem::replace(&mut live[pc], true) {
            work.extend(&incoming[pc])
        }
    }
    let mut tags = vec![0; sites.len()];
    let mut joins = vec![];
    let mut queue = VecDeque::from([(0, Initial)]);
    let mut example = vec![vec![]; sites.len()];
    while let Some((pc, k)) = queue.pop_front() {
        let block = blocks[pc];
        let tag = 2 + 2 * k as usize + usize::from(block.is_some());
        if tags[pc] != 0 {
            if tags[pc] != tag {
                return None;
            }
            continue;
        }
        tags[pc] = tag;
        let b = block.unwrap_or(Block {
            phase: k,
            words: 1,
            out: k,
            branch: Some(k),
        });
        if b.phase != k {
            return None;
        }
        let end = pc + b.words - 1;
        for i in pc + 1..=end {
            if tags[i] != 0 || incoming[i].as_slice() != [i - 1] {
                return None;
            }
            tags[i] = 1;
        }
        for e in &sites[end].edges {
            let Some(to) = e.to else { continue };
            if !live[to] {
                continue;
            }
            let out = if e.kind == "taken" { b.branch? } else { b.out };
            if to != pc + 1 {
                joins.push(to);
            }
            queue.push_back((to, out));
            // One nonempty row. Avoid the edge-scan empty shortcut.
            if block.is_some()
                && matches!(
                    (k, out),
                    (Initial, Close | Ready) | (Checks, Scan) | (Enter, Commit)
                )
                || l.scan.skip == Some(pc) && to * 4 == l.exit + 4
            {
                continue;
            }
            example[pc].push(to);
        }
    }
    if (0..live.len()).any(|i| live[i] && tags[i] == 0) {
        return None;
    }
    joins.sort_unstable();
    joins.dedup();
    let mut pred = vec![None; sites.len()];
    let mut todo = VecDeque::from([0]);
    while let Some(pc) = todo.pop_front() {
        for &to in &example[pc] {
            if to != 0 && pred[to].is_none() {
                pred[to] = Some(pc);
                todo.push_back(to)
            }
        }
    }
    let mut route = vec![];
    let mut pc = goal;
    while pc != 0 {
        route.push(pc);
        pc = pred[pc]?;
    }
    route.reverse();
    Some((tags, joins, route))
}

impl Region<'_> {
    /// Emit one interval obligation and require its ordered visits on
    /// subsequent replay. Each call starts with fresh cursor state.
    pub fn prepare_interval(
        &mut self,
        table: &str,
        full: bool,
        source: &str,
        reload: usize,
        lane: usize,
        target: &str,
        access: usize,
    ) -> Result<String> {
        self.watch = None;
        let mut proof = self.loan_proof(source, reload, lane, target, access)?;
        let loan = self.report.instructions[access / 4].loan.as_ref().unwrap();
        let plan = Interval::propose(self, loan, table, full)
            .ok_or("no matching interval traversal for this field loan")?;
        proof.push_str(&plan.render());
        self.watch = Some(plan.watch);
        Ok(proof)
    }
}
