//! @ref LLP 0046.044.001#exact-indexed-access — propose an inductive
//! fact set at each instruction. Lean checks implications on the words.
use super::super::super::isa::{C, FLAGS, Op, Test};
use super::super::expected;
use super::{Region, Result, Site, Source, flow};
use std::collections::{BTreeSet, VecDeque};
use std::fmt::Write;

#[derive(Clone, Copy, PartialEq, Eq, Ord, PartialOrd)]
struct Table {
    root: usize,
    cap: usize,
    bytes: u64,
}

#[derive(Clone, Copy, PartialEq, Eq, Ord, PartialOrd)]
enum Fact {
    Narrow(usize),
    Compared(usize, usize),
    Below(usize, usize),
    Block(usize, Table),
}
use Fact::*;
type Facts = BTreeSet<Fact>;

fn touches(writes: u64, r: usize) -> bool {
    writes & (1 << r) != 0
}

struct Inputs {
    tables: Vec<Table>,
    indexes: u64,
}

impl Inputs {
    fn find(g: &Region) -> Result<Self> {
        let mut tables = BTreeSet::new();
        let mut indexes = 0;
        let changed = g.code.iter().fold(0, |m, s| m | flow::effects(s.op, 0).1);
        for (pc, origin) in expected::origins(g)?.into_iter().enumerate() {
            let Some(address) = origin else { continue };
            let (root, index) = match g.code[pc].op {
                Op::Memory(_) => continue,
                Op::Add(_, root, index, _) => (root, index),
                _ => return Err(format!("unsupported cursor formation at +{}", 4 * pc)),
            };
            if touches(changed, root)
                || !g.bindings.iter().any(|&(r, b)| {
                    r == root && matches!(b,Source::Address(i,None) if i==address.arg)
                })
            {
                return Err(format!("expected fixed base at +{}", 4 * pc));
            }
            indexes |= 1 << index;
            for &(cap, source) in &g.bindings {
                if let Source::Length(i, divisor) = source
                    && i == address.arg
                    && !touches(changed, cap)
                {
                    tables.insert(Table {
                        root,
                        cap,
                        bytes: g.params[i].bytes as u64 * u64::from(divisor),
                    });
                }
            }
        }
        Ok(Self {
            tables: tables.into_iter().collect(),
            indexes,
        })
    }

    fn through(&self, before: &Facts, op: Op, pc: usize, to: usize) -> Facts {
        let writes = flow::effects(op, 0).1;
        let mut after = before.clone();
        after.retain(|&f| match f {
            Narrow(r) | Block(r, _) => !touches(writes, r),
            Compared(a, k) => writes & FLAGS == 0 && !touches(writes, a) && !touches(writes, k),
            Below(a, k) => !touches(writes, a) && !touches(writes, k),
        });
        match op {
            Op::Lsr(r, ..) if touches(self.indexes, r) => {
                after.insert(Narrow(r));
            }
            Op::Memory(m) if m.load && m.bytes <= 4 => {
                for r in [Some(m.a), m.b].into_iter().flatten() {
                    if touches(self.indexes, r) {
                        after.insert(Narrow(r));
                    }
                }
            }
            Op::Cmp(a, k) if touches(self.indexes, a) && self.tables.iter().any(|t| t.cap == k) => {
                after.insert(Compared(a, k));
            }
            Op::Branch(Test::Bit(C, sense), target)
                if target != pc + 1 && (to == target) != sense =>
            {
                // New evidence augments unrelated, still-valid bounds.
                for &f in before {
                    if let Compared(a, k) = f {
                        after.insert(Below(a, k));
                    }
                }
            }
            Op::Add(d, root, i, shift) if d != i && before.contains(&Narrow(i)) => {
                for &t in &self.tables {
                    if root == t.root
                        && 1u64 << shift <= t.bytes
                        && before.contains(&Below(i, t.cap))
                    {
                        after.insert(Block(d, t));
                    }
                }
            }
            _ => (),
        }
        after
    }

    fn infer(&self, g: &Region, sites: &[Site]) -> Vec<Facts> {
        let mut facts = vec![None; sites.len()];
        facts[0] = Some(Facts::new());
        let mut todo = VecDeque::from([0]);
        while let Some(pc) = todo.pop_front() {
            for &(to, _) in &sites[pc].edges {
                let sent = self.through(facts[pc].as_ref().unwrap(), g.code[pc].op, pc, to);
                if let Some(old) = facts[to].as_mut() {
                    let n = old.len();
                    old.retain(|f| sent.contains(f));
                    if old.len() == n {
                        continue;
                    }
                } else {
                    facts[to] = Some(sent)
                }
                todo.push_back(to)
            }
        }
        facts.into_iter().map(Option::unwrap_or_default).collect()
    }
}

pub(super) fn propose(
    g: &Region,
    sites: &[Site],
    proof: &mut String,
    guard: &mut String,
) -> Result<()> {
    let inputs = Inputs::find(g)?;
    proof.push_str("def indexing : Index := ⟨[");
    for &Table { root, cap, bytes } in &inputs.tables {
        let i = g
            .bindings
            .iter()
            .find_map(|&(r, s)| match s {
                Source::Address(i, None) if r == root => Some(i),
                _ => None,
            })
            .ok_or("missing fixed root")?;
        write!(proof, "⟨{root},{cap},{bytes}⟩,").unwrap();
        writeln!(guard,"if(frame.reg[{root}][0]!=frame.bounds[{i}][0] || (uint32_t)frame.reg[{cap}][0]!=arg[{i}]/{bytes}ULL || (__int128)(uint32_t)frame.reg[{cap}][0]*{bytes}ULL>arg[{i}])return 34;").unwrap();
    }
    proof.push_str("],[\n");
    if inputs.indexes != 0 {
        for facts in inputs.infer(g, sites) {
            proof.push_str("  [");
            for f in facts {
                match f {
                    Narrow(r) => write!(proof, ".narrow {r},"),
                    Compared(a, k) => write!(proof, ".compared {a} {k},"),
                    Below(a, k) => write!(proof, ".below {a} {k},"),
                    Block(r, Table { root, cap, bytes }) => {
                        write!(proof, ".block {r} ⟨{root},{cap},{bytes}⟩,")
                    }
                }
                .unwrap();
            }
            proof.push_str("],\n");
        }
    }
    proof.push_str("]⟩\n");
    Ok(())
}
