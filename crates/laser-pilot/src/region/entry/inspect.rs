//! @ref LLP 0049.019.003#revision — physical inspection is separate
//! from selection. LLVM types the target operands. Decode the resulting
//! words before using them to describe effects or control flow.
use super::{Body, Entry, Labels, Result};
use laser_ir::IrModule;
use std::{fmt::Write as _, path::Path, process::Command};
mod address;
pub use address::{Addresses, Index, Route, Transfer};
mod decode;
mod flow;
mod registers;
pub mod link;
pub use flow::check_source_abi;

pub struct Plan<'a> {
    source: &'a str,
    module: Option<&'a IrModule>,
    body: Body<'a>,
    convention: Option<registers::Convention<'a>>,
    rows: Vec<Row>,
    clobber: u128,
}

// Only the first expansion supplies words and effects. The other
// entries record whether the optional whole scalar encoder ran.
#[derive(Debug)]
pub struct Inspection {
    pub words: Vec<u32>,
    pub effects: Vec<Effects>,
    pub scalar_crosschecks: Vec<bool>,
}

pub struct Row {
    pub line: usize,
    pub text: String,
    pub iteration: Option<u32>,
    pub inline: Vec<(String, usize, usize)>,
    pub targets: Vec<usize>,
}

#[derive(Default, Debug)]
pub struct Effects {
    pub reads: u128,
    pub writes: u128,
    pub edges: Vec<usize>,
    pub access: Option<Access>,
    pub dispatch: Option<Addresses>,
    pub needs_scalar_proof: bool,
}

#[derive(Debug)]
pub struct Access {
    pub root: usize,
    pub store: bool,
    pub bytes: u32,
    pub base: usize,
    pub index: Option<usize>,
    pub scale: u32,
    pub uxtw: bool,
    pub offset: i32,
    pub post: bool,
    pub alignment_slack: u32,
}

const V: usize = 32;
// Effect bits 0..31 and 32..63 distinguish all encoded GPR and
// SIMD operands, including registers we reject. Never alias NZCV.
const FLAGS: usize = 64;

pub fn names(mask: u128) -> Vec<String> {
    (0..=FLAGS)
        .filter(|&i| mask & (1 << i) != 0)
        .map(|i| match i {
            FLAGS => "nzcv".into(),
            V.. => format!("v{}", i - V),
            _ => format!("x{i}"),
        })
        .collect()
}

fn allowed(n: usize) -> bool {
    matches!(n,0..=17|FLAGS|32..=39|48..=63)
}

fn clobbers(list: &str) -> Result<u128> {
    let mut bits = 0;
    for s in list.split(',').map(str::trim) {
        let n = (0..=FLAGS)
            .find(|&r| allowed(r) && names(1 << r)[0] == s)
            .ok_or_else(|| format!("invalid or preserved clobber {s}"))?;
        if bits & (1 << n) != 0 {
            return Err(format!("duplicate clobber {s}"));
        }
        bits |= 1 << n;
    }
    Ok(bits)
}

fn reg(s: &str, xonly: bool) -> Result<String> {
    let x = s.starts_with('x');
    if x || !xonly && s.starts_with('w') {
        if let Ok(n @ 0..=17) = s[1..].parse::<usize>() {
            return Ok(format!("{}{n}", if x { "x" } else { "w" }));
        }
    }
    Err(format!("expected caller integer register, saw {s}"))
}

