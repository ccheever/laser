//! @ref LLP 0049.019.004#writing-the-blocks — finite construction of
//! ordinary rows. Keep layout, instruction parsing and proof downstream.
use super::{Labels, Placement, Result, identifier};
use std::collections::BTreeMap;
mod expr;
mod inline;
pub(super) use inline::{Connection, FrameCheck, Use, check_results, layout};

pub(super) struct Line<'a> {
    pub line: usize,
    pub text: String,
    pub at: Option<(&'a str, u32)>,
    pub calls: Vec<inline::Site<'a>>,
    pub direct: inline::Direct<'a>,
    pub layout_arm: bool,
}

impl<'a> Line<'a> {
    pub fn connections(&self) -> impl Iterator<Item = &Connection<'a>> {
        self.direct
            .inputs
            .iter()
            .chain(self.calls.iter().flat_map(|site| &site.connections))
    }
    pub fn error(&self, e: &str) -> String {
        let mut message = format!("machine line {}", self.line);
        if let Some((name, k)) = self.at {
            message.push_str(&format!(" ({name}={k})"));
        }
        for call in &self.calls {
            message.push_str(&format!(" in {} called at {}", call.name, call.call));
        }
        format!("{message}: {e}")
    }

    pub fn resolve(&mut self, labels: &Labels, places: &[Placement]) -> Result<()> {
        if self.text.contains('(') {
            self.text = expr::resolve_with(&self.text, self.at, labels, None, places)
                .map_err(|e| self.error(&e))?;
        }
        Ok(())
    }
}

pub(super) fn family(labels: &Labels, name: &str) -> Result<Vec<usize>> {
    let prefix = format!("{name}[");
    let mut pcs = labels
        .range(prefix.clone()..)
        .take_while(|(k, _)| k.starts_with(&prefix))
        .map(|(_, pc)| *pc)
        .collect::<Vec<_>>();
    if !identifier(name) || pcs.is_empty() {
        return Err(format!("unknown label family {name}"));
    }
    pcs.sort_unstable();
    Ok(pcs)
}

type Bindings<'a> = BTreeMap<&'a str, &'a str>;

fn register(s: &str) -> Option<(bool, u32)> {
    let (kind, n) = s.split_at_checked(1)?;
    let id = n.parse::<u32>().ok()?;
    if n != id.to_string() {
        return None;
    }
    match kind {
        "w" | "x" if id <= 17 => Some((false, id)),
        "v" | "q" | "s" | "d" if matches!(id,0..=7|16..=31) => Some((true, id)),
        _ => None,
    }
}

// @ref LLP 0049.017.012.000#four-word-registers-at-the-cut
// A condition token must survive register substitution verbatim.
fn condition(s: &str) -> bool {
    matches!(
        s,
        "eq" | "ne" | "hs" | "lo" | "ls" | "hi" | "lt" | "le" | "ge" | "gt"
    )
}

fn variable(s: &str) -> bool {
    identifier(s)
        && !condition(s)
        && !matches!(
            s,
            "xzr"
                | "wzr"
                | "sp"
                | "nzcv"
                | "lsl"
                | "lsr"
                | "uxtw"
                | "entry"
                | "log2"
                | "stride"
                | "comptime"
                | "bind"
                | "else"
        )
        && !(s.starts_with(['v', 'q', 's', 'd', 'x', 'w'])
            && s.len() > 1
            && s[1..].bytes().all(|b| b.is_ascii_digit()))
}

fn bind<'a>(map: &mut Bindings<'a>, pairs: &'a str) -> Result<()> {
    for pair in pairs.split(',') {
        let (key, value) = pair.split_once('=').ok_or("expected bind name=xN")?;
        let (name, reg) = (key.trim(), value.trim());
        let slot = register(reg).ok_or_else(|| format!("invalid bind register {reg}"))?;
        if !variable(name)
            || map.contains_key(name)
            || map.values().any(|r| register(r) == Some(slot))
        {
            return Err(format!(
                "reserved, duplicate or overlapping bind {name}={reg}"
            ));
        }
        map.insert(name, reg);
    }
    Ok(())
}

