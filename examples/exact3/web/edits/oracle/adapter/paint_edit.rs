use crate::{census::Census, paint_ranges::Shift, plan::Plan as WebPlan};
use exact_kernel_style::{
    style::theme::{self, Kind},
    StyleId,
};
use exact_plan::{BindingsRow, Code, Plan, StrId, Value};
use serde_json::Value as Json;
use std::{collections::BTreeMap, ops::Range, sync::Arc};
use web_edits::*;
#[derive(Default, Debug, Clone, PartialEq)]
struct Omitted {
    data: Vec<u8>,
    rows: Vec<u32>,
}

// K indexes stable, one-based handles. Rust keeps the payloads borrowed
// by the rest of web and releases a displaced payload on replacement.
#[derive(Default, Clone)]
pub(crate) struct Records {
    rows: Vec<u32>,
    backing: Vec<Option<Record>>,
}
impl Records {
    fn handle(&self, site: usize) -> Option<u32> {
        let at = web_edits_find(&self.rows, ix(site)).unwrap();
        usize::try_from(at).ok().map(|i| self.rows[i + 1])
    }
    fn payload(&self, h: u32) -> Option<&Record> {
        h.checked_sub(1)
            .and_then(|i| self.backing[i as usize].as_ref())
    }
    fn iter(&self) -> impl Iterator<Item = (usize, Option<&Record>)> {
        self.rows
            .chunks_exact(2)
            .map(|r| (r[0] as usize, self.payload(r[1])))
    }
    fn put(&mut self, site: usize, record: Option<Record>) {
        let prior = self.handle(site).unwrap_or_default();
        let handle = if record.is_none() {
            0
        } else if prior != 0 {
            prior
        } else {
            ix(self.backing.len() + 1)
        };
        let used = ix(self.rows.len());
        self.rows.resize(self.rows.len() + 2, 0);
        let n = web_edits_store(&mut self.rows, used, ix(site), handle).unwrap();
        self.rows.truncate(n.try_into().unwrap());
        if prior != 0 {
            self.backing[(prior - 1) as usize] = record
        } else if handle != 0 {
            self.backing.push(record)
        }
    }
}
fn ix(v: usize) -> u32 {
    v.try_into().expect("portable web index")
}
fn file(s: &Json) -> &[u8] {
    s["file"].as_str().unwrap_or_default().as_bytes()
}

pub(crate) fn direct_omitted_color(site: &Json) -> Option<(&str, &str)> {
    let r = &site["origins"]["omitted"]["text_color"]["record"];
    let app = &r["applying"];
    let node = &site["site"]["source"];
    let dial = r["dial"].as_str();
    let token = r["token"].as_str();
    let coords = [
        node["start"].as_u64(),
        node["end"].as_u64(),
        app["start"].as_u64(),
        app["end"].as_u64(),
    ];
    let mut present = (dial.is_some() as u32) << 4 | (token.is_some() as u32) << 5;
    for (i, c) in coords.iter().enumerate() {
        present |= (c.is_some() as u32) << i;
    }
    let [lo, hi, start, end] = coords.map(Option::unwrap_or_default);
    web_paint_direct(
        file(app),
        file(&r["declaration"]),
        file(&r["alias"]),
        file(site),
        lo,
        hi,
        start,
        end,
        present,
        site.get("selections").is_some(),
    )
    .unwrap()
    .then(|| (dial.unwrap(), token.unwrap()))
}
pub(crate) fn literal_color(s: &str) -> bool {
    web_paint_literal_color(s.as_bytes()).unwrap()
}
pub(crate) fn eligible(row: &BindingsRow) -> bool {
    web_paint_eligible(row.kind as u32, row.id as u32, row.written).unwrap()
}

#[derive(Clone, PartialEq)]
pub(crate) struct Record {
    pub css: String,
    pub parts: Vec<(usize, Range<usize>)>,
}

#[derive(Default)]
pub(crate) struct Preparation {
    pub install_ranges: bool,
    pub current: Option<Arc<Publication>>,
    pub token: bool,
    pub author_color: Option<String>,
    pub shift: Option<Shift>,
    pub draft: Option<(Plan, String, String)>,
    pub delta: Option<Delta>,
    pub records: Records,
    #[cfg(test)]
    pub seed: Seed,
    #[cfg(test)]
    pub fallback: Option<&'static str>,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Seed {
    #[default]
    None,
    DropReaderSet,
    SkipNodes,
    AppendColor,
    IgnoreTheme,
}

