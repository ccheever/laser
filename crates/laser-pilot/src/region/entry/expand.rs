//! @ref LLP 0049.019.004#writing-the-blocks — finite construction of
//! ordinary rows. Keep layout, instruction parsing and proof downstream.
use super::{Labels, Result, identifier};
use std::collections::BTreeMap;
mod expr;

pub(super) struct Line<'a> {
    pub line: usize,
    pub text: String,
    pub at: Option<(&'a str, u32)>,
}

impl Line<'_> {
    pub fn resolve(&mut self, labels: &Labels) -> Result<()> {
        if self.text.contains('(') {
            self.text = expr::resolve(&self.text, self.at, labels)
                .map_err(|e| format!("machine line {}: {e}", self.line))?;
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

fn variable(s: &str) -> bool {
    identifier(s)
        && !matches!(
            s,
            "xzr"
                | "wzr"
                | "sp"
                | "nzcv"
                | "lsl"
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

struct Raw<'a> {
    line: usize,
    indent: usize,
    text: &'a str,
}

fn instruction(s: &str, map: &Bindings) -> String {
    let Some((op, args)) = s.split_once(char::is_whitespace) else {
        return s.to_owned();
    };
    // A branch label never occupies a register operand, even if its
    // spelling would otherwise match a binding. Keep layout expressions
    // in the label namespace and arrangement suffixes in the ISA.
    if op == "b" || op.starts_with("b.") || op == "align" {
        return s.to_owned();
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
                out.push_str(map.get(token).copied().unwrap_or(token));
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
    out
}

struct Builder<'a> {
    bindings: Bindings<'a>,
    lines: Vec<Line<'a>>,
    budget: usize,
}

impl<'a> Builder<'a> {
    fn emit(&mut self, raw: &Raw<'a>, at: Option<(&'a str, u32)>) -> Result<()> {
        let s = raw.text;
        let index = |text: &str| {
            if let Some((var, n)) = at {
                text.replace(&format!("[{var}]"), &format!("[{n}]"))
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
            instruction(&index(s), &self.bindings)
        };
        self.budget = self
            .budget
            .checked_sub(text.len() + 1)
            .ok_or("expanded entry exceeds 256 KiB")?;
        self.lines.push(Line {
            line: raw.line,
            text,
            at,
        });
        Ok(())
    }

    fn repeat(&mut self, head: &'a str, body: &[Raw<'a>]) -> Result<()> {
        let (var, range) = head
            .strip_suffix(':')
            .and_then(|s| s.split_once(" in "))
            .ok_or("expected comptime for i in lo..<hi:")?;
        if !variable(var) || self.bindings.contains_key(var) || body.is_empty() {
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
        for i in 0..count {
            let k = if down { start - i } else { start + i };
            let mut tail = body;
            while let [raw, rest @ ..] = tail {
                tail = rest;
                let emit = |this: &mut Self, r: &Raw<'a>| {
                    this.emit(r, Some((var, k)))
                        .map_err(|e| format!("line {} ({var}={k}): {e}", r.line))
                };
                if let Some(test) = raw.text.strip_prefix("comptime if ") {
                    let test = test
                        .strip_suffix(':')
                        .ok_or("expected : after comptime if")?;
                    let cond = test
                        .strip_prefix(var)
                        .ok_or("expected current iteration in comptime if")?
                        .trim();
                    let op = ["<=", ">=", "==", "!=", "<", ">"]
                        .into_iter()
                        .find(|op| cond.starts_with(op))
                        .ok_or("expected comparison in comptime if")?;
                    let rhs = num(&cond[op.len()..])?;
                    let yes = match op {
                        "<=" => k <= rhs,
                        ">=" => k >= rhs,
                        "==" => k == rhs,
                        "!=" => k != rhs,
                        "<" => k < rhs,
                        _ => k > rhs,
                    };
                    let n = tail.iter().take_while(|x| x.indent > raw.indent).count();
                    let (positive, following) = tail.split_at(n);
                    let [otherwise, following @ ..] = following else {
                        return Err("expected else:".into());
                    };
                    if otherwise.indent != raw.indent || otherwise.text != "else:" {
                        return Err("expected matching comptime else:".into());
                    }
                    let m = following
                        .iter()
                        .take_while(|x| x.indent > raw.indent)
                        .count();
                    let (negative, following) = following.split_at(m);
                    if n == 0 || m == 0 {
                        return Err("empty comptime arm".into());
                    }
                    if positive
                        .iter()
                        .chain(negative)
                        .any(|r| r.text.starts_with("comptime ") || r.text == "else:")
                    {
                        return Err("unexpected nested comptime condition".into());
                    }
                    for r in if yes { positive } else { negative } {
                        emit(self, r)?;
                    }
                    tail = following;
                } else {
                    if raw.text == "else:" {
                        return Err("unexpected else:".into());
                    }
                    emit(self, raw)?;
                }
            }
        }
        Ok(())
    }
}

pub(super) fn prepare<'a>(lines: impl Iterator<Item = (usize, &'a str)>) -> Result<Vec<Line<'a>>> {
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
    let structured = raw
        .iter()
        .any(|r| r.text.starts_with("comptime ") || r.text.starts_with("bind "));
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
        bindings: Bindings::new(),
        lines: vec![],
        budget: 262144,
    };
    let mut tail = raw.as_slice();
    while let [r, rest @ ..] = tail {
        tail = rest;
        if structured && r.text == "else:" {
            return Err(format!("machine line {}: unexpected else:", r.line));
        }
        let result = if let Some(pairs) = r.text.strip_prefix("bind ")
            && b.lines.is_empty()
        {
            bind(&mut b.bindings, pairs)
        } else if let Some(head) = r.text.strip_prefix("comptime for ") {
            let n = tail.iter().take_while(|x| x.indent > r.indent).count();
            let (body, following) = tail.split_at(n);
            tail = following;
            b.repeat(head, body)
        } else {
            b.emit(r, None)
        };
        result.map_err(|e| format!("machine line {}: {e}", r.line))?;
    }
    Ok(b.lines)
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