#[derive(Clone, Copy)]
struct Raw<'a> {
    line: usize,
    indent: usize,
    text: &'a str,
}

fn instruction(s: &str, map: &Bindings, operands: &mut inline::Operands) -> Result<String> {
    let Some((op, args)) = s.split_once(char::is_whitespace) else {
        return Ok(s.to_owned());
    };
    // A branch label never occupies a register operand, even if its
    // spelling would otherwise match a binding. Keep layout expressions
    // in the label namespace and arrangement suffixes in the ISA.
    if matches!(op, "b" | "bl" | "align") || op.starts_with("b.") {
        return Ok(s.to_owned());
    }
    let (mut rest, suffix) = if matches!(op, "adr" | "br" | "cbz" | "cbnz") {
        args.split_at(args.find(',').unwrap_or(args.len()))
    } else {
        (args, "")
    };
    let mut out = format!("{op} ");
    let mut depth = 0usize;
    while let Some(c) = rest.chars().next() {
        if c.is_ascii_alphanumeric() || c == '_' {
            let n = rest
                .find(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                .unwrap_or(rest.len());
            let (token, tail) = rest.split_at(n);
            if depth == 0 && !out.ends_with(['.', '#']) {
                let ordinary = map.get(token).copied().unwrap_or(token);
                out.push_str(operands.resolve(token, Some(ordinary))?.unwrap_or(token));
            } else {
                out.push_str(token);
            }
            rest = tail;
        } else {
            if c == '(' {
                depth += 1;
            }
            if c == ')' {
                depth = depth.saturating_sub(1);
            }
            out.push(c);
            rest = &rest[c.len_utf8()..];
        }
    }
    out.push_str(suffix);
    Ok(out)
}

const OPS: [&str; 6] = ["<=", ">=", "==", "!=", "<", ">"];

fn compare(left: i64, op: &str, right: i64) -> Result<bool> {
    Ok(match op {
        "<=" => left <= right,
        ">=" => left >= right,
        "==" => left == right,
        "!=" => left != right,
        "<" => left < right,
        ">" => left > right,
        _ => return Err("expected comparison in comptime if".into()),
    })
}

// Both loop indices and helper constants use the same one-level suites.
fn arm<'r, 'a>(
    row: &Raw,
    test: &str,
    tail: &mut &'r [Raw<'a>],
    lookup: impl FnOnce(&str) -> Option<i64>,
    helper: bool,
) -> Result<&'r [Raw<'a>]> {
    let cond = test
        .strip_suffix(':')
        .ok_or("expected : after comptime if")?;
    let i = cond
        .find(['<', '>', '!', '='])
        .ok_or("expected comparison in comptime if")?;
    let left = lookup(cond[..i].trim()).ok_or("expected current constant in comptime if")?;
    let cond = &cond[i..];
    let op = OPS
        .into_iter()
        .find(|op| cond.starts_with(op))
        .unwrap_or("");
    let rhs = cond[op.len()..].trim();
    let right = if helper {
        rhs.parse::<i64>().ok()
    } else {
        rhs.parse::<u32>().ok().map(i64::from)
    }
    .ok_or("invalid comptime comparison bound")?;
    let yes = compare(left, op, right)?;
    suites(row, tail, yes, helper, false)
}