#[derive(Clone)]
pub(crate) struct Publication {
    plan: Plan,
    environment: String,
    pointer: String,
    records: Records,
    has_omitted_sites: bool,
    retired: bool,
    omitted: Omitted,
    readers: Arc<Vec<u32>>,
}

pub(crate) struct Delta {
    pub styles: BTreeMap<usize, String>,
    pub shift: Shift,
    pub dial_sites: Vec<(usize, &'static str)>,
    pub paired_color: bool,
    records: Vec<(usize, Record)>,
}

pub(crate) enum Update {
    Replace(Option<Arc<Publication>>),
    Paint(Box<Plan>, Delta),
    Retire,
}
impl Record {
    fn words(&self) -> Vec<u32> {
        self.parts
            .iter()
            .flat_map(|(b, r)| [ix(*b), ix(r.start), ix(r.end)])
            .collect()
    }
}

impl Update {
    pub fn apply(self, current: &mut Option<Arc<Publication>>) {
        let (tag, replacement) = match &self {
            Self::Replace(p) => (0, p.is_some()),
            Self::Paint(..) => (1, false),
            Self::Retire => (2, false),
        };
        match (
            web_paint_apply(tag, current.is_some(), replacement).unwrap(),
            self,
        ) {
            (0 | 1, Self::Replace(p)) => *current = p,
            (2, Self::Paint(plan, delta)) => {
                let p = Arc::make_mut(current.as_mut().unwrap());
                p.plan = *plan;
                for (site, r) in delta.records {
                    p.records.put(site, Some(r));
                }
            }
            (3, Self::Retire) => Arc::make_mut(current.as_mut().unwrap()).retired = true,
            (4, Self::Retire) => {}
            _ => panic!("checked paint baseline"),
        }
    }
}
impl Preparation {
    pub fn record(&mut self, site: usize, record: Record, omitted: bool) {
        let (state, prior, parts) = match self.records.handle(site).map(|h| self.records.payload(h))
        {
            None => (0, "", vec![]),
            Some(None) => (2, "", vec![]),
            Some(Some(r)) => (1, r.css.as_str(), r.words()),
        };
        match web_paint_record(
            state,
            prior.as_bytes(),
            record.css.as_bytes(),
            &parts,
            &record.words(),
            omitted,
        )
        .unwrap()
        {
            0 => {}
            1 => {
                self.records.put(site, Some(record));
            }
            2 => {
                self.records.put(site, None);
            }
            _ => panic!("bad record"),
        }
    }
    pub fn finish(self, sites: &[Json]) -> Update {
        let action = web_paint_finish(
            self.draft.is_some(),
            self.delta.is_some(),
            self.delta
                .as_ref()
                .is_some_and(|d| !d.dial_sites.is_empty()),
        )
        .unwrap();
        if action == 3 {
            return Update::Replace(None);
        }
        let (plan, environment, pointer) = self.draft.unwrap();
        match action {
            1 => return Update::Paint(Box::new(plan), self.delta.unwrap()),
            2 => return Update::Retire,
            0 => {}
            _ => unreachable!(),
        }
        let mut rows = vec![];
        for (site, record) in self.records.iter() {
            if let Some(r) = record {
                for (b, _) in &r.parts {
                    let x = plan.bindings.get(*b).unwrap();
                    rows.extend([
                        ix(site),
                        ix(*b),
                        x.kind as u32,
                        x.id as u32,
                        x.written as u32,
                    ]);
                }
            }
        }
        let mut readers = vec![0; rows.len() / 5 * 2];
        let n = web_edits_readers(&rows, ix(plan.bindings.len()), &mut readers).unwrap();
        readers.truncate(n.try_into().unwrap());
        let mut omitted = Omitted::default();
        for (site, entry) in sites.iter().enumerate() {
            if let Some((name, token)) = direct_omitted_color(entry) {
                omitted
                    .rows
                    .extend([ix(site), ix(omitted.data.len()), ix(name.len())]);
                omitted.data.extend(name.as_bytes());
                omitted
                    .rows
                    .extend([ix(omitted.data.len()), ix(token.len())]);
                omitted.data.extend(token.as_bytes());
            }
        }
        Update::Replace(Some(Arc::new(Publication {
            plan,
            environment,
            pointer,
            records: self.records,
            has_omitted_sites: sites.iter().any(|s| s["origins"].get("omitted").is_some()),
            retired: false,
            omitted,
            readers: Arc::new(readers),
        })))
    }
}

fn value(p: &Plan, c: Code) -> Option<Value> {
    let mut bits = [0];
    match web_edits_value(&p.code, c.offset, c.len, &mut bits).unwrap() {
        1 => Some(Value::Number(f64::from_bits(bits[0]))),
        2 => Some(Value::str(p.str(StrId(bits[0] as u32)))),
        _ => None,
    }
}

include!("paint_loan.rs");

fn tables(old: &Plan, next: &Plan, same: bool, mask: &[u32], insert: bool, seed: Seed) -> bool {
    let (mut a, mut b) = (old.clone(), next.clone());
    a.code = Default::default();
    b.code = Default::default();
    if insert {
        let mut i = 0;
        b.theme.retain(|_| {
            i += 1;
            mask[i - 1] == 0
        });
        for (node, prior) in b.nodes.to_mut().iter_mut().zip(a.nodes.iter()) {
            node.bindings = prior.bindings;
        }
        b.bindings.clone_from(&a.bindings);
    } else {
        for (i, &flag) in mask.iter().enumerate() {
            if flag == 0 {
                continue;
            }
            a.theme[i].value = a.theme[i].name;
            b.theme[i].value = b.theme[i].name;
            for slice in a.theme[i].slices.iter() {
                a.theme_slices[slice.0 as usize].value = a.theme[i].name;
                b.theme_slices[slice.0 as usize].value = b.theme[i].name;
            }
        }
        for (row, prior) in b.bindings.to_mut().iter_mut().zip(a.bindings.iter()) {
            row.expr = prior.expr;
        }
    }
    if seed == Seed::SkipNodes {
        b.nodes.clone_from(&a.nodes);
    }
    if same {
        return web_edits_tables(&a.encode(), &b.encode(), &[], &[]).unwrap();
    }
    let mut data = vec![];
    let mut words = vec![];
    for s in old.strings.iter().chain(next.strings.iter()) {
        words.extend([ix(data.len()), ix(s.len())]);
        data.extend(s.as_bytes());
    }
    let mut indices = vec![0; words.len() / 2];
    let mut order = indices.clone();
    let split = old.strings.len();
    let n = web_edits_union(&data, &words, ix(split), &mut order, &mut indices).unwrap();
    for &index in &indices[..usize::try_from(n).unwrap()] {
        let i = index as usize;
        if i < split {
            b.strings.extend([old.strings[i].to_string()]);
        } else {
            a.strings.extend([next.strings[i - split].to_string()]);
        }
    }
    let values = |p: &Plan| {
        let mut v = vec![];
        v.extend(ix(p.theme.len()).to_le_bytes());
        for s in p
            .theme
            .iter()
            .map(|t| t.value)
            .chain(p.theme_slices.iter().map(|t| t.value))
        {
            let text = p.str(s);
            v.extend(ix(text.len()).to_le_bytes());
            v.extend(text.as_bytes());
        }
        v
    };
    web_edits_tables(&a.structure(), &b.structure(), &values(&a), &values(&b)).unwrap()
}

fn refusal(status: u32) -> &'static str {
    match status {
        1 => "the previous insertion moved paint binding positions",
        2 => "external inputs or pointer sheet changed",
        3 => "omitted style provenance needs full preparation",
        10 => "binding count changed",
        11 => "token or theme is outside the fixed paint proof",
        12 => "binding shape changed",
        13 => "a token edit also changed executable bindings",
        14 => "old binding is outside fixed paint literals",
        15 => "new binding is outside fixed paint literals",
        16 => "a token has a computed, nested or unsupported reader",
        17 => "no editable paint binding changed",
        18 => "plan tables changed beyond fixed paint",
        19 => "interactive look reads a paint binding",
        20 => "other executable code changed",
        21 => "no retained direct colour readers",
        22 => "a first colour changed more than the omitted paint bindings",
        _ => panic!("invalid proof {status}"),
    }
}

