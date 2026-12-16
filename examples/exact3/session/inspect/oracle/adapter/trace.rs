// Project borrowed host types to the K reader. Supply the source as bytes
// so only K can select the token's spelling and validate the range.
use super::k;
use exact_style_api::*;
use std::path::Path;

struct Loan(Vec<u8>, Option<fn(&str, u32, u32) -> Result<(), String>>);
impl Loan {
    fn word(&mut self, n: u32) {
        self.0.extend(n.to_le_bytes());
    }
    fn len(&mut self, n: usize) {
        self.word(n.try_into().unwrap());
    }
    fn string(&mut self, s: &str) {
        self.len(s.len());
        self.0.extend_from_slice(s.as_bytes());
    }
    fn range(&mut self, r: &StyleRange) {
        self.string(&r.file);
        self.word(r.line);
        self.word(r.col);
    }
    fn origin(&mut self, origin: &StyleOrigin, app: &Path) -> Result<(), String> {
        let mut tags = Vec::new();
        let mut nodes = Vec::new();
        let mut current = origin;
        loop {
            let origin = current;
            nodes.push(origin);
            tags.push(match origin {
                StyleOrigin::Authored { .. } => 0,
                StyleOrigin::Shared { .. } => 1,
                StyleOrigin::Token { .. } => 2,
                StyleOrigin::Omitted { .. } => 3,
                StyleOrigin::ComponentDefault { .. } => 4,
                StyleOrigin::Inherited { .. } => 5,
                StyleOrigin::Default { .. } => 6,
            });
            self.0.push(*tags.last().unwrap());
            match origin {
                StyleOrigin::Authored { range } => {
                    self.range(range);
                }
                StyleOrigin::Shared {
                    declaration,
                    applying,
                } => {
                    self.range(declaration);
                    self.range(applying);
                }
                StyleOrigin::Token { binding, .. } => {
                    current = binding;
                    continue;
                }
                StyleOrigin::Omitted { record, default } => {
                    self.string(&record.token);
                    self.range(&record.applying);
                    self.range(&record.alias);
                    self.string(&record.dial);
                    self.string(&record.kind);
                    self.string(&record.value);
                    self.range(&record.declaration);
                    current = default;
                    continue;
                }
                StyleOrigin::ComponentDefault { range } => {
                    self.range(range);
                }
                StyleOrigin::Inherited { node, property } => {
                    self.word(*node);
                    self.string(property);
                }
                StyleOrigin::Default { owner } => {
                    self.0.push(*owner as u8);
                }
            }

            break;
        }
        let mut order = vec![0; tags.len()];
        let n = k::ses_inspect_visit(&tags, &mut order).unwrap();
        assert!(n >= 0);
        for &index in &order[..n as usize] {
            if let StyleOrigin::Token { name, links, .. } = nodes[index as usize] {
                self.string(name);
                self.len(links.len());
                for r in links {
                    self.word(r.start);
                    self.word(r.end);
                    let source =
                        std::fs::read_to_string(app.join(&r.file)).map_err(|e| e.to_string())?;
                    if let Some(check) = self.1 {
                        check(&source, r.start, r.end)?;
                    }
                    self.string(&source);
                    self.range(r);
                }
            }
        }
        Ok(())
    }
    fn reads(&mut self, value: bool, reads: &[String]) {
        self.0.push(value as u8);
        self.len(reads.len());
        for s in reads {
            self.string(s);
        }
    }
    fn input(&mut self, input: &SelectionInput) {
        match input {
            SelectionInput::Condition { value, reads } => {
                self.0.push(0);
                self.reads(*value, reads);
            }
            SelectionInput::State { name, value, reads } => {
                self.0.push(1);
                self.string(name);
                self.reads(*value, reads);
            }
            SelectionInput::Mode { axis, value } => {
                self.0.push(2);
                self.string(axis);
                self.string(value);
            }
        }
    }
}
pub fn project(
    trace: &StyleTrace,
    app: &Path,
    check: Option<fn(&str, u32, u32) -> Result<(), String>>,
) -> Result<Vec<u8>, String> {
    let mut b = Loan(Vec::new(), check);
    b.len(trace.len());
    for row in trace {
        b.word(row.node);
        b.string(&row.property);
        b.string(&row.value);
        b.origin(&row.origin, app)?;
        b.0.push(row.selection.is_some() as u8);
        if let Some(s) = &row.selection {
            b.len(s.winner.map_or(0, |i| i + 1));
            b.len(s.candidates.len());
            for r in &s.candidates {
                b.range(r);
            }
            b.len(s.inputs.len());
            for input in &s.inputs {
                b.input(input);
            }
        }
    }
    Ok(b.0)
}