fn suites<'r, 'a>(
    row: &Raw,
    tail: &mut &'r [Raw<'a>],
    yes: bool,
    helper: bool,
    layout: bool,
) -> Result<&'r [Raw<'a>]> {
    let len = |xs: &[Raw]| xs.iter().take_while(|x| x.indent > row.indent).count();
    let (positive, following) = tail.split_at(len(tail));
    let (negative, following) = match following {
        [r, rest @ ..] if r.indent == row.indent && r.text == "else:" => {
            let pair = rest.split_at(len(rest));
            if pair.0.is_empty() {
                return Err("empty comptime arm".into());
            }
            pair
        }
        _ if layout => (&following[..0], following),
        [] => return Err("expected else:".into()),
        _ => return Err("expected matching comptime else:".into()),
    };
    if positive.is_empty() {
        return Err("empty comptime arm".into());
    }
    if positive
        .iter()
        .chain(negative)
        .any(|r| r.text.starts_with("comptime ") || r.text == "else:")
    {
        return Err("unexpected nested comptime condition".into());
    }
    if helper
        && positive
            .iter()
            .chain(negative)
            .any(|r| r.indent != positive[0].indent)
    {
        return Err("inconsistent inline arm indentation".into());
    }
    if layout {
        if let Some(next) = following.first()
            && next.indent == row.indent
            && next.text.ends_with(':')
            && !next.text.starts_with("comptime ")
        {
            return Err(format!(
                "expected else: or dedented label on line {}",
                next.line
            ));
        }
        for r in positive.iter().chain(negative) {
            let op = r.text.split_whitespace().next().unwrap_or("");
            if r.indent != positive[0].indent
                || r.text.ends_with(':')
                || matches!(op, "bind" | "align")
                || !matches!(
                    inline::action(r.text)?,
                    inline::Action::Instruction(_, None)
                )
            {
                return Err(format!(
                    "expected ordinary instruction in layout arm on line {}",
                    r.line
                ));
            }
        }
    }
    *tail = following;
    Ok(if yes { positive } else { negative })
}

struct Builder<'a, 'p> {
    places: &'p [Placement<'a>],
    bindings: Bindings<'a>,
    helpers: inline::Helpers<'a>,
    output: inline::Output<'a>,
}

