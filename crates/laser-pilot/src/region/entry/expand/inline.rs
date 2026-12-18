//! @ref LLP 0049.019.005#revision — lexical, finite helpers. The only
//! substitutions are whole register operands and checked integer arguments.
use super::{Bindings, Line, Raw, Result, arm, expr, identifier, register, variable};
use expr::Constants;
use std::collections::{BTreeMap, BTreeSet};

mod effect;
use effect::{Flags, Frame};
pub use effect::{FrameCheck, Site, Use};

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Read,
    Edit,
    Out,
    Store,
}

fn mode(text: &str) -> (Mode, &str) {
    if let Some(name) = text.strip_prefix("edit ") {
        (Mode::Edit, name.trim())
    } else if let Some(name) = text.strip_prefix("out ") {
        (Mode::Out, name.trim())
    } else if let Some(name) = text.strip_prefix("stores ") {
        (Mode::Store, name.trim())
    } else {
        (Mode::Read, text)
    }
}

fn name_ok(name: &str) -> bool {
    variable(name)
        && !matches!(
            name,
            "fn" | "inline" | "edit" | "stores" | "out" | "sets" | "clobber" | "const"
        )
}

struct Param<'a> {
    name: &'a str,
    mode: Mode,
    class: &'a str,
}
struct Helper<'a> {
    line: usize,
    params: Vec<Param<'a>>,
    flags: Flags,
    indent: usize,
    cost: usize,
    body: Vec<Raw<'a>>,
}

#[derive(Default)]
pub(super) struct Helpers<'a> {
    defs: BTreeMap<&'a str, Helper<'a>>,
    used: BTreeSet<usize>,
}

pub(super) struct Output<'a> {
    pub lines: Vec<Line<'a>>,
    bytes: usize,
    instructions: usize,
    work: usize,
    calls: usize,
}

impl<'a> Output<'a> {
    pub fn new(instructions: usize) -> Self {
        Self {
            lines: vec![],
            bytes: 262144,
            instructions,
            work: 1048576,
            calls: 16384,
        }
    }
    pub(super) fn charge(&mut self, cost: usize) -> Result<()> {
        self.work = self
            .work
            .checked_sub(cost)
            .ok_or("excessive machine expansion work")?;
        Ok(())
    }
    pub fn push(&mut self, line: usize, text: String, at: Option<(&'a str, u32)>) -> Result<()> {
        if !text.ends_with(':') && !text.starts_with("align ") {
            self.instructions = self
                .instructions
                .checked_sub(1)
                .ok_or("expanded instruction limit exceeded")?;
        }
        self.bytes = self
            .bytes
            .checked_sub(text.len() + 1)
            .ok_or("expanded entry exceeds 256 KiB")?;
        self.lines.push(Line {
            line,
            text,
            at,
            calls: vec![],
        });
        Ok(())
    }
}

pub(super) fn called(text: &str) -> Option<&str> {
    let (name, _) = text.split_once('(')?;
    identifier(name).then_some(name)
}

fn arguments<'a>(name: &str, text: &'a str) -> Result<&'a str> {
    text.strip_prefix(name)
        .and_then(|s| s.strip_prefix('('))
        .and_then(|s| s.strip_suffix(')'))
        .ok_or_else(|| format!("expected {name}(...)"))
}

