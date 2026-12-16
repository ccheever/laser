// Project borrowed host types to the K reader. Supply the source as bytes
// so only K can select the token's spelling and validate the range.
use super::{k, parts};
use exact_style_api::*;
use std::borrow::Cow;
use std::path::Path;

type Check = fn(&str, u32, u32) -> Result<(), String>;
struct Loan<'a>(
    Vec<u8>,
    Option<Check>,
    Option<parts::Fields<'a>>,
    Option<String>,
);
impl<'a> Loan<'a> {
    fn word(&mut self, n: u32) {
        self.0.extend(n.to_le_bytes());
    }
    fn len(&mut self, n: usize) {
        match n.try_into() {
            Ok(n) => self.word(n),
            Err(_) => self.3 = Some("too many trace items".into()),
        }
    }
    fn string(&mut self, s: &'a str) {
        if let Some(fields) = self.2.as_mut() {
            match parts::reference(fields.len()) {
                Ok(slot) => {
                    fields.push(Cow::Borrowed(s.as_bytes()));
                    self.len(slot.len());
                    self.0.extend(slot);
                }
                Err(e) => self.3 = Some(e),
            }
            return;
        }
        self.len(s.len());
        self.0.extend_from_slice(s.as_bytes());
    }
    fn range(&mut self, r: &'a StyleRange) {
        self.string(&r.file);
        self.word(r.line);
        self.word(r.col);
    }
    fn origin(&mut self, origin: &'a StyleOrigin, app: &Path) -> Result<(), String> {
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
        let n =
            k::ses_inspect_visit(&tags, &mut order).map_err(|e| format!("trace order: {e:?}"))?;
        if n < 0 {
            return Err("invalid trace order".into());
        }
        for &index in &order[..n as usize] {
            if let StyleOrigin::Token { name, links, .. } = nodes[index as usize] {
                self.string(name);
                self.len(links.len());
                for r in links {
                    let source =
                        std::fs::read_to_string(app.join(&r.file)).map_err(|e| e.to_string())?;
                    if let Some(fields) = self.2.as_mut() {
                        // Range offsets are u32. Keep both sides of a split scalar out
                        // of the addressable prefix so K rejects an interior end.
                        let end = source.floor_char_boundary(source.len().min(u32::MAX as usize));
                        let mut refs = [0; 27];
                        let first = fields
                            .len()
                            .try_into()
                            .map_err(|_| "too many trace fields")?;
                        let code = k::ses_inspect_link_plan(
                            &source.as_bytes()[..end],
                            r.start,
                            r.end,
                            first,
                            &mut refs,
                        )
                        .map_err(|e| format!("trace range: {e:?}"))?;
                        if code < 0 {
                            let bytes = parts::render(|dst| k::ses_inspect_trace_error(code, dst))?;
                            return Err(String::from_utf8(bytes).map_err(|e| e.to_string())?);
                        }
                        let start = r.start as usize;
                        let width = code as u32 as usize;
                        let count = (code >> 32) as u32;
                        fields.push(Cow::Borrowed(name.as_bytes()));
                        fields.push(Cow::Borrowed(b" "));
                        fields.push(Cow::Owned(source.as_bytes()[start..start + width].to_vec()));
                        self.word(0);
                        self.word(count);
                        self.word(count);
                        self.0.extend_from_slice(&refs[..count as usize]);
                    } else {
                        self.word(r.start);
                        self.word(r.end);
                        if let Some(check) = self.1 {
                            check(&source, r.start, r.end)?;
                        }
                        self.len(source.len());
                        self.0.extend_from_slice(source.as_bytes());
                    }
                    self.range(r);
                }
            }
        }
        Ok(())
    }
    fn reads(&mut self, value: bool, reads: &'a [String]) {
        self.0.push(value as u8);
        self.len(reads.len());
        for s in reads {
            self.string(s);
        }
    }
    fn input(&mut self, input: &'a SelectionInput) {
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
    Ok(project_rows(trace, app, check, false)?.0)
}

pub fn render(trace: &StyleTrace, app: &Path, page: usize) -> Result<String, String> {
    let mut out = Vec::new();
    for row in trace {
        let b = project_rows(std::slice::from_ref(row), app, None, true)?;
        let plan = parts::render(|dst| k::ses_style_read(&b.0, dst))?;
        parts::expand(
            &plan,
            b.2.as_ref().ok_or("missing trace fields")?,
            &mut out,
            page,
        )?;
    }
    String::from_utf8(out).map_err(|e| e.to_string())
}

fn project_rows<'a>(
    trace: &'a [StyleValue],
    app: &Path,
    check: Option<Check>,
    indirect: bool,
) -> Result<Loan<'a>, String> {
    let mut b = Loan(Vec::new(), check, indirect.then(Vec::new), None);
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
    if let Some(e) = b.3.take() {
        return Err(e);
    }
    Ok(b)
}