impl<'a> Builder<'a, '_> {
    fn emit(
        &mut self,
        raw: &Raw<'a>,
        at: Option<(&'a str, u32)>,
        results: &mut inline::Results<'a>,
    ) -> Result<()> {
        let inline::Action::Instruction(s, capture) = inline::action(raw.text)? else {
            return self.helpers.invoke(
                raw,
                results,
                at,
                &self.bindings,
                &mut self.output,
                self.places,
            );
        };
        let mut operands = inline::Operands::new(s, raw.line, results);
        let index = |text: &str| {
            if let Some((var, n)) = at
                && text.len() >= var.len() + 2
            {
                // Only a label or a lane has a suffix [i]. A memory
                // operand [p] is never an iteration substitution.
                let pattern = format!("[{var}]");
                let mut out = String::new();
                let mut start = 0;
                for (pos, _) in text.match_indices(&pattern) {
                    if text[..pos].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_') {
                        out.push_str(&text[start..pos]);
                        out.push_str(&format!("[{n}]"));
                        start = pos + pattern.len();
                    }
                }
                out.push_str(&text[start..]);
                out
            } else {
                text.to_owned()
            }
        };
        let text = if let Some(key) = s.strip_suffix(':') {
            let name = if let Some((name, arg)) = key.split_once('[') {
                if at.is_none_or(|(v, _)| arg.strip_suffix(']') != Some(v)) {
                    return Err("expected label[iteration] in comptime for".into());
                }
                name
            } else {
                key
            };
            if !identifier(name)
                || self.helpers.has(name)
                || self.bindings.contains_key(name)
                || at.is_some_and(|(v, _)| name == v)
            {
                return Err(format!("invalid or shadowed machine label {name}"));
            }
            index(s)
        } else {
            if s.starts_with("bind ") || s.starts_with("comptime ") {
                return Err("misplaced machine declaration".into());
            }
            instruction(&index(s), &self.bindings, &mut operands)?
        };
        let constants = at.into_iter().map(|(v, k)| (v, i64::from(k))).collect();
        let direct = operands.finish(
            capture,
            s,
            &self.bindings,
            &constants,
            &self.helpers.defs,
            true,
            self.output.lines.len(),
        )?;
        self.output.push(raw.line, text, at, direct)
    }

    // @ref LLP 0050.001.008#checking-both-choices
    // Bind the condition before assigning PCs. Force every combination
    // separately during inspection. Never merge hypothetical rows.
    fn conditional<'r>(
        &mut self,
        row: &Raw,
        test: &str,
        tail: &mut &'r [Raw<'a>],
        results: &mut inline::Results<'a>,
        variant: usize,
        choices: &mut Vec<(usize, bool)>,
    ) -> Result<()> {
        if self.places.is_empty() || !self.output.lines.iter().any(|l| l.text == "entry:") {
            return Err("layout condition requires place and an entry block".into());
        }
        if choices.len() >= 3 {
            return Err("at most three procedure layout conditions".into());
        }
        let yes = expr::condition(test, self.places)? ^ (variant & (1 << choices.len()) != 0);
        choices.push((row.line, yes));
        let body = *tail;
        let chosen = suites(row, tail, yes, false, true)?;
        self.output.charge(
            body[..body.len() - tail.len()]
                .iter()
                .map(|r| r.text.len() + 1)
                .sum(),
        )?;
        let start = self.output.lines.len();
        for r in chosen {
            self.emit(r, None, results)
                .map_err(|e| format!("line {}: {e}", r.line))?;
        }
        for line in &mut self.output.lines[start..] {
            line.layout_arm = true;
        }
        Ok(())
    }

    fn repeat(
        &mut self,
        head: &'a str,
        body: &[Raw<'a>],
        results: &mut inline::Results<'a>,
    ) -> Result<()> {
        let (var, range) = head
            .strip_suffix(':')
            .and_then(|s| s.split_once(" in "))
            .ok_or("expected comptime for i in lo..<hi:")?;
        if var.len() > 256 {
            return Err("iteration name exceeds 256 bytes".into());
        }
        if !variable(var)
            || self.bindings.contains_key(var)
            || self.helpers.has(var)
            || results.has(var)
            || body.is_empty()
        {
            return Err("empty comptime loop or invalid iteration name".into());
        }
        if body
            .iter()
            .any(|r| r.text.starts_with("comptime for ") || r.text.starts_with("bind "))
        {
            return Err("nested loops and bindings inside comptime for are unsupported".into());
        }
        let down = range.contains("..>");
        let (start, end) = range
            .split_once(if down { "..>" } else { "..<" })
            .ok_or("expected exclusive ..< or ..> range")?;
        let num = |s: &str| {
            s.trim()
                .parse::<u32>()
                .map_err(|_| "expected unsigned machine bound")
        };
        let (start, end) = (num(start)?, num(end)?);
        let count = start.abs_diff(end);
        if (start > end) != down || count == 0 || count as usize > 16384 / body.len() {
            return Err("empty, reversed or excessive comptime range".into());
        }
        // @ref LLP 0049.019.005#revision — include visited source,
        // even a long comparison that emits only one short instruction.
        let cost = body.iter().map(|r| r.text.len() + 1).sum::<usize>();
        self.output.charge(cost.saturating_mul(count as usize))?;
        for i in 0..count {
            let k = if down { start - i } else { start + i };
            results.begin_iteration(i as usize);
            let mut tail = body;
            while let [raw, rest @ ..] = tail {
                tail = rest;
                let mut emit = |this: &mut Self, r: &Raw<'a>| {
                    this.emit(r, Some((var, k)), results)
                        .map_err(|e| format!("line {} ({var}={k}): {e}", r.line))
                };
                if let Some(test) = raw.text.strip_prefix("comptime if ") {
                    let chosen = arm(
                        raw,
                        test,
                        &mut tail,
                        |key| (var == key).then_some(i64::from(k)),
                        false,
                    )?;
                    for r in chosen {
                        emit(self, r)?;
                    }
                } else {
                    if raw.text == "else:" {
                        return Err("unexpected else:".into());
                    }
                    emit(self, raw)?;
                }
            }
            results
                .end_iteration(i + 1 == count)
                .map_err(|e| format!("{var}={k}: {e}"))?;
        }
        Ok(())
    }
}