impl<'a> Helpers<'a> {
    pub fn empty(&self) -> bool {
        self.defs.is_empty()
    }
    pub fn has(&self, key: &str) -> bool {
        self.defs.contains_key(key)
    }
    pub fn finish(&self) -> Result<()> {
        for (name, def) in &self.defs {
            if !self.used.contains(&def.line) {
                return Err(format!(
                    "machine line {}: unused inline helper {name}",
                    def.line
                ));
            }
            for row in &def.body {
                if !row.text.starts_with("comptime if ")
                    && row.text != "else:"
                    && !self.used.contains(&row.line)
                {
                    return Err(format!(
                        "machine line {}: uninstantiated arm in inline helper {name}",
                        row.line
                    ));
                }
            }
        }
        Ok(())
    }
    pub fn define(
        &mut self,
        line: usize,
        head: &'a str,
        body: &[Raw<'a>],
        outer: &Bindings,
    ) -> Result<()> {
        let head = head.strip_suffix(':').ok_or("expected : after inline fn")?;
        let name = called(head).ok_or("expected inline fn name(parameters):")?;
        if !name_ok(name) || name.len() > 64 || self.has(name) || outer.contains_key(name) {
            return Err(format!("invalid or duplicate inline helper {name}"));
        }
        let mut params = Vec::new();
        let mut seen = BTreeSet::new();
        for field in arguments(name, head)?.split(',') {
            let (key, class) = field.split_once(':').ok_or("expected parameter:class")?;
            let (mode, key) = mode(key.trim());
            let class = class.trim();
            if !name_ok(key) || !seen.insert(key) || key == name || self.has(key) {
                return Err(format!("invalid or duplicate inline parameter {key}"));
            }
            if !matches!(class, "x" | "w" | "v" | "q" | "s" | "d" | "const")
                || mode == Mode::Store && class != "x"
                || class == "const" && mode != Mode::Read
            {
                return Err(format!("invalid class for inline parameter {key}"));
            }
            params.push(Param {
                name: key,
                mode,
                class,
            });
        }
        let indent = body.first().ok_or("empty inline helper")?.indent;
        let (flags, body) = match body {
            [r, rest @ ..] if r.text == "clobber nzcv" => (Flags::Clobber, rest),
            [r, rest @ ..] if r.text == "sets nzcv" => (Flags::Set, rest),
            _ => (Flags::Preserve, body),
        };
        if body.is_empty() {
            return Err("empty inline helper".into());
        }
        for row in body {
            if let Some(callee) = called(row.text) {
                if !self.has(callee) {
                    return Err(format!(
                        "line {}: expected earlier inline helper {callee}",
                        row.line
                    ));
                }
            } else if !row.text.starts_with("comptime if ") && row.text != "else:" {
                let op = row.text.split_whitespace().next().unwrap_or("");
                if row.text.contains(':')
                    || !identifier(op)
                    || matches!(
                        op,
                        "b" | "br"
                            | "ret"
                            | "cbz"
                            | "cbnz"
                            | "adr"
                            | "align"
                            | "clobber"
                            | "sets"
                            | "bind"
                            | "comptime"
                            | "inline"
                    )
                {
                    return Err(format!(
                        "line {}: expected straight-line instruction",
                        row.line
                    ));
                }
            }
        }
        self.defs.insert(
            name,
            Helper {
                line,
                params,
                flags,
                indent,
                cost: head.len() + body.iter().map(|r| r.text.len() + 1).sum::<usize>(),
                body: body.to_vec(),
            },
        );
        Ok(())
    }

    pub fn invoke(
        &mut self,
        name: &'a str,
        row: &Raw<'a>,
        at: Option<(&'a str, u32)>,
        bindings: &Bindings<'a>,
        out: &mut Output<'a>,
    ) -> Result<()> {
        let constants = at.into_iter().map(|(k, n)| (k, i64::from(n))).collect();
        let mut expansion = Expansion {
            defs: &self.defs,
            used: &mut self.used,
            out,
            at,
        };
        expansion.call(name, row, bindings, &constants, 0)
    }
}

struct Expansion<'b, 'a> {
    defs: &'b BTreeMap<&'a str, Helper<'a>>,
    used: &'b mut BTreeSet<usize>,
    out: &'b mut Output<'a>,
    at: Option<(&'a str, u32)>,
}

impl<'a> Expansion<'_, 'a> {
    fn call(
        &mut self,
        name: &'a str,
        call: &Raw<'a>,
        regs: &Bindings<'a>,
        values: &Constants,
        depth: usize,
    ) -> Result<()> {
        let def = self
            .defs
            .get(name)
            .ok_or_else(|| format!("unknown inline helper {name}"))?;
        if depth >= 12 {
            return Err("inline depth exceeds 12".into());
        }
        self.out.calls = self
            .out
            .calls
            .checked_sub(1)
            .ok_or("too many inline calls")?;
        self.out.charge(def.cost + call.text.len())?;
        self.used.insert(def.line);
        let (local, constants, frame) =
            def.bind(arguments(name, call.text)?, regs, values, depth == 0)?;
        let start = self.out.lines.len();
        let mut tail = def.body.as_slice();
        while let [r, rest @ ..] = tail {
            if r.indent != def.indent || r.text == "else:" {
                return Err(format!(
                    "line {}: unexpected inline indentation or else",
                    r.line
                ));
            }
            tail = rest;
            let selected = if let Some(test) = r.text.strip_prefix("comptime if ") {
                arm(r, test, &mut tail, |key| constants.get(key).copied(), true)?
            } else {
                std::slice::from_ref(r)
            };
            for row in selected {
                self.used.insert(row.line);
                let result = if let Some(inner) = called(row.text) {
                    self.call(inner, row, &local, &constants, depth + 1)
                } else {
                    instruction(row.text, &local, &constants)
                        .and_then(|text| self.out.push(row.line, text, self.at))
                };
                result.map_err(|e| format!("in {name} at line {}: {e}", row.line))?;
            }
        }
        let n = self.out.lines.len() - start;
        for (i, row) in self.out.lines[start..].iter_mut().enumerate() {
            row.calls.push(Site {
                name,
                definition: def.line,
                call: call.line,
                first: i == 0,
                last: i + 1 == n,
                frame,
            });
        }
        Ok(())
    }
}

impl<'a> Helper<'a> {
    fn bind(
        &self,
        args: &'a str,
        regs: &Bindings<'a>,
        values: &Constants,
        top: bool,
    ) -> Result<(Bindings<'a>, Constants<'a>, Frame)> {
        let mut frame = Frame::new(self.flags);
        let mut local = Bindings::new();
        let mut constants = Constants::new();
        // These are closed arithmetic constants. Labels and layout
        // operators belong only to the entry, never to helper arguments.
        if args.contains("stride(") {
            return Err("inline arguments cannot use layout operators".into());
        }
        let mut args = args.split(',');
        for p in &self.params {
            let (key, arg) = args
                .next()
                .and_then(|a| a.split_once(':'))
                .ok_or_else(|| format!("expected named argument {}", p.name))?;
            let (actual, key) = mode(key.trim());
            if key != p.name || actual != p.mode {
                return Err(format!(
                    "expected inline argument {} with its declared mode",
                    p.name
                ));
            }
            let arg = arg.trim();
            if p.class == "const" {
                constants.insert(p.name, expr::constant(arg, values)?);
            } else {
                let r = regs
                    .get(arg)
                    .copied()
                    .or_else(|| top.then_some(arg))
                    .ok_or_else(|| format!("unknown register argument {arg}"))?;
                let (vector, index) =
                    register(r).ok_or_else(|| format!("invalid register argument {arg}"))?;
                if !r.starts_with(p.class) {
                    return Err(format!("expected {} register for {}", p.class, p.name));
                }
                let slot = 1u128 << (index + if vector { 32 } else { 0 });
                frame
                    .bind(slot, p.mode)
                    .map_err(|e| format!("{e} at {}={r}", p.name))?;
                local.insert(p.name, r);
            }
        }
        if args.next().is_some() {
            return Err("extra inline argument".into());
        }
        Ok((local, constants, frame))
    }
}

// Parse operand tokens after reducing immediates in the closed constant
// environment. Width suffixes, condition codes and zero are not bindings.
fn instruction(text: &str, regs: &Bindings, values: &Constants) -> Result<String> {
    let text = expr::resolve_with(text, None, &Default::default(), Some(values))?;
    let Some((op, args)) = text.split_once(char::is_whitespace) else {
        return Ok(text);
    };
    let mut out = format!("{op} ");
    let mut rest = args;
    while !rest.is_empty() {
        let c = rest.as_bytes()[0];
        if b", []{}\t".contains(&c) {
            out.push(c as char);
            rest = &rest[1..];
            continue;
        }
        let end = rest
            .find([',', ' ', '[', ']', '{', '}', '\t'])
            .unwrap_or(rest.len());
        let token = &rest[..end];
        rest = &rest[end..];
        if token.starts_with('#')
            || matches!(
                token,
                "eq" | "ne"
                    | "hs"
                    | "lo"
                    | "ls"
                    | "hi"
                    | "lt"
                    | "le"
                    | "ge"
                    | "gt"
                    | "lsl"
                    | "lsr"
                    | "uxtw"
                    | "xzr"
                    | "wzr"
            )
            || out.ends_with('[') && token.bytes().all(|b| b.is_ascii_digit())
        {
            out.push_str(token);
        } else {
            let (key, suffix) = token.split_at(token.find('.').unwrap_or(token.len()));
            let reg = regs
                .get(key)
                .ok_or_else(|| format!("unbound inline operand {key}"))?;
            out.push_str(reg);
            out.push_str(suffix);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
