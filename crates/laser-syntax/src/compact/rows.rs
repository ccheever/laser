//! @ref LLP 0049.018.000#revision — consume a complete suite before
//! ordinary K lowering. Only the existing machine checker assigns meaning.
use super::{Line, Result, expressions::name};
use std::iter::Peekable;

pub(super) fn opener(tokens: &[&str]) -> bool {
    matches!(
        tokens,
        ["unsafe", "asm", "arm64", "block" | "fixed", ":"]
            | ["unsafe", "asm", "arm64", "block", "inline", ":"]
    )
}

struct Row<'s> {
    op: &'s str,
    operands: Vec<&'s str>,
    word: Option<&'s str>,
}

impl<'s> Row<'s> {
    fn read(text: &'s str) -> Result<Self> {
        if !text.bytes().all(|b| b == b' ' || b.is_ascii_graphic())
            || text.contains(['"', ';', '\\'])
        {
            return Err("use a single unquoted instruction with spaces between atoms".into());
        }
        let (code, word) = match text.split_once(" @") {
            Some((code, pin)) => {
                if !pin
                    .strip_prefix("0x")
                    .is_some_and(|hex| hex.len() == 8 && hex.bytes().all(|c| c.is_ascii_hexdigit()))
                {
                    return Err("expected @0x and eight hex digits".into());
                }
                (code.trim_end(), Some(pin))
            }
            None => (text, None),
        };
        let (op, tail) = code.split_once(' ').unwrap_or((code, ""));
        if !name(op) || code.contains('@') {
            return Err("expected an instruction or register map".into());
        }
        let operands = if tail.is_empty() {
            vec![]
        } else {
            let parts: Vec<_> = tail.split(',').map(str::trim).collect();
            if parts.iter().any(|s| s.is_empty() || s.contains(' ')) {
                return Err("expected comma-separated operands without split atoms".into());
            }
            parts
        };
        Ok(Self { op, operands, word })
    }

    fn code(&self, readable: bool) -> String {
        let mut out = self.op.to_string();
        if !self.operands.is_empty() {
            out.push(' ');
            out.push_str(&self.operands.join(if readable { ", " } else { "," }));
        }
        out
    }
}

pub(super) fn format(text: &str, readable: bool) -> Result<String> {
    let row = Row::read(text)?;
    let mut out = row.code(readable);
    if let Some(pin) = row.word {
        out.push_str(" @");
        out.push_str(pin);
    }
    Ok(out)
}

// Build the same token sequence a quoted declaration would supply, keeping
// location tokens separate. Never concatenate fragments of an operand.
fn location(out: &mut Vec<String>, s: &str) -> Result<()> {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if s.strip_prefix('x').is_some_and(digits) {
        out.push(s.into());
    } else if let Some((v, lane)) = s.strip_suffix(']').and_then(|s| s.split_once(".d["))
        && v.strip_prefix('v').is_some_and(digits)
        && digits(lane)
    {
        out.extend([v, ".", "d", "[", lane, "]"].map(String::from));
    } else {
        return Err("expected xN or vN.d[lane]".into());
    }
    Ok(())
}

#[derive(Default)]
pub(super) struct Origins {
    pub(super) input: Option<usize>,
    pub(super) result: Option<usize>,
    pub(super) lines: Vec<usize>,
}

pub(super) fn located(line: Option<usize>, error: String) -> String {
    match line {
        Some(n) => format!("K line {n}: {error}"),
        None => error,
    }
}

#[derive(Default)]
pub(super) struct Suite<'s> {
    pub(super) tokens: Vec<String>,
    pub(super) origins: Origins,
    labels: Vec<&'s str>,
}

impl<'s> Suite<'s> {
    // @ref LLP 0049.018.001#revision — validate labels against the same
    // expanded signature used to compute view widths and register arity.
    pub(super) fn check(&self, formals: &[String]) -> Result<()> {
        if let Some(line) = self.origins.input
            && !self
                .labels
                .iter()
                .copied()
                .eq(formals.iter().map(String::as_str))
        {
            return Err(format!(
                "K line {line}: expected input labels in signature order: {}",
                formals.join(",")
            ));
        }
        Ok(())
    }

    fn map(&mut self, row: Row<'s>, line: usize) -> Result<()> {
        if row.word.is_some() || !self.origins.lines.is_empty() || self.origins.result.is_some() {
            return Err("place unpinned register maps before instructions".into());
        }
        let input = row.op == "inputs";
        if input == self.origins.input.is_some() || row.operands.is_empty() {
            return Err("expected inputs then output, outputs or stores".into());
        }
        self.tokens.push(row.op.into());
        if input || row.op == "outputs" {
            let mut labels = vec![];
            for pair in row.operands {
                let (label, place) = pair
                    .split_once(':')
                    .filter(|(n, _)| name(n) && !n.starts_with("__k"))
                    .ok_or("expected name:register")?;
                if input {
                    labels.push(label);
                } else {
                    self.tokens.push(label.into());
                }
                location(&mut self.tokens, place)?;
            }
            if input {
                self.origins.input = Some(line);
                self.labels = labels;
            }
        } else {
            let [r] = row.operands.as_slice() else {
                return Err("expected one X register".into());
            };
            if !r.starts_with('x') {
                return Err("expected one X register".into());
            }
            location(&mut self.tokens, r)?;
        }
        if !input {
            self.origins.result = Some(line);
        }
        Ok(())
    }

    pub(super) fn collect(
        body: &[&str],
        line: usize,
        rows: &mut Peekable<impl Iterator<Item = Line<'s>>>,
    ) -> Result<Self> {
        let mut suite = Self::default();
        let head = body.strip_suffix(&[":"]).expect("suite opener");
        let fixed = head == ["fixed"];
        suite.tokens.extend(head.iter().map(|s| s.to_string()));
        let mut pins = vec![];
        let error = |s: &str| format!("K line {line}: {s}");
        while let Some(child) = rows.next_if(|r| r.tokens.is_empty()) {
            let Some(text) = child.machine else { continue };
            let line = child.number;
            let fail = |s: &str| format!("K line {line}: {s}");
            let row = Row::read(text).map_err(|e| fail(&e))?;
            if matches!(row.op, "inputs" | "output" | "outputs" | "stores") {
                if fixed {
                    return Err(fail("fixed leaves use the implicit register convention"));
                }
                suite.map(row, line).map_err(|e| fail(&e))?;
                continue;
            }
            if suite.origins.input.is_some() && suite.origins.result.is_none() {
                return Err(fail("expected a result map after inputs"));
            }
            if suite.origins.lines.len() == 64 {
                return Err(fail("at most 64 instructions"));
            }
            if row.op == "ret" && (!fixed || !row.operands.is_empty()) {
                return Err(fail("only a bare ret can end a fixed leaf"));
            }
            let pinned = !pins.is_empty();
            if !suite.origins.lines.is_empty() && row.word.is_some() != pinned {
                let missing = if pins.is_empty() {
                    suite.origins.lines[0]
                } else {
                    line
                };
                return Err(format!("K line {missing}: pin every instruction or none"));
            }
            pins.extend(row.word);
            suite.origins.lines.push(line);
            suite.tokens.push(format!("\"{}\"", row.code(false)));
        }
        if suite.origins.lines.is_empty() {
            return Err(error("expected an indented instruction"));
        }
        if !pins.is_empty() {
            suite.tokens.push("words".into());
            suite.tokens.extend(pins.into_iter().map(String::from));
        }
        Ok(suite)
    }
}

#[cfg(test)]
mod tests;