pub(super) fn prepare<'a>(
    lines: impl Iterator<Item = (usize, &'a str)>,
    max: usize,
    places: &[Placement<'a>],
    variant: usize,
    choices: &mut Vec<(usize, bool)>,
) -> Result<Vec<Line<'a>>> {
    let mut kind = None;
    let mut mixed = false;
    let mut raw = vec![];
    for (line, s) in lines {
        let text = s.trim_start();
        let indent = s.len() - text.len();
        if matches!(text.split_whitespace().next(), Some("bind" | "comptime"))
            && !text.starts_with("bind ")
            && !text.starts_with("comptime ")
        {
            return Err(format!(
                "machine line {line}: expected space after machine keyword"
            ));
        }
        for c in s[..indent].bytes() {
            mixed |= !matches!(c, b' ' | b'\t') || *kind.get_or_insert(c) != c;
        }
        raw.push(Raw { line, indent, text });
    }
    let structured = raw.iter().any(|r| {
        r.text.starts_with("comptime ")
            || r.text.starts_with("bind ")
            || r.text.starts_with("inline ")
            || r.text.starts_with("let ")
    });
    if structured {
        for r in &raw {
            if let Some(label) = r.text.strip_suffix(':')
                && (label == "stride" || label == "log2" || register(label).is_some())
            {
                return Err(format!("machine line {}: reserved label {label}", r.line));
            }
        }
    }
    if mixed && structured {
        return Err("use consistent tabs or spaces for comptime suites".into());
    }
    let mut b = Builder {
        places,
        bindings: Bindings::new(),
        helpers: inline::Helpers::default(),
        output: inline::Output::new(max),
    };
    let mut results = inline::Results::default();
    let mut tail = raw.as_slice();
    while let [r, rest @ ..] = tail {
        tail = rest;
        if structured && r.text == "else:" {
            return Err(format!("machine line {}: unexpected else:", r.line));
        }
        let result = if let Some(pairs) = r.text.strip_prefix("bind ")
            && b.output.lines.is_empty()
            && b.helpers.empty()
        {
            bind(&mut b.bindings, pairs)
        } else if let Some(head) = r.text.strip_prefix("inline fn ")
            && b.output.lines.is_empty()
        {
            let n = tail.iter().take_while(|x| x.indent > r.indent).count();
            let (body, following) = tail.split_at(n);
            tail = following;
            b.helpers.define(r.line, head, body, &b.bindings)
        } else if let Some(test) = r.text.strip_prefix("comptime if ") {
            b.conditional(r, test, &mut tail, &mut results, variant, choices)
        } else if let Some(head) = r.text.strip_prefix("comptime for ") {
            let n = tail.iter().take_while(|x| x.indent > r.indent).count();
            let (body, following) = tail.split_at(n);
            tail = following;
            b.repeat(head, body, &mut results)
        } else {
            b.emit(r, None, &mut results)
        };
        result.map_err(|e| format!("machine line {}: {e}", r.line))?;
    }
    results.finish()?;
    b.helpers.finish()?;
    Ok(b.output.lines)
}

#[cfg(test)]
mod tests {
    use super::super::{Body, Entry};

    const SOURCE: &str = "machine arm64 f abi align 32:
    clobber x0,x2
    bind value=w2,input=w0
    entry:
        mov value,#0
    comptime for i in 0..<3:
        part[i]:
            add value,value,#(1<<i)
    finish:
        str value,[x1]
        mov input,#0
        ret";

