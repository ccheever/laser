use super::{entry, k, word, HoleInfo, Span, TypeError};
use std::{collections::BTreeMap, ops::Deref, sync::OnceLock};

pub(crate) struct Errors {
    rows: Vec<u32>,
    text: Vec<u8>,
    identifiers: Vec<&'static str>,
    view: OnceLock<Vec<TypeError>>,
}
impl Default for Errors {
    fn default() -> Self {
        Self {
            rows: vec![0],
            text: Vec::new(),
            identifiers: Vec::new(),
            view: OnceLock::new(),
        }
    }
}
impl std::fmt::Debug for Errors {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.deref().fmt(f)
    }
}
fn string(text: &[u8], start: u32, n: u32) -> String {
    let at = start as usize;
    std::str::from_utf8(&text[at..at + n as usize])
        .unwrap()
        .to_owned()
}
impl Errors {
    pub(crate) fn len(&self) -> usize {
        self.rows[0] as usize
    }
    pub(crate) fn is_empty(&self) -> bool {
        self.rows[0] == 0
    }
    fn publish(&self, at: usize, n: usize) -> Vec<TypeError> {
        self.rows[1 + 10 * at..1 + 10 * (at + n)]
            .chunks_exact(10)
            .map(|r| {
                let id = self.identifiers[r[9] as usize];
                let first = r[0] as usize;
                assert_eq!(&self.text[first..first + r[1] as usize], id.as_bytes());
                TypeError {
                    id,
                    message: string(&self.text, r[2], r[3]),
                    span: Span::at(r[4], r[5], r[6], r[7]),
                }
            })
            .collect()
    }
    pub(crate) fn into_vec(mut self) -> Vec<TypeError> {
        self.view
            .take()
            .unwrap_or_else(|| self.publish(0, self.len()))
    }
    pub(crate) fn push(&mut self, e: TypeError) {
        self.submit(Some(e), 3);
    }
    pub(crate) fn split_off(&mut self, at: usize) -> Vec<TypeError> {
        let n = k::ct_sink_split(&mut self.rows, word(at)).unwrap();
        assert_ne!(n, u32::MAX);
        self.view.take();
        self.publish(at, n as usize)
    }
    pub(crate) fn retain(&mut self, mut f: impl FnMut(&TypeError) -> bool) {
        let keep = self.iter().map(|e| f(e) as u8).collect::<Vec<_>>();
        assert_eq!(k::ct_sink_retain(&mut self.rows, &keep), Ok(true));
        self.view.take();
    }
    pub(super) fn submit(&mut self, e: Option<TypeError>, op: u32) -> u32 {
        let used = self.text.len();
        let count = self.len();
        self.rows.resize(11 + count * 10, 0);
        let row = e
            .as_ref()
            .map(|x| entry(x, &mut self.text, self.identifiers.len()))
            .unwrap_or_default();
        let ok = e.is_none() as u32;
        let w = &mut self.rows;
        let text = &self.text;
        let result = match op {
            0 => u64::from(k::ct_sink_push(w, text, &row).unwrap()) << 32,
            1 => k::ct_sink_keep(w, text, &row, ok, 1, 0).unwrap(),
            2 => u64::from(k::ct_sink_keep_unit(w, text, &row, ok).unwrap()) << 32,
            3 => u64::from(k::ct_sink_raw(w, text, &row).unwrap()) << 32,
            _ => unreachable!(),
        };
        assert_eq!(result >> 32, 0);
        if self.len() == count {
            self.text.truncate(used);
        } else {
            self.identifiers.push(e.unwrap().id);
            self.view.take();
        }
        result as u32
    }
}
impl Deref for Errors {
    type Target = [TypeError];
    fn deref(&self) -> &Self::Target {
        self.view.get_or_init(|| self.publish(0, self.len()))
    }
}
impl IntoIterator for Errors {
    type Item = TypeError;
    type IntoIter = std::vec::IntoIter<TypeError>;
    fn into_iter(self) -> Self::IntoIter {
        self.into_vec().into_iter()
    }
}
impl<'a> IntoIterator for &'a Errors {
    type Item = &'a TypeError;
    type IntoIter = std::slice::Iter<'a, TypeError>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

pub(crate) struct Holes {
    keys: Vec<u32>,
    fields: Vec<u32>,
    text: Vec<u8>,
    view: OnceLock<BTreeMap<Span, HoleInfo>>,
}
impl Default for Holes {
    fn default() -> Self {
        Self {
            keys: vec![0],
            fields: Vec::new(),
            text: Vec::new(),
            view: OnceLock::new(),
        }
    }
}
impl std::fmt::Debug for Holes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.deref().fmt(f)
    }
}
pub(crate) struct Entry<'a>(&'a mut Holes, Span);
impl Entry<'_> {
    pub(crate) fn or_insert_with(self, make: impl FnOnce() -> HoleInfo) {
        if !self.0.contains_key(&self.1) {
            self.0.insert(self.1, make())
        }
    }
}
impl Holes {
    pub(crate) fn entry(&mut self, site: Span) -> Entry<'_> {
        Entry(self, site)
    }
    pub(crate) fn contains_key(&self, site: &Span) -> bool {
        let key = [site.line, site.col, site.end_col, site.source_id];
        k::ct_sink_hole_present(&self.keys, &key).unwrap()
    }
    fn field(&mut self, s: &str) {
        self.fields.extend([word(self.text.len()), word(s.len())]);
        self.text.extend_from_slice(s.as_bytes());
    }
    pub(crate) fn insert(&mut self, site: Span, value: HoleInfo) {
        let row = [
            site.line,
            site.col,
            site.end_col,
            site.source_id,
            word(self.fields.len()),
            word(value.in_scope.len()),
            word(value.candidates.len()),
        ];
        self.field(&value.context);
        self.field(&value.expected);
        for (name, ty) in &value.in_scope {
            self.field(name);
            self.field(ty);
        }
        for s in &value.candidates {
            self.field(s);
        }
        self.keys.resize(8 + self.keys[0] as usize * 7, 0);
        assert_eq!(
            k::ct_sink_hole(&mut self.keys, &row, &self.fields, &self.text),
            Ok(0)
        );
        self.view.take();
    }
    fn publish(&self) -> BTreeMap<Span, HoleInfo> {
        let mut previous = None;
        self.keys[1..]
            .chunks_exact(7)
            .take(self.keys[0] as usize)
            .map(|r| {
                let site = Span::at(r[0], r[1], r[2], r[3]);
                assert!(previous.is_none_or(|old| old < site));
                previous = Some(site);
                let mut items = self.fields[r[4] as usize..].chunks_exact(2);
                let mut get = || {
                    let x = items.next().unwrap();
                    string(&self.text, x[0], x[1])
                };
                let info = HoleInfo {
                    context: get(),
                    expected: get(),
                    in_scope: (0..r[5]).map(|_| (get(), get())).collect(),
                    candidates: (0..r[6]).map(|_| get()).collect(),
                };
                (site, info)
            })
            .collect()
    }
    pub(crate) fn into_map(mut self) -> BTreeMap<Span, HoleInfo> {
        self.view.take().unwrap_or_else(|| self.publish())
    }
}
impl Deref for Holes {
    type Target = BTreeMap<Span, HoleInfo>;
    fn deref(&self) -> &Self::Target {
        self.view.get_or_init(|| self.publish())
    }
}
impl From<Errors> for Vec<TypeError> {
    fn from(e: Errors) -> Self {
        e.into_vec()
    }
}