fn row(text: &str, line: usize, pc: usize, labels: &Labels) -> Result<Row> {
    let target = |s: &str| {
        labels
            .get(s)
            .copied()
            .ok_or_else(|| format!("unknown destination {s}"))
    };
    let distance = |s: &str| target(s).map(|n| 4 * (n as i64 - pc as i64));
    let text = text.split_ascii_whitespace().collect::<Vec<_>>().join(" ");
    let (op, args) = text.split_once(' ').unwrap_or((&text, ""));
    let params = args.split(',').map(str::trim).collect::<Vec<_>>();
    let mut targets = vec![];
    let text = match (op, params.as_slice()) {
        ("ret" | "nop", [""]) => op.to_string(),
        (
            "b" | "b.eq" | "b.ne" | "b.lo" | "b.hs" | "b.ls" | "b.hi" | "b.lt" | "b.gt" | "b.ge"
            | "b.le",
            [label],
        ) => format!("{op} #{}", distance(label)?),
        ("cbz" | "cbnz", [a, label]) => format!("{op} {}, #{}", reg(a, false)?, distance(label)?),
        ("adr", [a, dest]) => {
            let (label, delta) = match dest.find(['+', '-']) {
                Some(i) => (
                    &dest[..i],
                    dest[i..]
                        .parse::<i32>()
                        .map_err(|_| "expected label with signed byte displacement")?,
                ),
                None => (*dest, 0),
            };
            let n = distance(label)? + i64::from(delta);
            if !(-1048576..1048576).contains(&n) {
                return Err("adr displacement out of range".into());
            }
            format!("adr {}, #{n}", reg(a, true)?)
        }
        ("br", [a, first, rest @ ..]) => {
            for dest in std::iter::once(first).chain(rest) {
                let pcs = if let Some(family) = dest.strip_suffix("[*]") {
                    super::expand::family(labels, family)?
                } else {
                    vec![target(dest)?]
                };
                for n in pcs {
                    if targets.contains(&n) {
                        return Err("duplicate dispatch target".into());
                    }
                    targets.push(n);
                }
            }
            targets.sort_unstable();
            format!("br {}", reg(a, true)?)
        }
        (
            "umaddl" | "add" | "sub" | "adds" | "subs" | "cmp" | "ccmp" | "csel" | "csneg" | "cset" | "cinc"
            | "mov" | "movz" | "movk" | "movn" | "and" | "orr" | "eor" | "bic" | "lsr" | "lsl"
            | "clz" | "ldp" | "stp" | "ldr" | "ldrb" | "str" | "ldur" | "stur" | "dup" | "ins"
            | "movi" | "mla" | "ext" | "sxtl" | "sxtl2" | "umov" | "tst" | "neg" | "ubfx" | "fmov"
            | "addp" | "addv" | "trn1" | "trn2" | "tbl" | "uaddlp" | "cmhi" | "cmhs",
            _,
        ) => {
            // Single closed operation. No assembly expressions, names,
            // directives, separators, relocations or textual substitution.
            let mut normalized = String::from(op);
            normalized.push(' ');
            let mut rest = args;
            while !rest.is_empty() {
                let c = rest.as_bytes()[0];
                if b" ,[]{}".contains(&c) {
                    normalized.push(c as char);
                    rest = &rest[1..];
                    continue;
                }
                let end = rest
                    .find([' ', ',', '[', ']', '{', '}'])
                    .unwrap_or(rest.len());
                let token = &rest[..end];
                rest = &rest[end..];
                if let Some(n) = token.strip_prefix('#') {
                    let digits = n.strip_prefix('-').unwrap_or(n);
                    let value = if let Some(hex) = digits.strip_prefix("0x") {
                        u64::from_str_radix(hex, 16)
                    } else {
                        digits.parse::<u64>()
                    }
                    .map_err(|_| format!("invalid immediate {token}"))?;
                    normalized.push('#');
                    if n.starts_with('-') {
                        normalized.push('-')
                    }
                    normalized.push_str(&value.to_string());
                } else if matches!(
                    token,
                    "lsl"
                        | "lsr"
                        | "uxtw"
                        | "eq"
                        | "ne"
                        | "hs"
                        | "lo"
                        | "ls"
                        | "hi"
                        | "lt"
                        | "le"
                        | "ge"
                        | "gt"
                        | "xzr"
                        | "wzr"
                ) || token.len() == 1 && c.is_ascii_digit() && normalized.ends_with('[')
                {
                    normalized.push_str(token)
                } else {
                    let (base, shape) = token.split_once('.').unwrap_or((token, ""));
                    if !matches!(c, b'x' | b'w' | b's' | b'd' | b'q' | b'v')
                        || base.len() < 2
                        || !base.as_bytes()[1..].iter().all(u8::is_ascii_digit)
                        || !matches!(
                            shape,
                            "" | "4s" | "2d" | "16b" | "8b" | "4h" | "8h" | "s" | "d"
                        )
                        || token.ends_with('.')
                    {
                        return Err(format!("unexpected machine operand {token}"));
                    }
                    normalized.push_str(token)
                }
            }
            normalized
        }
        _ => return Err(format!("unsupported instruction or operands for {op}")),
    };
    Ok(Row {
        line,
        iteration: None,
        inline: vec![],
        text,
        targets,
    })
}

