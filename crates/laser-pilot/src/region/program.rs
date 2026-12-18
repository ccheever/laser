//! @ref LLP 0048.004#revision — expand checked vector programs before
//! assigning label addresses. Formal slots cannot name physical registers.
use super::{Labels, Op, Reg, Result, Width, flow, identifier, isa};
use std::collections::BTreeMap;

pub(super) const LIMIT: usize = 4096;

#[derive(Default)]
pub(super) struct Library {
    defs: BTreeMap<String, Program>,
    words: usize,
}

// Each use has an independent boundary check over the actual numeric image.
pub(super) struct Use {
    pub start: usize,
    pub expected: Vec<u32>,
    pub inputs: u32,
    pub outputs: u32,
}

struct Program {
    line: usize,
    args: Vec<(String, Role)>,
    words: Vec<Word>,
}

#[derive(PartialEq)]
enum Role {
    In,
    Out,
    Edit,
}

#[derive(Clone)]
struct Word {
    line: usize,
    mnemonic: String,
    args: Vec<Arg>,
}

#[derive(Clone)]
enum Arg {
    Slot(usize, String),
    Table(Vec<usize>),
    Constant(String),
}

fn name(s: &str) -> bool {
    identifier(s)
        && s.len() <= 48
        && !s
            .strip_prefix(['v', 'x', 'd', 'w', 'q'])
            .is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
}

impl Word {
    fn read(p: &Program, line: usize, s: &str) -> Result<Self> {
        let (mnemonic, args) = s.split_once(' ').ok_or("expected a vector instruction")?;
        // @ref LLP 0049.015.000#revision — retain the group through
        // substitution. No concrete or unlisted registers in a definition.
        let args = if matches!(mnemonic, "tbl" | "tbx") {
            let (dst, rest) = args.split_once(',').ok_or("missing table")?;
            let (table, index) = rest.rsplit_once(',').ok_or("missing index")?;
            let list = table
                .trim()
                .strip_prefix('{')
                .and_then(|s| s.strip_suffix('}'))
                .ok_or("expected {byte table}")?;
            let members = list
                .split(',')
                .map(|v| {
                    p.slot(
                        v.trim()
                            .strip_suffix(".16b")
                            .ok_or("expected .16b table member")?,
                    )
                })
                .collect::<Result<Vec<_>>>()?;
            if !(1..=4).contains(&members.len()) {
                return Err("expected 1..4 table members".into());
            }
            vec![p.operand(dst)?, Arg::Table(members), p.operand(index)?]
        } else {
            args.split(',')
                .map(|a| {
                    let a = a.trim();
                    if a.starts_with('#') || a.starts_with('[') {
                        return Ok(Arg::Constant(a.to_string()));
                    }
                    p.operand(a)
                })
                .collect::<Result<_>>()?
        };
        Ok(Self {
            line,
            mnemonic: mnemonic.into(),
            args,
        })
    }

    fn text(&self, regs: &[Reg]) -> String {
        let operands = self
            .args
            .iter()
            .map(|a| match a {
                Arg::Slot(i, s) => format!("v{}.{}", regs[*i] - isa::VECTOR, s),
                Arg::Table(ids) => {
                    let list = ids
                        .iter()
                        .map(|i| format!("v{}.16b", regs[*i] - isa::VECTOR))
                        .collect::<Vec<_>>()
                        .join(", ");
                    format!("{{{list}}}")
                }
                Arg::Constant(x) => x.clone(),
            })
            .collect::<Vec<_>>()
            .join(", ");
        format!("{} {operands}", self.mnemonic)
    }
}

impl Program {
    fn header(line: usize, s: &str) -> Result<(&str, Self)> {
        if s.len() > 2048 {
            return Err("op header exceeds 2048 bytes".into());
        }
        let (id, args) = s
            .strip_suffix("):")
            .and_then(|s| s.split_once('('))
            .ok_or("expected op name(out result, in source):")?;
        if !name(id) {
            return Err("invalid op name".into());
        }
        let mut p = Program {
            line,
            args: vec![],
            words: vec![],
        };
        for item in args.split(',') {
            let (role, arg) = item
                .trim()
                .split_once(' ')
                .ok_or("expected vector argument mode and name")?;
            let role = match role {
                "in" => Role::In,
                "out" => Role::Out,
                "edit" => Role::Edit,
                _ => return Err("expected in, out or edit".into()),
            };
            if !name(arg) || p.args.len() >= 24 || p.slot(arg).is_ok() {
                return Err(format!("invalid, excess or duplicate formal {arg}"));
            }
            p.args.push((arg.into(), role));
        }
        Ok((id, p))
    }

    fn slot(&self, id: &str) -> Result<usize> {
        self.args
            .iter()
            .position(|(n, _)| id == n)
            .ok_or_else(|| format!("unknown vector formal {id}"))
    }

    fn operand(&self, s: &str) -> Result<Arg> {
        let (id, suffix) = s
            .trim()
            .split_once('.')
            .ok_or("expected formal with lane arrangement")?;
        Ok(Arg::Slot(self.slot(id)?, suffix.into()))
    }