fn remaining(p: &Loan, q: &Loan, changes: &[u32]) -> u32 {
    web_edits_remaining(
        &p.words,
        &p.bytes,
        &q.words,
        &q.bytes,
        changes,
        &mut vec![0; 4 * p.words[2] as usize],
    )
    .unwrap()
}
// Expose map cardinality to the original private proof tests. The bitmap
// itself is indexed by every binding, including unchanged entries.
struct Changes(Vec<u32>);
#[cfg(test)]
impl Changes {
    fn len(&self) -> usize {
        self.0.iter().filter(|&&bit| bit != 0).count()
    }
}

fn changed_paint(old: &Plan, new: &Plan, token: bool, seed: Seed) -> Result<Changes, &'static str> {
    let p = Loan::new(old, token && seed != Seed::IgnoreTheme);
    let q = Loan::new(new, false);
    let mut changes = vec![0; old.bindings.len()];
    let mut mask = vec![0; old.theme.len()];
    let status = web_edits_compare(
        &p.words,
        &p.bytes,
        &q.words,
        &q.bytes,
        token,
        &mut changes,
        &mut mask,
    )
    .unwrap();
    if status > 1 {
        return Err(refusal(status));
    }
    if !tables(old, new, status == 1, &mask, false, seed) {
        return Err(refusal(18));
    }
    let r = remaining(&p, &q, &changes);
    if r != 0 {
        return Err(refusal(r));
    }
    Ok(Changes(changes))
}
fn leaf(plan: &WebPlan, row: &BindingsRow, v: &Value, buf: &mut Vec<u8>) -> [u32; 3] {
    let start = ix(buf.len());
    match crate::mode::leaf(plan, row, v, &[0].into(), &mut Census::default()) {
        Ok((decl, themed)) => {
            buf.extend(decl.text.as_bytes());
            [
                start,
                ix(decl.text.len()),
                1 | (themed as u32) << 1
                    | (decl.root_height as u32) << 2
                    | (decl.paired as u32) << 3,
            ]
        }
        Err(_) => [start, 0, 0],
    }
}
impl Publication {
    #[cfg(test)]
    pub fn assert_same(&self, other: &Self) {
        assert!(
            self.plan.encode() == other.plan.encode(),
            "accepted encoded plans differ"
        );
        assert!(
            self.records.iter().eq(other.records.iter()),
            "accepted declaration positions differ"
        );
        assert_eq!(self.readers, other.readers, "accepted paint reader sets");
        assert_eq!(self.has_omitted_sites, other.has_omitted_sites);
        assert_eq!(self.omitted, other.omitted);
        assert_eq!(self.environment, other.environment);
        assert_eq!(self.pointer, other.pointer);
    }

