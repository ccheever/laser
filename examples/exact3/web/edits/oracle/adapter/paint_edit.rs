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

// K owns the handle index and writes both backing buffers. The adapter
// lends immutable views and releases a displaced slot on replacement.
#[derive(Default, Clone, PartialEq)]
struct Buffers {
    css: Vec<u8>,
    parts: Vec<u32>,
}
#[derive(Default, Clone)]
pub(crate) struct Records {
    rows: Vec<u32>,
    backing: Vec<Buffers>,
}
impl Records {
    fn handle(&self, site: usize) -> Option<u32> {
        let at = web_edits_find(&self.rows, ix(site)).unwrap();
        usize::try_from(at).ok().map(|i| self.rows[i + 1])
    }
    fn payload(&self, h: u32) -> Option<&Buffers> {
        h.checked_sub(1).map(|i| &self.backing[i as usize])
    }
    fn iter(&self) -> impl Iterator<Item = (usize, Option<&Buffers>)> {
        self.rows
            .chunks_exact(2)
            .map(|r| (r[0] as usize, self.payload(r[1])))
    }
    fn put(&mut self, site: usize, record: Option<Record>) {
        let prior = self.handle(site).unwrap_or_default();
        let handle = u32::try_from(
            web_edits_handle(prior, ix(self.backing.len()), record.is_some()).unwrap(),
        )
        .unwrap();
        let mut payload = Buffers::default();
        if let Some(r) = record {
            let parts = r.words();
            payload.css.resize(r.css.len(), 0);
            payload.parts.resize(parts.len(), 0);
            assert_eq!(
                web_edits_save(
                    r.css.as_bytes(),
                    &parts,
                    &mut payload.css,
                    &mut payload.parts
                )
                .unwrap(),
                0
            );
        }
        let used = ix(self.rows.len());
        self.rows.resize(self.rows.len() + 2, 0);
        let n = web_edits_store(&mut self.rows, used, ix(site), handle).unwrap();
        self.rows.truncate(n.try_into().unwrap());
        if prior != 0 {
            self.backing[(prior - 1) as usize] = payload
        } else if handle != 0 {
            self.backing.push(payload)
        }
    }
}
fn ix(v: usize) -> u32 {
    v.try_into().expect("portable web index")
}
fn site_loan(site: &Json) -> (bool, Option<(&str, &str)>) {
    let mut slots = [None; 21];
    let mut tags = [0; 21];
    let mut numbers = [0; 21];
    let mut text = [""; 21];
    slots[0] = Some(site);
    let mut key = [0; 16];
    for i in 1..slots.len() {
        let request = usize::try_from(web_edits_site_key(ix(i), &mut key).unwrap()).unwrap();
        let name = std::str::from_utf8(&key[..request & 255]).unwrap();
        slots[i] = slots[request >> 8].and_then(|obj| obj.get(name));
        tags[i] = match slots[i] {
            None => 0,
            Some(Json::String(s)) => {
                text[i] = s;
                3
            }
            Some(Json::Number(n)) if n.is_u64() => {
                numbers[i] = n.as_u64().unwrap();
                2
            }
            _ => 1,
        };
    }
    let mut pair = [0; 2];
    let result = web_edits_site(
        &tags,
        &numbers,
        text[10].as_bytes(),
        text[11].as_bytes(),
        text[12].as_bytes(),
        text[13].as_bytes(),
        &mut pair,
    )
    .unwrap();
    assert!(result >= 0);
    (
        result & 1 != 0,
        (result & 2 != 0).then(|| (text[pair[0] as usize], text[pair[1] as usize])),
    )
}
pub(crate) fn direct_omitted_color(site: &Json) -> Option<(&str, &str)> {
    site_loan(site).1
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
            None => (0, &[][..], &[][..]),
            Some(None) => (2, &[][..], &[][..]),
            Some(Some(r)) => (1, r.css.as_slice(), r.parts.as_slice()),
        };
        match web_paint_record(
            state,
            prior,
            record.css.as_bytes(),
            parts,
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
                for triple in r.parts.chunks_exact(3) {
                    let x = plan.bindings.get(triple[0] as usize).unwrap();
                    rows.extend([
                        ix(site),
                        triple[0],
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
        let mut has_omitted_sites = false;
        for (site, entry) in sites.iter().enumerate() {
            let (omitted_here, direct) = site_loan(entry);
            let (name, token) = direct.unwrap_or_default();
            let base = omitted.data.len();
            let mut row = [0; 5];
            omitted.data.resize(base + name.len() + token.len(), 0);
            let flags = web_edits_retain(
                ix(site),
                ix(base),
                has_omitted_sites,
                omitted_here,
                direct.is_some(),
                name.as_bytes(),
                token.as_bytes(),
                &mut row,
                &mut omitted.data[base..],
            )
            .unwrap();
            assert!(flags >= 0);
            has_omitted_sites = flags & 1 != 0;
            if flags & 2 != 0 {
                omitted.rows.extend(row)
            }
        }
        Update::Replace(Some(Arc::new(Publication {
            plan,
            environment,
            pointer,
            records: self.records,
            has_omitted_sites,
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

include!("shadow.rs");
fn mode_query(read: bool, kind: exact_plan::BindingKind) -> bool {
    web_edits_read_request(read, kind as u32).unwrap()
}
include!("paint_loan.rs");

fn tables(
    old: &Plan,
    next: &Plan,
    p: &Loan,
    q: &Loan,
    same: bool,
    mask: &[u32],
    insert: bool,
    seed: Seed,
) -> bool {
    let (mut a, mut b) = (old.clone(), next.clone());
    let mut ops =
        vec![0; 3 * (3 + mask.len() + a.nodes.len() + a.bindings.len() + a.theme_slices.len())];
    let n = loop {
        match web_edits_normalize(&p.words, &q.words, mask, insert, same, &mut ops).unwrap() {
            -1 => ops.resize(ops.len().checked_mul(2).unwrap(), 0),
            n => break usize::try_from(n).unwrap(),
        }
    };
    for op in ops[..n].chunks_exact(3) {
        let i = op[1] as usize;
        let t = op[2] as usize;
        match op[0] {
            1 => {
                a.code = Default::default();
                b.code = Default::default();
            }
            2 => {
                b.theme.remove(i);
            }
            3 => b.nodes.to_mut()[i].bindings = a.nodes.get(i).unwrap().bindings,
            4 => b.bindings.clone_from(&a.bindings),
            5 => {
                a.theme[i].value = a.theme[i].name;
                b.theme[i].value = b.theme[i].name;
            }
            6 => {
                a.theme_slices[i].value = a.theme[t].name;
                b.theme_slices[i].value = b.theme[t].name;
            }
            7 => b.bindings.to_mut()[i].expr = a.bindings.get(i).unwrap().expr,
            8 | 9 => {
                if seed == Seed::SkipNodes {
                    b.nodes.clone_from(&a.nodes)
                }
                if op[0] == 8 {
                    return web_edits_tables(&a.encode(), &b.encode(), &[], &[]).unwrap();
                }
                break;
            }
            _ => unreachable!(),
        }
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

fn finish_clock(start: Option<std::time::Instant>, phase: u32, count: usize, changed: usize) {
    if start.is_none() {
        return;
    }
    let mut label = String::new();
    let mut work = serde_json::Map::new();
    let mut key = [0; 32];
    let mut value = [0];
    for slot in 0.. {
        let n = web_edits_clock(phase, slot, ix(count), ix(changed), &mut key, &mut value).unwrap();
        if n == 0 {
            break;
        }
        let k = std::str::from_utf8(&key[..usize::try_from(n).unwrap()])
            .unwrap()
            .to_owned();
        if slot == 0 {
            label = k
        } else {
            work.insert(k, value[0].into());
        }
    }
    crate::edit_timing::finish(start, &label, Json::Object(work));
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
        23 => "no unique retained record for a restored colour reader",
        24 => "the restored colour has no fixed declaration",
        25 => "the restored colour changes the declaration policy",
        _ => panic!("invalid proof {status}"),
    }
}

fn complete_proof(p: &Loan, q: &Loan, insert: bool, ok: bool, changes: &[u32]) -> u32 {
    let op = web_edits_proof_step(insert, ok, u32::MAX).unwrap();
    if op != u32::MAX {
        return op;
    }
    let r = web_edits_remaining(
        &p.words,
        &p.bytes,
        &q.words,
        &q.bytes,
        changes,
        &mut vec![0; 4 * p.words[2] as usize],
    )
    .unwrap();
    web_edits_proof_step(insert, ok, r).unwrap()
}
// Expose map cardinality to the original private proof tests. The bitmap
// itself is indexed by every binding, including unchanged entries.
struct Changes(Vec<u32>);
#[cfg(test)]
impl Changes {
    fn len(&self) -> usize {
        web_edits_cardinality(&self.0).unwrap() as usize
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
    let r = complete_proof(
        &p,
        &q,
        false,
        tables(old, new, &p, &q, status == 1, &mask, false, seed),
        &changes,
    );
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
        let comparing = crate::edit_timing::start();
        let Changes(changed) = changed_paint(&self.plan, plan, token, seed)?;
        finish_clock(
            comparing,
            0,
            plan.bindings.len(),
            web_edits_cardinality(&changed).unwrap() as usize,
        );
        let lowering = crate::edit_timing::start();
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
            for triple in record.parts.chunks_exact(3) {
                let id = triple[0] as usize;
                rows.extend(triple);
                let request = |phase: u32, leaf: &[u8], flags: u32| {
                    web_edits_leaf_request(
                        &changed,
                        triple[0],
                        token,
                        phase,
                        &record.css,
                        triple[1],
                        triple[2],
                        leaf,
                        flags,
                    )
                    .unwrap()
                };
                match request(0, &[], 0) {
                    0 => {
                        rows.extend([0; 7]);
                        continue;
                    }
                    1 => {}
                    -5 => return Err("paint binding is missing from the candidate"),
                    _ => unreachable!(),
                }
                let row = plan.bindings.get(id).unwrap();
                let a = value(&self.plan, self.plan.bindings.get(id).unwrap().expr).unwrap();
                let before = leaf(&old, &row, &a, &mut decls);
                let b = match request(1, &decls[before[0] as usize..], before[2]) {
                    2 => value(plan, row.expr).unwrap(),
                    3 => a,
                    -6 => return Err("the paint binding differs from its retained declaration"),
                    _ => unreachable!(),
                };
                let after = leaf(plan, &row, &b, &mut decls);
                match request(2, &[], after[2] | (before[2] << 4)) {
                    0 => {}
                    -7 => return Err("the candidate needs a different declaration shape"),
                    -8 => return Err("the paint binding changes the document scheme"),
                    _ => unreachable!(),
                }
                rows.push(1);
                rows.extend(before);
                rows.extend(after);
            }
            let mut parts = vec![0; record.parts.len()];
            let mut css = vec![0; record.css.len() + decls.len()];
            let len =
                web_edits_render(&record.css, &decls, &rows, token, &mut css, &mut parts).unwrap();
            match len {
                -6 => return Err("the paint binding differs from its retained declaration"),
                -7 => return Err("the candidate needs a different declaration shape"),
                -8 => return Err("the paint binding changes the document scheme"),
                _ => css.truncate(len.try_into().unwrap()),
            }
            let publish = web_edits_changed(&record.css, &css).unwrap();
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
        if !web_edits_commit_count(ix(styles.len()), false).unwrap() {
            return Err("paint declarations did not change");
        }
        finish_clock(lowering, 1, records.len(), 0);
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
        let start = web_edits_restore_begin(ix(words.len())).unwrap();
        if start != 0 {
            return Err(refusal(start));
        }
        let comparing = crate::edit_timing::start();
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
        let r = complete_proof(
            &p,
            &q,
            true,
            tables(&self.plan, plan, &p, &q, status == 1, &mask, true, seed),
            &[],
        );
        if r != 0 {
            return Err(refusal(r));
        }
        finish_clock(comparing, 0, plan.bindings.len(), added.len() / 2);
        let lowering = crate::edit_timing::start();
        let mut styles = BTreeMap::new();
        let mut dial_sites = vec![];
        let mut state = [0; 6];
        state[1] = u32::from(seed == Seed::DropReaderSet);
        let mut record = None;
        let mut data = vec![];
        let mut flags = 0;
        loop {
            let req =
                web_edits_restore(&words, &added, record.is_some(), flags, &mut state).unwrap();
            let site = state[3] as usize;
            match req {
                0 => break,
                1 => {
                    record = self
                        .records
                        .handle(site)
                        .and_then(|h| self.records.payload(h))
                }
                2 => {
                    let row = plan.bindings.get(state[4] as usize).unwrap();
                    data.clear();
                    flags = leaf(plan, &row, &value(plan, row.expr).unwrap(), &mut data)[2];
                }
                3 => {
                    let r = record.unwrap();
                    let mut dst = vec![0; r.css.len() + data.len()];
                    let following = if seed == Seed::AppendColor {
                        u32::MAX
                    } else {
                        state[5]
                    };
                    let n =
                        web_edits_author_color(&r.css, &data, flags, following, &r.parts, &mut dst)
                            .unwrap();
                    dst.truncate(n.try_into().unwrap());
                    styles.insert(site, String::from_utf8(dst).unwrap());
                    dial_sites.push((site, StyleId::TextColor.name()));
                }
                status => return Err(refusal(status)),
            }
        }
        finish_clock(lowering, 2, styles.len(), dial_sites.len());
        Ok(Delta {
            styles,
            shift,
            records: Vec::new(),
            dial_sites,
            paired_color: state[2] != 0,
        })
    }
}
#[cfg(test)]
#[path = "../tests/paint_edits/proof_plans.rs"]
mod tests;
