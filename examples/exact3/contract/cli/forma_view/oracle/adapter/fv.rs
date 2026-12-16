use crate::fv_bindings as k;
use exact_forma::{Axis, Diagnostic};
use serde_json::Value;

#[derive(Default)]
pub(crate) struct Loan {
    slots: Vec<(Option<u32>, u32)>,
    bytes: Vec<u8>,
}
impl Loan {
    pub fn text(&mut self, s: &str) {
        self.slots.push((
            Some(self.bytes.len().try_into().unwrap()),
            s.len().try_into().unwrap(),
        ));
        self.bytes.extend_from_slice(s.as_bytes());
    }
    pub fn opt(&mut self, s: Option<&str>) {
        if let Some(s) = s {
            self.text(s)
        } else {
            self.slots.push((None, 0));
        }
    }
    pub fn num(&mut self, n: u32) {
        self.slots.push((None, n));
        self.slots.last_mut().unwrap().0 = Some(u32::MAX);
    }
    pub fn diag(&mut self, d: &Diagnostic) {
        self.num(d.line);
        self.num(d.col);
        self.text(d.id);
        self.text(&d.message);
    }
    pub fn axes(&mut self, axes: &[Axis]) {
        for a in axes {
            self.text(&a.name.value);
            self.num(a.values.len().try_into().unwrap());
            for v in &a.values {
                self.text(v)
            }
        }
    }
    pub fn packet(&self) -> Vec<u8> {
        let n = u32::try_from(self.slots.len()).unwrap();
        let base = 4 + n.checked_mul(8).unwrap();
        let mut s = n.to_le_bytes().to_vec();
        for &(at, len) in &self.slots {
            let start = match at {
                None => 1,
                Some(u32::MAX) => 0,
                Some(v) => base.checked_add(v).unwrap(),
            };
            s.extend_from_slice(&start.to_le_bytes());
            s.extend_from_slice(&len.to_le_bytes());
        }
        s.extend_from_slice(&self.bytes);
        s
    }
    pub fn write(&self, op: u32, arg: u64) -> Value {
        let s = self.packet();
        let mut dst = vec![0; 256];
        loop {
            let n = k::cli_fv_write(op, arg, &s, &mut dst).unwrap();
            if n == -1 && dst.len() < u32::MAX as usize {
                dst.resize(dst.len().saturating_mul(2).min(u32::MAX as usize), 0);
                continue;
            }
            assert!(n >= 0, "invalid view {op}: {n}");
            let value = serde_json::from_slice(&dst[..n as usize]).unwrap();
            return value;
        }
    }
}

pub(crate) fn observe(op: u32) {
    if let Some(path) = std::env::var_os("FV_TRACE") {
        use std::io::Write;
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .unwrap();
        file.write_all(format!("{op}\n").as_bytes()).unwrap();
    }
}

use contract::forma_params::AppParams;
pub(crate) fn listings(app: &AppParams) -> Loan {
    let mut loan = Loan::default();
    for p in &app.packages {
        loan.opt(p.package.as_deref());
        loan.text(&p.home);
        loan.text(&p.text);
        loan.text(&p.path);
    }
    loan
}
impl Loan {
    pub fn whens(&mut self, token: &exact_forma::Token) {
        self.num(token.whens.len().try_into().unwrap());
        for w in &token.whens {
            self.text(&w.value.value);
            self.num(w.conds.len().try_into().unwrap());
            for (a, v) in &w.conds {
                self.text(a);
                self.text(v)
            }
        }
    }
}
pub(crate) fn owners(app: &AppParams, design: &str, file: &str, name: &str) -> Loan {
    let mut loan = Loan::default();
    loan.text(file);
    loan.text(name);
    let parsed = exact_forma::parse(design).unwrap_or_default();
    loan.num(
        (parsed.tokens.len() + parsed.icons.len())
            .try_into()
            .unwrap(),
    );
    for token in parsed.tokens.iter().chain(&parsed.icons) {
        loan.text(&token.name.value)
    }
    for source in &app.packages {
        if let Ok(d) = exact_forma::parse(&source.text) {
            for t in d.tokens.iter().chain(&d.icons) {
                loan.opt(source.package.as_deref());
                loan.text(&source.home);
                loan.text(&t.name.value);
                loan.text(&t.value.value);
                loan.whens(t);
            }
        }
    }
    loan
}
pub(crate) fn extend(target: &mut Value, fields: Value) {
    if let Value::Object(object) = fields {
        for (key, v) in object {
            target[key] = v
        }
    }
}