    #[test]
    fn share_the_public_operand_and_word_reader() {
        let expanded=SOURCE.replace("    bind value=w2,input=w0\n","")
            .replace("    comptime for i in 0..<3:\n        part[i]:\n            add value,value,#(1<<i)",
                "        add w2,w2,#1\n        add w2,w2,#2\n        add w2,w2,#4")
            .replace("value","w2").replace("input","w0");
        let a = Entry::parse(SOURCE).unwrap();
        let b = Entry::parse(&expanded).unwrap();
        assert_eq!(a.words, b.words);
        assert_eq!(a.operands, b.operands);
        let layout = SOURCE.replace("#(1<<i)", "#((finish-part[0])+i)");
        let body = Body::parse(&layout, false).unwrap();
        assert_eq!(body.rows[3].text, "add w2,w2,#14");
        let padded = layout.replace("    finish:", "    align 32\n    finish:");
        let body = Body::parse(&padded, true).unwrap();
        assert_eq!(body.rows[3].text, "add w2,w2,#30");
    }

    #[test]
    fn disambiguate_layout_and_scopes() {
        let mut labels = super::Labels::new();
        labels.insert("L".into(), 0);
        for (src, expected) in [
            ("adr x0,L+(8-(2))", "adr x0,L+6"),
            ("adr x0,L-(8+(2))", "adr x0,L-10"),
        ] {
            assert_eq!(super::expr::resolve(src, None, &labels).unwrap(), expected);
        }
        for reg in ["q1", "s1", "d1", "v1"] {
            let s = SOURCE.replace("input=w0", &format!("input=v1,dup={reg}"));
            assert!(Body::parse(&s, true).is_err());
        }
        for (extra, why) in [
            ("    else:\n        mov w2,#1", "unexpected else"),
            (
                "    comptime for part in 1..<3:\n        mov w2,#0",
                "shadows machine label",
            ),
        ] {
            let s = SOURCE.replace("    finish:", &format!("{extra}\n    finish:"));
            let Err(msg) = Body::parse(&s, true) else {
                panic!("accepted {extra}")
            };
            assert!(msg.contains(why), "{msg}");
        }
        let s = SOURCE.replace("add value,value,#(1<<i)", "clz value,input");
        assert!(Body::parse(&s, true).is_ok());
        let Err(msg) = Entry::parse(&s) else {
            panic!("unsupported op was selected")
        };
        assert!(msg.contains("clz") || msg.contains("unsupported"), "{msg}");
    }

    #[test]
    fn reject_invalid_construction_before_encoding() {
        for (from, to, why) in [
            ("input=w0", "input=x2", "overlapping"),
            ("input=w0", "x2=w0", "reserved"),
            ("input=w0", "input=x19", "invalid bind"),
            ("input=w0", "part=w0", "shadowed"),
            ("input=w0", "i=w0", "iteration name"),
            ("0..<3", "3..<0", "range"),
            ("0..<3", "1..>4", "range"),
            ("0..<3", "0..<4294967295", "excessive"),
            ("part[i]", "part[j]", "label[iteration]"),
            ("part[i]", "part", "repeated"),
            ("1<<i", "1<<63", "overflow"),
            ("1<<i", "9223372036854775807+1", "overflow"),
            ("1<<i", "1<<(0-1)", "invalid shift"),
            ("1<<i", "part[1]", "single address"),
            ("1<<i", "part[3]-part[0]", "local label"),
            ("1<<i", "stride(wrong,finish)", "unknown label"),
            ("1<<i", "log2(3)", "power of two"),
            ("finish:", "stride:", "reserved label"),
            ("comptime for", "comptime\tfor", "expected space"),
            (
                "            add value,value,#(1<<i)",
                "            comptime if i>0:\n                mov w2,#2",
                "expected else",
            ),
            ("#(1<<i)", "#(1)2", "unexpected text"),
            ("        part[i]", "\tpart[i]", "consistent tabs"),
        ] {
            let text = SOURCE.replace(from, to);
            let Err(msg) = Body::parse(&text, true) else {
                panic!("accepted {text}")
            };
            assert!(msg.contains(why), "{from} -> {to}: {msg}");
        }
    }
}
