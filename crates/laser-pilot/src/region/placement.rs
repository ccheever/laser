//! @ref LLP 0047.010.003#revision — an assignment names a register
//! across instructions. The old typed parser still decides what each
//! operand means, which bits a write defines and how to encode it.
use super::{Instruction, Result, identifier, isa};
use isa::{Reg, VECTOR};
use std::collections::BTreeMap;

mod check;
mod proof;

const BANK: usize = 64;
const LIMIT: usize = 256;

// slot zero denotes the ordinary physical spelling. Full-width and
// narrow views of a register have the same number. Flags are separate.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Tag(usize);

impl Tag {
    fn reg(self) -> Reg {
        self.0 % BANK
    }

    fn index(self) -> usize {
        self.0 / BANK
    }
}

#[derive(Default)]
pub(super) struct Places {
    names: BTreeMap<String, Tag>,
    bindings: Vec<Tag>,
    results: Vec<Tag>,
    // One use line can expand to several words. The tag of a use
    // applies only to the words which touch that actual operand.
    lines: BTreeMap<usize, Vec<Tag>>,
    facts: Vec<Fact>,
}

#[derive(Default)]
struct Fact {
    writes: u64,
    named: Vec<Tag>,
    before: Vec<Tag>,
}

fn physical(s: &str) -> Result<Reg> {
    let r = if let Some(n) = s.strip_prefix('v') {
        isa::register(&format!("q{n}"))?.0
    } else if s.starts_with('x') {
        isa::register(s)?.0
    } else {
        return Err("place requires an xN or vN location".into());
    };
    Ok(r)
}

impl Places {
    pub fn declare(&mut self, text: &str) -> Result<()> {
        let (name, location) = text
            .split_once('=')
            .ok_or("expected place name = register")?;
        let name = name.trim();
        if self.names.len() >= LIMIT || name.len() > 64 || !identifier(name) {
            return Err(
                "expected at most 256 placements with identifiers of at most 64 bytes".into(),
            );
        }
        let reg = physical(location.trim())?;
        let tag = Tag((self.names.len() + 1) * BANK + reg);
        if self.names.insert(name.into(), tag).is_some() {
            return Err(format!("duplicate placement {name}"));
        }
        Ok(())
    }

    fn describe(&self, tag: Tag) -> String {
        let reg = isa::name(tag.reg());
        self.names
            .iter()
            .find_map(|(name, t)| (*t == tag).then(|| format!("{name} in {reg}")))
            .unwrap_or_else(|| format!("raw {reg}"))
    }

    // Resolve exactly the first register of an operand. Retain a
    // vector arrangement or lane and delimiters for typed parsing.
    fn operand(&self, arg: &str, seen: &mut Vec<Tag>) -> Result<String> {
        let word = arg.trim_start_matches(|c: char| c.is_whitespace() || matches!(c, '[' | '{'));
        let Some((prefix, tail)) = word.split_at_checked(1) else {
            return Ok(arg.into());
        };
        let scalar = matches!(prefix, "w" | "x");
        if !scalar && !matches!(prefix, "v" | "q" | "d") {
            return Ok(arg.into());
        }
        let (tag, rest) = if let Some(tail) = tail.strip_prefix('.') {
            let n = tail
                .bytes()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == b'_')
                .count();
            let (name, rest) = tail.split_at(n);
            let tag = *self
                .names
                .get(name)
                .ok_or_else(|| format!("undeclared placement {name}"))?;
            if scalar != (tag.reg() < VECTOR) {
                return Err(format!("wrong register bank for {prefix}.{name}"));
            }
            (tag, rest)
        } else {
            let n = tail.bytes().take_while(u8::is_ascii_digit).count();
            let Ok(i) = tail[..n].parse::<usize>() else {
                return Ok(arg.into());
            };
            if i >= if scalar { VECTOR } else { 32 } || tail[..n] != i.to_string() {
                return Ok(arg.into());
            }
            (Tag(i + if scalar { 0 } else { VECTOR }), &tail[n..])
        };
        if let Some(prev) = seen.iter().find(|v| v.reg() == tag.reg()) {
            if *prev != tag {
                return Err(format!(
                    "cannot mix {} and {} in one instruction or use",
                    self.describe(*prev),
                    self.describe(tag)
                ));
            }
        } else {
            seen.push(tag)
        }
        if tag.index() == 0 {
            return Ok(arg.into());
        }
        let start = &arg[..arg.len() - word.len()];
        let n = tag.reg() - if scalar { 0 } else { VECTOR };
        Ok(format!("{start}{prefix}{n}{rest}"))
    }

    pub fn binding(&mut self, expr: &str) -> Result<String> {
        let (lhs, rhs) = expr
            .split_once('=')
            .ok_or("expected bind register = expression")?;
        let mut seen = vec![];
        let reg = self.operand(lhs, &mut seen)?;
        self.bindings.extend(seen);
        Ok(format!("{reg}={rhs}"))
    }

    pub fn results(&mut self, text: &str) -> Result<String> {
        let mut seen = vec![];
        let args = text
            .split(',')
            .map(|s| self.operand(s, &mut seen))
            .collect::<Result<Vec<_>>>()?;
        self.results = seen;
        Ok(args.join(","))
    }

    pub fn resolve(&mut self, line: usize, text: &str) -> Result<Option<String>> {
        if self.names.is_empty() {
            return Ok(None);
        }
        let Some((op, args)) = text.split_once(' ') else {
            return Ok(None);
        };
        let (start, args) = if op == "use" {
            let Some((name, rest)) = args.split_once(' ') else {
                return Ok(None);
            };
            (format!("use {name}"), rest)
        } else {
            (op.to_string(), args)
        };
        if !args.contains('.') {
            return Ok(None);
        }
        let mut seen = vec![];
        let args = args
            .split(',')
            .enumerate()
            .map(|(i, s)| {
                // Never substitute a branch destination or a slice name.
                if matches!(op, "b" | "b.eq" | "b.ne" | "b.lo" | "b.hs")
                    || (i > 0 && matches!(op, "cbz" | "cbnz" | "tbz" | "tbnz"))
                    || (op == "rowaddr" && i == 1)
                {
                    Ok(s.to_owned())
                } else {
                    self.operand(s, &mut seen)
                }
            })
            .collect::<Result<Vec<_>>>()?;
        seen.retain(|t| t.index() != 0);
        if seen.is_empty() {
            return Ok(None);
        }
        self.lines.insert(line, seen);
        Ok(Some(format!("{start} {}", args.join(","))))
    }

    pub fn required(&self, pc: usize) -> Vec<String> {
        self.facts
            .get(pc)
            .map(|f| f.before.iter().map(|t| self.describe(*t)).collect())
            .unwrap_or_default()
    }

    pub(super) fn handle(&self, text: &str) -> Result<usize> {
        let mut seen = vec![];
        let resolved = self.operand(text, &mut seen)?;
        let r = physical(&resolved)?;
        let [tag] = seen.as_slice() else {
            return Err("expected a procedure register".into());
        };
        if tag.reg() != r {
            return Err("inconsistent procedure register".into());
        }
        Ok(tag.0)
    }

    pub(super) fn occurrence(&self, pc: usize, r: usize) -> usize {
        self.facts
            .get(pc)
            .and_then(|f| f.named.iter().find(|t| t.reg() == r))
            .map_or(r, |t| t.0)
    }

    pub fn active(&self) -> bool {
        !self.names.is_empty()
    }
}
