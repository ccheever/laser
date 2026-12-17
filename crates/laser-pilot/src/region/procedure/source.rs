//! @ref LLP 0047.010.004#revision — preserve the expanded graph as
//! a separate control. Four explicit, charged, forward edges delimit
//! an invocation. No user-supplied instruction reaches the assembler.
use super::{Region, Result, identifier};
use std::{collections::BTreeMap, fmt::Write};

pub(super) struct Definition {
    pub name: String,
    pub signature: String,
    body: Vec<(usize, String)>,
}

pub(super) struct Use {
    pub routine: usize,
    pub results: Vec<String>,
    pub line: usize,
    pub save: usize,
    pub restore: usize,
}

#[derive(Default)]
pub(super) struct Plan {
    pub defs: Vec<Definition>,
    pub uses: Vec<Use>,
    pub original: Vec<usize>,
    text: String,
}

fn local(s: &str, id: usize) -> Result<String> {
    let prefix = format!("__proc{id}_");
    if let Some(label) = s.strip_suffix(':') {
        if !identifier(label) {
            return Err("bad local label".into());
        }
        return Ok(format!("{prefix}{s}"));
    }
    let op = s.split_whitespace().next().unwrap_or("");
    if matches!(op, "proc" | "call" | "returns" | "end" | "ret" | "rowaddr") {
        return Err("expected a register instruction or a local branch".into());
    }
    if matches!(
        op,
        "b" | "b.eq" | "b.ne" | "b.lo" | "b.hs" | "cbz" | "cbnz" | "tbz" | "tbnz"
    ) {
        let i = s.rfind([' ', ',']).ok_or("missing local destination")? + 1;
        if !identifier(&s[i..]) {
            return Err("invalid procedure destination".into());
        }
        return Ok(format!("{}{prefix}{}", &s[..i], &s[i..]));
    }
    Ok(s.into())
}

impl Plan {
    fn push(&mut self, line: usize, s: &str) -> Result<()> {
        if self.text.len() + s.len() > 1_048_576 || self.original.len() >= 16384 {
            return Err("expanded procedure source too large".into());
        }
        writeln!(self.text, "{s}").unwrap();
        self.original.push(line);
        Ok(())
    }

    pub(super) fn prepare(src: &str) -> Result<(String, Self)> {
        let mut plan = Self::default();
        let mut ids = BTreeMap::new();
        let mut lines = src.lines().enumerate().filter_map(|(i, s)| {
            let s = s.split("//").next()?.trim();
            (!s.is_empty()).then_some((i + 1, s))
        });
        let mut body = false;
        while let Some((line, s)) = lines.next() {
            if s.contains("__proc") {
                return Err("reserved procedure label".into());
            }
            if let Some(head) = s.strip_prefix("proc ") {
                if body || plan.original.is_empty() {
                    return Err("declare proc before returns".into());
                }
                let (name, signature) = head
                    .strip_suffix("):")
                    .and_then(|s| s.split_once('('))
                    .ok_or("expected proc name(roles):")?;
                if !identifier(name) || ids.insert(name, plan.defs.len()).is_some() {
                    return Err(format!("line {line}: invalid or duplicate proc {name}"));
                }
                let mut def = Definition {
                    name: name.into(),
                    signature: signature.into(),
                    body: vec![],
                };
                loop {
                    let (at, word) = lines.next().ok_or("unterminated procedure")?;
                    if word == "end" {
                        break;
                    }
                    if word.contains("__proc") || def.body.len() >= 512 {
                        return Err("invalid procedure body or too many lines".into());
                    }
                    def.body.push((at, word.to_string()));
                }
                if def.body.is_empty() {
                    return Err("empty procedure".into());
                }
                plan.defs.push(def);
            } else if let Some(request) = s.strip_prefix("call ") {
                if !body {
                    return Err("call before returns".into());
                }
                let (name, results) = request
                    .split_once(" -> ")
                    .ok_or("expected call name -> ordered results")?;
                let &routine = ids
                    .get(name)
                    .ok_or_else(|| format!("unknown proc {name}"))?;
                let id = plan.uses.len();
                let save = plan.original.len() + 1;
                plan.push(line, "__proc_save")?;
                plan.push(line, "__proc_call")?;
                for i in 0..plan.defs[routine].body.len() {
                    let (at, word) = &plan.defs[routine].body[i];
                    let text = local(word, id).map_err(|e| format!("line {at}: {e}"))?;
                    plan.push(*at, &text)?;
                }
                plan.push(line, "__proc_leave")?;
                plan.push(line, "__proc_restore")?;
                plan.uses.push(Use {
                    routine,
                    line,
                    save,
                    restore: plan.original.len(),
                    results: results.split(',').map(|s| s.trim().into()).collect(),
                });
            } else {
                body |= s.starts_with("returns ");
                plan.push(line, s)?;
            }
        }
        if plan.uses.is_empty() {
            return Err("unused procedure".into());
        }
        Ok((std::mem::take(&mut plan.text), plan))
    }

    pub(super) fn diagnostic(&self, error: String) -> String {
        if let Some((line, detail)) = error.strip_prefix("line ").and_then(|s| s.split_once(':'))
            && let Ok(n) = line.parse::<usize>()
            && let Some(original) = n.checked_sub(1).and_then(|i| self.original.get(i))
        {
            return format!("line {original}:{detail}");
        }
        error
    }

    pub(super) fn locate(&mut self, g: &mut Region<'_>) -> Result<()> {
        for call in &mut self.uses {
            let pc = |line| {
                g.code
                    .iter()
                    .position(|i| i.line == line)
                    .ok_or("missing private control word")
            };
            call.save = pc(call.save)?;
            call.restore = pc(call.restore)?;
            if call.restore + 1 >= g.code.len() || call.restore <= call.save + 3 {
                return Err("private call needs a body and a following continuation".into());
            }
        }
        for i in &mut g.code {
            i.line = self.original[i.line - 1];
        }
        for i in &mut g.report.instructions {
            i.line = self.original[i.line - 1];
        }
        Ok(())
    }
}
