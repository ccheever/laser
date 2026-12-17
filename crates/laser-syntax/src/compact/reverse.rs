//! @ref LLP 0046.041#revision — a private, complete, counted leaf.
//! No author strings enter the assembler. The emitter must independently
//! check the words against the typed portable loop before selection.
use super::{Result, expressions::Parameter};

mod indexed;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReverseLoop {
    edits: Vec<bool>,
    source: Option<usize>,
    lanes: usize,
    words: Vec<u32>,
}

fn reg(text: &str, prefix: &str, suffix: &str) -> Result<u32> {
    let id = text
        .strip_prefix(prefix)
        .and_then(|s| s.strip_suffix(suffix))
        .and_then(|s| s.parse::<u32>().ok())
        .ok_or("invalid reverse register")?;
    if text != format!("{prefix}{id}{suffix}") || !matches!(id,0..=7|16..=31) {
        return Err("expected a caller-saved vector or a cursor register".into());
    }
    Ok(id)
}

fn encode(text: &str, columns: u32) -> Result<u32> {
    let (op, args) = text
        .split_once(' ')
        .ok_or("expected reverse instruction operands")?;
    let parts = args.split(',').map(str::trim).collect::<Vec<_>>();
    let cursor = |name: &str| {
        let n = reg(name, "x", "")?;
        if n >= columns {
            return Err(String::from("expected a declared column cursor"));
        }
        Ok(n)
    };
    match (op, parts.as_slice()) {
        ("ldp" | "stp", [a, b, base, tail @ ..]) => {
            let a = reg(a, "q", "")?;
            let b = reg(b, "q", "")?;
            let base = base.strip_prefix('[').ok_or("expected [cursor]")?;
            let (addr, mode) = match tail {
                [] => (base.strip_suffix(']').ok_or("unclosed cursor")?, 0xad000000),
                ["#-32]"] => (base, 0xad3f0000),
                ["#-32]!"] => (base, 0xadbf0000),
                _ => return Err("expected current row or #-32 displacement".into()),
            };
            let c = cursor(addr)?;
            if a == b && op == "ldp" {
                return Err("paired load needs distinct registers".into());
            }
            Ok(mode | (u32::from(op == "ldp") << 22) | b << 10 | c << 5 | a)
        }
        ("sub", [dst, src, "#32"]) if dst == src => {
            let c = cursor(dst)?;
            Ok(0xd1008000 | c << 5 | c)
        }
        ("and" | "orr" | "eor" | "bic", [a, b, c]) => {
            let v = |s| reg(s, "v", ".16b");
            let base = match op {
                "and" => 0x4e201c00,
                "orr" => 0x4ea01c00,
                "eor" => 0x6e201c00,
                _ => 0x4e601c00,
            };
            Ok(base | v(a)? | v(b)? << 5 | v(c)? << 16)
        }
        _ => Err(format!("unsupported reverse operation {text}")),
    }
}

impl ReverseLoop {
    pub fn edits(&self) -> &[bool] {
        &self.edits
    }
    pub fn source(&self) -> Option<usize> {
        self.source
    }
    pub fn count_reg(&self) -> usize {
        self.edits.len() + usize::from(self.source.is_some())
    }
    pub fn lanes(&self) -> usize {
        self.lanes
    }
    pub fn words(&self) -> &[u32] {
        &self.words
    }

    pub(super) fn parse(params: &[Parameter<'_, '_>], tokens: &[&str]) -> Result<Self> {
        let n = params
            .iter()
            .take_while(|p| p.ty == ["Slice", "[", "u64", "]"])
            .count();
        let (source, tokens) = if let ["indexed", name, rest @ ..] = tokens {
            let src = params[..n]
                .iter()
                .position(|p| p.name == *name)
                .ok_or("expected indexed source column")?;
            if !matches!(params.get(n),Some(p) if !p.edit && p.ty==["Slice","[","u32","]"]) {
                return Err("expected immutable u32 descriptors after word columns".into());
            }
            (Some(src), rest)
        } else {
            (None, tokens)
        };
        let bounds = n + usize::from(source.is_some());
        if !(1..=4).contains(&n)
            || !(bounds + 4..=bounds + 10).contains(&params.len())
            || !(params.len() - bounds).is_multiple_of(2)
            || params[bounds..]
                .iter()
                .enumerate()
                .any(|(j, p)| p.edit || p.ty != [if j < 2 { "u32" } else { "u64" }])
        {
            return Err(
                "reverse needs 1–4 word views, optional indexed descriptors, two u32 bounds and 1–4 pairs of u64 state words"
                    .into(),
            );
        }
        let edits = params[..n].iter().map(|p| p.edit).collect();
        if tokens.len() > 66 + usize::from(source.is_some()) {
            return Err("reverse leaf exceeds 64 instructions".into());
        }
        let quoted = tokens
            .iter()
            .map(|s| {
                s.strip_prefix('"')
                    .and_then(|x| x.strip_suffix('"'))
                    .ok_or("quote reverse instructions and labels individually")
            })
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let [first, "row:", body @ .., branch, "done:", "ret"] = quoted.as_slice() else {
            return Err("expected zero exit, row:, body, back edge, done: and ret".into());
        };
        let count = bounds as u32;
        if *first != format!("cbz x{count}, done") {
            return Err(format!("expected cbz x{count}, done"));
        }
        let common = if source.is_some() {
            Some(
                body.iter()
                    .position(|s| *s == "common:")
                    .ok_or("expected indexed common: label")?,
            )
        } else {
            None
        };
        let len = body.len() - usize::from(common.is_some());
        let back = (-(len as i32) as u32 & 0x7ffff) << 5;
        let (dec, edge, kind) = if *branch == "b.ne row" {
            ("subs", 0x54000001 | back, 0xf1000400)
        } else if *branch == format!("cbnz x{count}, row") {
            ("sub", 0xb5000000 | back | count, 0xd1000400)
        } else {
            return Err("expected b.ne row or cbnz count, row".into());
        };
        let decrement = format!("{dec} x{count}, x{count}, #1");
        let mut words = vec![0xb4000000 | ((len as u32 + 2) << 5) | count];
        let mut changes = 0;
        for (i, &s) in body.iter().enumerate() {
            if let Some(label) = common {
                if i == label {
                    continue;
                }
                if i < label
                    && let Some(w) = indexed::encode(s, (label - i) as u32)?
                {
                    words.push(w);
                    continue;
                }
            }
            words.push(if s == decrement {
                changes += 1;
                kind | count << 5 | count
            } else {
                encode(s, n as u32)?
            });
        }
        if changes != 1 {
            return Err(format!("expected exactly one {decrement}"));
        }
        words.extend([edge, 0xd65f03c0]);
        Ok(Self {
            edits,
            source,
            lanes: params.len() - bounds - 2,
            words,
        })
    }
}