use contract_lower::params::ParamToken;
use std::path::Path;
pub(crate) fn draw_loan(dir: &Path, app: &AppParams, icon: &exact_forma::Icon) -> Loan {
    let mut loan = Loan::default();
    let home = contract_lower::icons::Home::of(icon, Some(dir), &app.packages, &app.tokens);
    for (target, source) in contract_lower::icons::draws(icon, dir, home) {
        loan.text(&target);
        loan.opt(source);
    }
    loan
}
pub(crate) fn param_loan(
    dir: &Path,
    design: &str,
    p: &ParamToken,
    app: &AppParams,
    snap: &[(String, String, String)],
) -> Loan {
    let span = p.param.span;
    let id = span.source_id as usize;
    let d = p.param.default_span;
    let file = app.files.get(id).map_or("", String::as_str);
    let source = snap
        .iter()
        .find(|(f, ..)| f == file)
        .map(|(_, text, _)| text.clone())
        .or_else(|| {
            std::fs::read_to_string(app.paths.get(id).cloned().unwrap_or_else(|| dir.join(file)))
                .ok()
        });
    let mut loan = Loan::default();
    for t in [
        p.identity.as_str(),
        &p.param.name,
        &p.full,
        file,
        &p.param.kind,
    ] {
        loan.text(t)
    }
    loan.num(span.line);
    loan.num(span.col);
    loan.text(&p.param.default);
    loan.opt(source.as_deref());
    loan.num(d.line);
    loan.num(d.col);
    loan.num(d.end_col);
    loan.text(design);
    if let Some(parsed) = snap
        .iter()
        .find(|(f, ..)| f == design)
        .and_then(|(_, t, _)| exact_forma::parse(t).ok())
    {
        for e in parsed.params {
            loan.text(&e.name.value);
            loan.num(e.name.line);
            loan.text(&e.value.value)
        }
    }
    loan
}

use exact_kernel_style::style::scale::{self, ScaleSource};
pub(crate) fn base_loan(name: &str, file: &str, design: &exact_forma::Design) -> Loan {
    let mut loan = Loan::default();
    loan.text(name);
    loan.text(file);
    if let Some(row) = scale::row(name) {
        for (_, col) in scale::COLUMNS {
            let (kind, id, why) = match scale::cell(row, col).source {
                ScaleSource::Metric(m) => (0, m, ""),
                ScaleSource::Stretch { metric, why } => (1, metric, why),
                ScaleSource::Measured(id) => (2, id, ""),
                ScaleSource::Guideline(id) => (3, id, ""),
                ScaleSource::Full => (4, "", ""),
                ScaleSource::Terminal => (5, "", ""),
            };
            loan.num(kind);
            loan.text(id);
            loan.text(why);
        }
    }
    for t in &design.tokens {
        loan.text(&t.name.value);
        loan.num(t.name.line);
        loan.num(t.name.col);
        loan.text(&t.value.value);
    }
    loan
}
pub(crate) fn branch_loan(t: &exact_forma::Token, axes: &[Axis]) -> Loan {
    let mut loan = Loan::default();
    loan.num(axes.len().try_into().unwrap());
    loan.axes(axes);
    loan.whens(t);
    loan
}
pub(crate) fn base_reads(f: &exact_forma::Folding, name: &str, tuple: Option<usize>) -> Loan {
    let mut loan = Loan::default();
    loan.text(name);
    for t in &f.tokens {
        loan.text(&t.name);
        if let Some(index) = tuple {
            let by = &t.by_tuple;
            if let Some((edges, bases)) = by.at.get(index).and_then(|&i| by.reads.get(i as usize)) {
                loan.num(bases.len().try_into().unwrap());
                loan.num(edges.len().try_into().unwrap());
                for b in bases {
                    loan.text(b)
                }
                for &id in edges {
                    loan.text(&f.tokens[id as usize].name)
                }
            } else {
                loan.num(0);
                loan.num(0)
            }
        } else {
            loan.num(t.bases.len().try_into().unwrap());
            loan.num(t.names.len().try_into().unwrap());
            for b in t.bases.iter().chain(&t.names) {
                loan.text(b)
            }
        }
    }
    loan
}