impl<'a> Plan<'a> {
    pub fn parse(source: &'a str) -> Result<Self> {
        Self::parse_in(source, None)
    }

    pub fn parse_in(source: &'a str, module: Option<&'a IrModule>) -> Result<Self> {
        Self::variant(source, module, 0)
    }

    fn variant(source: &'a str, module: Option<&'a IrModule>, mask: usize) -> Result<Self> {
        let (body, registers) = Body::parse_procedure(source, true, module, mask, false)?;
        let convention = registers.map(registers::Convention::parse).transpose()?;
        if convention.is_some() && !body.placements.is_empty() {
            return Err("record placement assumes the public ABI".into());
        }
        let clobber = clobbers(body.declared)?;
        let rows = body
            .rows
            .iter()
            .enumerate()
            .map(|(pc, raw)| {
                let line = raw.line;
                let mut parsed =
                    row(&raw.text, line, pc, &body.labels).map_err(|e| raw.error(&e))?;
                parsed.inline = raw
                    .calls
                    .iter()
                    .rev()
                    .map(|c| (c.name.to_owned(), c.call, c.definition))
                    .collect();
                parsed.iteration = raw.at.map(|(_, k)| k);
                Ok(parsed)
            })
            .collect::<Result<_>>()?;
        Ok(Self {
            source,
            module,
            body,
            convention,
            rows,
            clobber,
        })
    }
    pub fn registers(&self) -> Option<&str> {
        self.convention.as_ref().map(|c| c.text)
    }
    pub fn choices(&self) -> &[(usize, bool)] {
        &self.body.choices
    }
    pub fn placements(&self) -> &[super::Placement<'a>] {
        &self.body.placements
    }
    pub fn name(&self) -> &str {
        self.body.name
    }
    pub fn align(&self) -> u32 {
        self.body.align
    }
    // @ref LLP 0049.019.005#first-eligible-visit — expose the existing
    // post-expansion positions, including aliases, in stable name order.
    pub fn named_labels(&self) -> impl ExactSizeIterator<Item = (&str, usize)> {
        self.body.labels.iter().map(|(k, &pc)| (k.as_str(), pc))
    }
    pub fn labels(&self) -> Vec<usize> {
        let mut pcs = self.body.labels.values().copied().collect::<Vec<_>>();
        pcs.sort_unstable();
        pcs.dedup();
        pcs
    }
    pub fn declared(&self) -> Vec<String> {
        names(self.clobber)
    }
    // @ref LLP 0049.019.004#connect-the-portable-loop — keep the numeric
    // clobber domains separate. A W write clobbers the full X register.
    pub fn declared_frame(&self) -> (Vec<usize>, Vec<usize>, bool) {
        let bank = |base: usize| {
            (0..32)
                .filter(|&i| self.clobber & (1 << (base + i)) != 0)
                .collect()
        };
        (bank(0), bank(V), self.clobber & (1 << FLAGS) != 0)
    }
    pub fn connections(&self, pc: usize) -> impl Iterator<Item = &super::expand::Connection<'a>> {
        self.body.rows[pc].connections()
    }
    pub fn rows(&self) -> &[Row] {
        &self.rows
    }
    // This produces obligations, never authority to select or execute.
    // A requested scalar replay must discharge every symbolic branch.
    pub fn obligations(&self, m: &IrModule, stage: &Path, symbolic: bool) -> Result<Inspection> {
        if self.convention.is_some() && symbolic {
            return Err("private registers require separate physical proof".into());
        }
        if self.convention.is_some()
            && (m.has_errors() || !self.module.is_some_and(|bound| std::ptr::eq(bound, m)))
        {
            return Err("private registers require the same checked K module".into());
        }
        if !self.placements().is_empty() && !self.module.is_some_and(|bound| std::ptr::eq(bound, m))
        {
            return Err("placed entry requires the same checked K module".into());
        }
        // @ref LLP 0050.001.008#checking-both-choices
        // Only the natural expansion can leave this method. Use the
        // same declarations and checked module in each hypothetical arm.
        let mut variants = Vec::new();
        for mask in 1..(1 << self.choices().len()) {
            variants.push(
                Self::variant(self.source, self.module, mask)
                    .map_err(|err| self.explain(mask, err))?,
            );
        }
        // Rows are closed instructions with numeric PC-relative
        // displacements. Assemble once. Decode each slice at its own PCs.
        let words = encode(stage, self, &variants)?;
        let (actual, mut rest) = words.split_at(self.rows.len());
        let (effects, checked) = self.check(m, actual, symbolic)?;
        let mut scalar_crosschecks = vec![checked];
        for (index, other) in variants.iter().enumerate() {
            let (trial, tail) = rest.split_at(other.rows.len());
            let (report, checked) = other
                .check(m, trial, symbolic)
                .map_err(|err| self.explain(index + 1, err))?;
            if report.iter().any(|e| e.needs_scalar_proof) {
                return Err(self.explain(index + 1, "alternative requires scalar proof".into()));
            }
            scalar_crosschecks.push(checked);
            rest = tail;
        }
        Ok(Inspection {
            words: actual.to_vec(),
            effects,
            scalar_crosschecks,
        })
    }

    fn explain(&self, mask: usize, err: String) -> String {
        if mask == 0 {
            return err;
        }
        let lines = self
            .choices()
            .iter()
            .enumerate()
            .filter(|(i, _)| mask & (1 << i) != 0)
            .map(|(_, (line, _))| line.to_string())
            .collect::<Vec<_>>();
        format!(
            "layout alternative flipping lines {}: {err}",
            lines.join(",")
        )
    }

    fn check(&self, m: &IrModule, words: &[u32], symbolic: bool) -> Result<(Vec<Effects>, bool)> {
        if words.len() != self.rows.len() {
            return Err("expected one word per instruction".into());
        }
        // The proof front end may decline an entire loop. Still
        // cross-check every shared operand form at its real position.
        for (pc, raw) in self.body.rows.iter().enumerate() {
            let (line, text) = (raw.line, raw.text.as_str());
            if let Ok((_, expected, _)) = super::instruction(text, pc, &self.body.labels)
                && words[pc] != expected
            {
                return Err(format!(
                    "machine line {line}: inspection and proof encoders disagree"
                ));
            }
        }
        let scalar = if self.choices().is_empty() {
            Entry::parse_in(self.source, self.module)
        } else {
            Entry::encode_body(&self.body)
        };
        if let Ok(other) = &scalar
            && other.words != words
        {
            return Err("inspection and proof encoders disagree".into());
        }
        let report = flow::analyze(self, m, words, symbolic)?;
        // @ref LLP 0049.019.005#revision — enforce each local contract
        // after decoding. Entry-level clobbers alone are too permissive.
        let mut helpers = super::expand::FrameCheck::default();
        for (pc, (raw, e)) in self.body.rows.iter().zip(&report).enumerate() {
            raw.direct
                .check(e.reads, e.writes)
                .map_err(|e| raw.error(&e))?;
            if raw.calls.is_empty() {
                continue;
            }
            match (raw.direct.exit, e.edges.as_slice()) {
                (None, [next]) if *next == pc + 1 => (),
                (Some(exit), [_, next]) if exit.conditional && *next == pc + 1 => (),
                (Some(exit), [_]) if !exit.conditional => (),
                _ => return Err(raw.error("unexpected control transfer in inline helper")),
            }
            let stores = e
                .access
                .as_ref()
                .filter(|a| a.store)
                .map_or(0, |a| 1 << a.base);
            helpers
                .step(
                    &raw.calls,
                    raw.direct.exit.is_some(),
                    super::expand::Use {
                        reads: e.reads,
                        writes: e.writes,
                        stores,
                    },
                )
                .map_err(|s| raw.error(&s))?;
        }
        helpers.finish()?;
        super::expand::check_results(
            &self.body.rows,
            report.iter().map(|e| (e.writes, e.edges.as_slice())),
        )?;
        Ok((report, scalar.is_ok()))
    }
}