    pub fn delta(
        &self,
        plan: &WebPlan,
        (environment, pointer): (&str, &str),
        token: bool,
        author_color: Option<&str>,
        shift: Shift,
        #[cfg(test)] seed: Seed,
    ) -> Result<Delta, &'static str> {
        #[cfg(not(test))]
        let seed = Seed::None;
        let status = web_paint_delta(
            self.retired,
            self.environment.as_bytes(),
            environment.as_bytes(),
            self.pointer.as_bytes(),
            pointer.as_bytes(),
            author_color.is_some(),
            token,
            self.has_omitted_sites,
        )
        .unwrap();
        if status == 4 {
            return self.author_color(plan, author_color.unwrap(), shift, seed);
        }
        if status != 0 {
            return Err(refusal(status));
        }
        let Changes(changed) = changed_paint(&self.plan, plan, token, seed)?;
        let mut flags = changed.clone();
        if seed == Seed::DropReaderSet {
            if let Some(first) = flags.iter_mut().find(|v| **v != 0) {
                *first = 0;
            }
        }
        let mut sites = vec![0; self.readers.len() / 2];
        let n = web_edits_affected(&flags, &self.readers, &mut sites).unwrap();
        if n == -5 {
            return Err("no retained reader for a paint binding");
        }
        let mut records = Vec::new();
        let mut styles = BTreeMap::new();
        let old = WebPlan::new(&self.plan);
        for &key in &sites[..usize::try_from(n).unwrap()] {
            let site = key as usize;
            let record = self
                .records
                .handle(site)
                .and_then(|h| self.records.payload(h))
                .ok_or("no unique retained record for a paint site")?;
            let mut decls = vec![];
            let mut rows = vec![];
            for (id, span) in &record.parts {
                rows.extend([ix(*id), ix(span.start), ix(span.end)]);
                if changed[*id] != 0 {
                    let row = plan
                        .bindings
                        .get(*id)
                        .ok_or("paint binding is missing from the candidate")?;
                    let a = value(&self.plan, self.plan.bindings.get(*id).unwrap().expr).unwrap();
                    let b = if token {
                        a.clone()
                    } else {
                        value(plan, row.expr).unwrap()
                    };
                    rows.push(1);
                    rows.extend(leaf(&old, &row, &a, &mut decls));
                    rows.extend(leaf(plan, &row, &b, &mut decls));
                } else {
                    rows.extend([0; 7]);
                }
            }
            let mut parts = vec![0; 3 * record.parts.len()];
            let mut css = vec![0; record.css.len() + decls.len()];
            let len = web_edits_render(
                record.css.as_bytes(),
                &decls,
                &rows,
                token,
                &mut css,
                &mut parts,
            )
            .unwrap();
            match len {
                -6 => return Err("the paint binding differs from its retained declaration"),
                -7 => return Err("the candidate needs a different declaration shape"),
                -8 => return Err("the paint binding changes the document scheme"),
                _ => css.truncate(len.try_into().unwrap()),
            }
            let publish = web_edits_changed(record.css.as_bytes(), &css).unwrap();
            let css = String::from_utf8(css).unwrap();
            if publish {
                styles.insert(site, css.clone());
            }
            let parts = parts
                .chunks_exact(3)
                .map(|r| (r[0] as usize, r[1] as usize..r[2] as usize))
                .collect();
            records.push((site, Record { css, parts }));
        }
        if styles.is_empty() {
            return Err("paint declarations did not change");
        }
        Ok(Delta {
            styles,
            shift,
            records,
            dial_sites: vec![],
            paired_color: false,
        })
    }

    fn author_color(
        &self,
        plan: &WebPlan,
        name: &str,
        shift: Shift,
        seed: Seed,
    ) -> Result<Delta, &'static str> {
        let names = &self.omitted.data;
        let mut words = vec![0; 3 * (self.omitted.rows.len() / 5)];
        let n = web_edits_dial(names, &self.omitted.rows, name.as_bytes(), &mut words).unwrap();
        words.truncate(n.try_into().unwrap());
        let p = Loan::new(&self.plan, false);
        let q = Loan::new(plan, false);
        let mut mask = vec![0; plan.theme.len()];
        let mut added = vec![0; 2 * (words.len() / 3)];
        let status = web_edits_added(
            &p.words, &p.bytes, &q.words, &q.bytes, &names, &words, &mut mask, &mut added,
        )
        .unwrap();
        if status > 1 {
            return Err(refusal(status));
        }
        if !tables(&self.plan, plan, status == 1, &mask, true, seed) || remaining(&p, &q, &[]) != 0
        {
            return Err(refusal(22));
        }
        let mut styles = BTreeMap::new();
        let mut dial_sites = vec![];
        let mut paired_color = false;
        for (triple, ids) in words
            .chunks_exact(3)
            .zip(added.chunks_exact(2))
            .skip(usize::from(seed == Seed::DropReaderSet))
        {
            let site = triple[0] as usize;
            let record = self
                .records
                .handle(site)
                .and_then(|h| self.records.payload(h))
                .ok_or("no unique retained record for a restored colour reader")?;
            let row = plan.bindings.get(ids[0] as usize).unwrap();
            let mut data = vec![];
            let flags = leaf(plan, &row, &value(plan, row.expr).unwrap(), &mut data)[2];
            let mut dst = vec![0; record.css.len() + data.len()];
            let following = if seed == Seed::AppendColor {
                u32::MAX
            } else {
                ids[1]
            };
            match web_edits_author_color(
                record.css.as_bytes(),
                &data,
                flags,
                following,
                &record.words(),
                &mut dst,
            )
            .unwrap()
            {
                -5 => return Err("the restored colour has no fixed declaration"),
                -6 => return Err("the restored colour changes the declaration policy"),
                n => dst.truncate(n.try_into().unwrap()),
            }
            paired_color |= flags & 8 != 0;
            styles.insert(site, String::from_utf8(dst).unwrap());
            dial_sites.push((site, StyleId::TextColor.name()));
        }
        Ok(Delta {
            styles,
            shift,
            records: Vec::new(),
            dial_sites,
            paired_color,
        })
    }
}
#[cfg(test)]
#[path = "../tests/paint_edits/proof_plans.rs"]
mod tests;