impl Loan {
    pub fn meta(&mut self, name: &str, rows: &[(String, String)]) {
        self.text(name);
        self.num(rows.len().try_into().unwrap());
        for (k, v) in rows {
            self.text(k);
            self.text(v)
        }
    }
    pub fn strings(&mut self, items: &[String]) {
        self.num(items.len().try_into().unwrap());
        for v in items {
            self.text(v)
        }
    }
    pub fn fragment(&mut self, v: Option<Value>) {
        self.opt(v.map(|v| v.to_string()).as_deref())
    }
}
pub(crate) fn meta_loan(f: &exact_forma::Folding) -> Loan {
    let mut l = Loan::default();
    l.num(f.design.dials.len().try_into().unwrap());
    for d in &f.design.dials {
        l.meta(&d.name.value, &d.meta)
    }
    for (t, d) in f.tokens.iter().zip(&f.design.tokens) {
        l.meta(&t.name, &d.meta)
    }
    l
}
pub(crate) fn explain_loan(
    name: &str,
    t: &exact_forma::Checked,
    d: &exact_forma::Token,
    files: Value,
    columns: impl Fn(Option<usize>) -> Option<Value>,
) -> Loan {
    let mut l = Loan::default();
    l.text(name);
    l.text(&d.value.value);
    l.fragment(Some(files));
    l.fragment(columns(None));
    l.strings(&t.dials);
    l.strings(&t.names);
    l.whens(d);
    for i in 0..d.whens.len() {
        l.fragment(columns(Some(i)))
    }
    l
}
pub(crate) fn admission(both: bool, asked: &Value) -> Loan {
    let mut l = Loan::default();
    l.num(both as u32);
    l.num(
        asked
            .as_array()
            .is_some_and(|a| a.iter().all(Value::is_string)) as u32,
    );
    l.num(asked.as_array().map_or(0, |a| a.len().try_into().unwrap()));
    l
}
use exact_forma::Op;
pub(crate) fn op_loan(ops: &[(String, Op)], app: &AppParams, file: &str, design: &str) -> Loan {
    let mut l = Loan::default();
    let mut tokens = Vec::new();
    for p in &app.packages {
        if let Ok(d) = exact_forma::parse(&p.text) {
            tokens.extend(d.tokens)
        }
    }
    let d = exact_forma::parse(design).unwrap_or_default();
    l.text(file);
    l.num(app.packages.len().try_into().unwrap());
    l.num(tokens.len().try_into().unwrap());
    l.num(d.tokens.len().try_into().unwrap());
    for p in &app.packages {
        l.text(p.package.as_deref().unwrap_or_default())
    }
    for t in tokens {
        l.text(&t.name.value);
        l.opt(t.kind.as_deref())
    }
    for t in d.tokens {
        l.text(&t.name.value)
    }
    for (file, op) in ops {
        let (tag, key, from, count) = match op {
            Op::SetToken { name, when, .. } => (1, name.as_str(), "", when.len()),
            Op::AddToken { name, .. } => (2, name.as_str(), "", 0),
            Op::RenameToken { to, from } => (3, to.as_str(), from.as_str(), 0),
            Op::RemoveToken { name } => (4, name.as_str(), "", 0),
            _ => (0, "", "", 0),
        };
        l.text(file);
        l.num(tag);
        l.text(key);
        l.text(from);
        l.num(count.try_into().unwrap());
    }
    l
}