fn encode(stage: &Path, plan: &Plan, variants: &[Plan]) -> Result<Vec<u32>> {
    let rows = std::iter::once(plan)
        .chain(variants)
        .enumerate()
        .flat_map(|(i, p)| p.rows.iter().map(move |r| (i, r)))
        .collect::<Vec<_>>();
    encode_rows(stage, &rows, |i, msg| plan.explain(i, msg))
}

fn encode_rows(
    stage: &Path,
    rows: &[(usize, &Row)],
    explain: impl Fn(usize, String) -> String,
) -> Result<Vec<u32>> {
    let path = stage.join("rows.s");
    let mut input = String::new();
    for (_, row) in rows {
        writeln!(input, "{}", row.text).unwrap()
    }
    std::fs::File::create_new(&path)
        .and_then(|mut f| std::io::Write::write_all(&mut f, input.as_bytes()))
        .map_err(|e| e.to_string())?;
    let o = Command::new("llvm-mc")
        .args([
            "-triple=arm64-apple-darwin",
            "--show-encoding",
            "--fatal-warnings",
        ])
        .arg(&path)
        .output()
        .map_err(|e| format!("llvm-mc: {e}"))?;
    if !o.status.success() || !o.stderr.is_empty() {
        let diag = String::from_utf8_lossy(&o.stderr);
        let line = diag
            .split(':')
            .nth(1)
            .and_then(|s| s.parse::<usize>().ok())
            .and_then(|i| rows.get(i.checked_sub(1)?))
            .map(|&(index, r)| {
                let mut message = match r.iteration {
                    Some(k) => format!("machine line {} (iteration {k}): ", r.line),
                    None => format!("machine line {}: ", r.line),
                };
                for (name, site, _) in &r.inline {
                    message.push_str(&format!("{name} called at {site}: "));
                }
                explain(index, message)
            })
            .unwrap_or_default();
        return Err(format!(
            "{line}llvm-mc: {}",
            diag.lines().next().unwrap_or("encoding failed")
        ));
    }
    let listing = String::from_utf8(o.stdout).map_err(|_| "non-text llvm-mc output")?;
    let mut words = vec![];
    for line in listing.lines().map(str::trim) {
        if line.is_empty() || line.starts_with(';') || line == ".text" {
            continue;
        }
        let bytes = line
            .split_once("encoding: [")
            .and_then(|(_, s)| s.strip_suffix(']'))
            .ok_or_else(|| format!("expected concrete encoding, saw {line}"))?;
        let bytes = bytes
            .split(',')
            .map(|s| {
                s.trim()
                    .strip_prefix("0x")
                    .and_then(|h| u8::from_str_radix(h, 16).ok())
                    .ok_or("expected fixed instruction bytes")
            })
            .collect::<std::result::Result<Vec<_>, _>>()?;
        words.push(u32::from_le_bytes(
            bytes.try_into().map_err(|_| "expected 4 bytes")?,
        ));
    }
    if words.len() != rows.len() {
        return Err("expected one word per instruction".into());
    }
    Ok(words)
}