    // @ref LLP 0049.015.000#revision — find a distinct witness for
    // definition checking only. Uses must supply their own valid registers.
    fn witness(&self) -> Result<Vec<Reg>> {
        let n = self.args.len();
        let mut next = vec![None; n];
        let mut prev = vec![None; n];
        for word in &self.words {
            for arg in &word.args {
                let Arg::Table(ids) = arg else { continue };
                for pair in ids.windows(2) {
                    let (a, b) = (pair[0], pair[1]);
                    if next[a].replace(b).is_some_and(|x| x != b)
                        || prev[b].replace(a).is_some_and(|x| x != a)
                    {
                        return Err(format!("conflicting table adjacency on line {}", word.line));
                    }
                }
            }
        }
        let mut regs = vec![0; n];
        let mut placed = 0;
        for (head, pred) in prev.iter().enumerate() {
            if pred.is_none() {
                // At most 24 slots. Chains starting at a head cannot
                // intersect or enter a cycle after the uniqueness check.
                let mut at = Some(head);
                while let Some(i) = at {
                    regs[i] = isa::VECTOR + (16 + placed) % 32;
                    placed += 1;
                    at = next[i];
                }
            }
        }
        if placed != n {
            return Err("cyclic table adjacency".into());
        }
        Ok(regs)
    }

    fn check_aliases(&self, slots: &[usize]) -> Result<()> {
        if slots.len() != self.args.len() {
            return Err("wrong register count".into());
        }
        for (i, (name, role)) in self.args.iter().enumerate() {
            if *role != Role::In
                && slots
                    .iter()
                    .enumerate()
                    .any(|(j, r)| i != j && *r == slots[i])
            {
                return Err(format!("overlapping writable formal {name}"));
            }
        }
        Ok(())
    }

    fn instantiate(&self, start: usize, regs: &[Reg]) -> Result<(Use, Vec<String>)> {
        self.check_aliases(regs)?;
        let mut reads = 0;
        let mut written = 0;
        let mut resolved = Vec::new();
        let mut expected = Vec::new();
        for word in &self.words {
            let text = word.text(regs);
            let (op, code) = isa::parse(&text, 0, &Labels::new())
                .map_err(|e| format!("body line {}: {e}", word.line))?;
            if !matches!(op, Op::Lanes(_) | Op::Bits(_, Width::Q, ..) | Op::Splat(..)) {
                return Err(format!(
                    "body line {} requires pure vector arithmetic",
                    word.line
                ));
            }
            let (r, w) = flow::effects(op, 0);
            reads |= r & !written;
            written |= w;
            expected.push(code);
            resolved.push(text);
        }
        for ((name, role), r) in self.args.iter().zip(regs) {
            if (reads & (1 << r) != 0) != (*role != Role::Out) {
                return Err(format!(
                    "formal {name} has a different read-before-write effect"
                ));
            }
            if (written & (1 << r) != 0) != (*role != Role::In) {
                return Err(format!("formal {name} has a different write effect"));
            }
        }
        let demand = Use {
            start,
            expected,
            inputs: (reads >> isa::VECTOR) as u32,
            outputs: (written >> isa::VECTOR) as u32,
        };
        Ok((demand, resolved))
    }
}

impl Library {
    fn lookup<'a>(&self, s: &'a str) -> Result<(&Program, Vec<&'a str>)> {
        if s.len() > 2048 {
            return Err("op use exceeds 2048 bytes".into());
        }
        let (name, rest) = s.split_once(' ').ok_or("expected use name registers")?;
        let p = self
            .defs
            .get(name)
            .ok_or_else(|| format!("expected earlier op {name}"))?;
        Ok((p, rest.split(',').map(str::trim).collect()))
    }

    pub fn define<'a>(
        &mut self,
        line: usize,
        header: &str,
        lines: &mut impl Iterator<Item = (usize, &'a str)>,
    ) -> Result<()> {
        let (id, mut p) = Program::header(line, header)?;
        if self.defs.contains_key(id) {
            return Err(format!("duplicate op {id}"));
        }
        loop {
            let (n, s) = lines.next().ok_or("unterminated op")?;
            if s == "end" {
                break;
            }
            if s.len() > 512 {
                return Err("op body line exceeds 512 bytes".into());
            }
            if let Some(call) = s.strip_prefix("use ") {
                let (child, names) = self.lookup(call)?;
                let slots = names
                    .iter()
                    .map(|name| p.slot(name))
                    .collect::<Result<Vec<_>>>()?;
                child
                    .check_aliases(&slots)
                    .map_err(|e| format!("line {n} use {call}: {e}"))?;
                if self.words + child.words.len() > LIMIT {
                    return Err("op expansion exceeds 4096 words".into());
                }
                for word in &child.words {
                    let mut mapped = word.clone();
                    for a in &mut mapped.args {
                        let ids = match a {
                            Arg::Slot(i, _) => std::slice::from_mut(i),
                            Arg::Table(ids) => ids.as_mut_slice(),
                            Arg::Constant(_) => continue,
                        };
                        for i in ids {
                            *i = slots[*i];
                        }
                    }
                    p.words.push(mapped);
                }
                self.words += child.words.len();
            } else {
                if self.words == LIMIT {
                    return Err("op expansion exceeds 4096 words".into());
                }
                self.words += 1;
                p.words
                    .push(Word::read(&p, n, s).map_err(|e| format!("line {n}: {e}"))?);
            }
        }
        if p.words.is_empty() {
            return Err("empty op".into());
        }
        // A distinct legal vector for each formal, including unused definitions.
        let regs = p.witness()?;
        p.instantiate(0, &regs)?;
        self.defs.insert(id.into(), p);
        Ok(())
    }

    pub fn expand(&self, call: &str, start: usize) -> Result<(Use, Vec<String>)> {
        let (p, names) = self.lookup(call)?;
        if start + p.words.len() > LIMIT {
            return Err("region expansion exceeds 4096 words".into());
        }
        let regs = names
            .iter()
            .map(|name| {
                let digits = name
                    .strip_prefix('v')
                    .ok_or("expected bare vector register")?;
                Ok(isa::register(&format!("q{digits}"))?.0)
            })
            .collect::<Result<Vec<_>>>()?;
        p.instantiate(start, &regs)
            .map_err(|e| format!("op defined on line {}: {e}", p.line))
    }
}