pub(crate) fn icons_loan(
    design: &str,
    app: &AppParams,
    snap: &[(String, String, String)],
    name: &str,
) -> Loan {
    let parsed = snap
        .iter()
        .find(|(f, ..)| f == design)
        .and_then(|(_, text, _)| exact_forma::parse(text).ok())
        .unwrap_or_default();
    let mut l = Loan::default();
    l.text(name);
    l.num(parsed.icons.len().try_into().unwrap());
    l.num(parsed.params.len().try_into().unwrap());
    for t in parsed.icons {
        l.text(&t.name.value);
        l.text(&t.value.value)
    }
    for t in parsed.params {
        l.text(&t.name.value);
        l.text(&t.value.value)
    }
    for p in &app.tokens {
        for v in [
            &p.identity,
            &p.param.name,
            &p.token,
            &p.full,
            &p.param.kind,
            &p.param.default,
        ] {
            l.text(v)
        }
    }
    l
}
pub(crate) fn icon_loan(
    design: &str,
    app: &AppParams,
    snap: &[(String, String, String)],
    folding: &exact_forma::Folding,
    icon: &exact_forma::Icon,
    draws: Value,
    declared: Option<(&ParamToken, Value)>,
) -> Loan {
    let mut l = Loan::default();
    l.text(&icon.name);
    l.fragment(Some(crate::forma_ops::files_json(snap)));
    l.fragment(Some(draws));
    l.opt(icon.sf.as_deref());
    l.opt(icon.material.as_deref());
    l.opt(icon.svg.as_deref());
    if let Some((p, d)) = declared {
        l.fragment(Some(d.clone()));
        l.text(&p.full);
        l.opt(d["default"].as_str());
        l.text(&p.param.default);
    } else {
        for _ in 0..4 {
            l.opt(None)
        }
    }
    let texts = snap
        .iter()
        .find(|(f, ..)| f == design)
        .map(|(_, t, _)| t)
        .into_iter()
        .chain(app.packages.iter().map(|p| &p.text));
    let written: Vec<_> = texts
        .filter_map(|t| exact_forma::parse(t).ok())
        .flat_map(|d| d.icons)
        .collect();
    l.num(written.len().try_into().unwrap());
    l.num(folding.design.icons.len().try_into().unwrap());
    l.num(app.tokens.len().try_into().unwrap());
    for t in written.iter().chain(&folding.design.icons) {
        l.text(&t.name.value);
        l.text(&t.value.value)
    }
    for p in &app.tokens {
        l.text(&p.token);
        l.text(&p.full)
    }
    for icon in &folding.icons {
        l.text(&icon.name)
    }
    l
}

pub(crate) fn shadow_loan(rows: &[exact_forma::Shadow]) -> Loan {
    use exact_forma::ShadowLength;
    let mut l = Loan::default();
    for r in rows {
        l.num(r.inset as u32);
        l.opt(r.color.as_ref().map(|c| c.css()).as_deref());
        l.num(r.lengths.len().try_into().unwrap());
        for term in &r.lengths {
            l.text(&term.css());
            match term {
                ShadowLength::Px(n) => {
                    let bits = n.to_bits();
                    l.num(bits as u32);
                    l.num((bits >> 32) as u32)
                }
                ShadowLength::Base(_) => {
                    l.opt(None);
                    l.opt(None)
                }
            }
        }
    }
    l
}

pub(crate) fn pair_loan(f: &exact_forma::Folding, vocab: &exact_forma::Vocab) -> Loan {
    let mut l = Loan::default();
    for t in &f.tokens {
        l.text(&t.name);
        l.num(t.pairs.len().try_into().unwrap());
        for p in &t.pairs {
            l.text(p);
            let colors = exact_forma::fallback(
                &exact_forma::Folded::Host(exact_forma::Host::Role(p.clone())),
                vocab,
            );
            for j in 0..2 {
                l.opt(colors.as_ref().map(|v| v[j].as_str()));
            }
        }
    }
    l
}

pub(crate) fn asset_loan(read: &[(String, Option<Vec<u8>>)]) -> Loan {
    let mut l = Loan::default();
    for (path, data) in read {
        l.text(path);
        if let Some(data) = data {
            l.num(data.len().try_into().unwrap());
            for chunk in data.chunks(4) {
                let mut bytes = [0; 4];
                bytes[..chunk.len()].copy_from_slice(chunk);
                l.num(u32::from_le_bytes(bytes));
            }
        } else {
            l.opt(None)
        }
    }
    l
}
pub(crate) fn watch_loan(groups: [&[String]; 3]) -> Loan {
    let mut l = Loan::default();
    for (tag, paths) in groups.iter().enumerate() {
        for path in *paths {
            l.num(tag as u32);
            l.text(path)
        }
    }
    l
}
