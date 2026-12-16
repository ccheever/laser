use crate::ffi::*;
fn key_row(bytes: &mut Vec<u8>, s: &str) -> T262Row {
    let lo = bytes.len().try_into().unwrap();
    bytes.extend_from_slice(s.as_bytes());
    let hi = bytes.len().try_into().unwrap();
    T262Row {
        key: T262Span { lo, hi },
        tag: hi,
    }
}
fn checked() -> bool {
    env!("T262_CHECKED") == "yes"
}
fn increase(x: usize) -> usize {
    t262_increment(x as u64, checked()).expect("attempt to add with overflow") as usize
}

pub fn directory(path: &str) -> String {
    let r = t262_directory(path.as_bytes()).unwrap();
    path[(r >> 32) as usize..r as u32 as usize].into()
}
pub fn names_digest(names: &[String]) -> String {
    let mut data = Vec::new();
    let mut ends = vec![0];
    for s in names {
        data.extend(s.as_bytes());
        ends.push(data.len().try_into().unwrap());
    }
    let mut dst = [0; 16];
    assert!(t262_names_digest(
        &data,
        &ends,
        &mut vec![0; names.len()],
        &mut vec![0; data.len() + names.len()],
        &mut dst
    )
    .unwrap());
    String::from_utf8(dst.to_vec()).unwrap()
}
fn rendered(cap: usize, write: impl FnOnce(&mut [u8]) -> Result<u32, LaserError>) -> String {
    let mut dst = vec![0; cap.min(u32::MAX as usize)];
    let len = write(&mut dst).unwrap() as usize;
    assert!(len <= dst.len());
    dst.truncate(len);
    String::from_utf8(dst).unwrap()
}
pub fn reason(state: &State) -> Option<String> {
    let (code, text) = match state {
        State::Failed(d) | State::Trapped(d) | State::Unsupported(d) => ("", d.as_str()),
        State::Refused(c, d) => (c.as_str(), d.as_str()),
        _ => ("", ""),
    };
    let mut dst = vec![0; (code.len() + text.len() + 640).min(u32::MAX as usize)];
    let n = t262_reason(
        state.index() as u32,
        code.as_bytes(),
        text.as_bytes(),
        &mut dst,
    )
    .unwrap();
    if n == -1 {
        return None;
    }
    assert!(n >= 0);
    dst.truncate(n as usize);
    Some(String::from_utf8(dst).unwrap())
}

impl Totals {
    pub fn add(&mut self, path: &str, state: &State) {
        self.selected = increase(self.selected);
        let dir = directory(path);
        let names = self.passing.entry(dir.clone()).or_default();
        let row = self.dirs.entry(dir).or_default();
        let mut counts = row.map(|n| n as u64);
        let list =
            t262_add(&mut counts, state.index() as u32).expect("attempt to add with overflow");
        if list < 2 {
            names[list as usize].push(path.into());
        }
        if checked() {
            increase(row[state.index()]);
        }
        *row = counts.map(|n| n as usize);
        if let Some(r) = reason(state) {
            let count = self.reasons.entry(r).or_default();
            *count = increase(*count);
        }
    }
    pub fn counted(&self) -> usize {
        let values: Vec<_> = self.dirs.values().flatten().map(|n| *n as u64).collect();
        t262_sum(&values, checked()).unwrap() as usize
    }
    pub fn areas(&self) -> BTreeMap<String, Counts> {
        let mut out: BTreeMap<String, Counts> = BTreeMap::new();
        for (dir, counts) in &self.dirs {
            let end = t262_area(dir.as_bytes()).unwrap() as usize;
            let row = out.entry(dir[..end].to_string()).or_default();
            let mut acc = row.map(|n| n as u64);
            assert!(t262_accumulate(&mut acc, &counts.map(|n| n as u64), checked()).unwrap());
            *row = acc.map(|n| n as usize);
        }
        out
    }
    fn fields(&self, dir: &str, c: &Counts) -> String {
        let empty = [vec![], vec![]];
        let names = self.passing.get(dir).unwrap_or(&empty);
        rendered(200, |d| {
            t262_fields(
                &c.map(|n| n as u64),
                names_digest(&names[0]).as_bytes(),
                names_digest(&names[1]).as_bytes(),
                d,
            )
        })
    }
    pub fn ledger(&self, engine: &str) -> String {
        let mut out = rendered(256 + engine.len(), |d| {
            t262_header(engine.as_bytes(), false, d)
        });
        for (dir, c) in &self.dirs {
            let fields = self.fields(dir, c);
            out += &rendered(dir.len() + fields.len() + 2, |d| {
                t262_line(dir.as_bytes(), fields.as_bytes(), d)
            });
        }
        out
    }
    pub fn compare(&self, ledger: &str) -> Vec<String> {
        let mut bytes = vec![0; ledger.len()];
        let mut rows = vec![T262Row::default(); ledger.lines().count()];
        let mut temp = vec![0; ledger.len().saturating_add(1).min(u32::MAX as usize)];
        let n = t262_ledger_read(ledger.as_bytes(), &mut temp, &mut bytes, &mut rows).unwrap();
        assert_ne!(n, u32::MAX);
        rows.truncate(n as usize);
        let mut keys = vec![];
        let dirs: Vec<_> = self.dirs.keys().map(|d| key_row(&mut keys, d)).collect();
        let mut order = vec![0; rows.len()];
        let mut hits = vec![0; dirs.len()];
        let missing = t262_ledger_plan(&bytes, &rows, &keys, &dirs, &mut order, &mut hits).unwrap();
        let text = |a: u32, b: u32| std::str::from_utf8(&bytes[a as usize..b as usize]).unwrap();
        let fields = |r: &T262Row| text(r.key.hi, r.tag).to_owned();
        let mut diffs = vec![];
        let mut compare = |dir: &str, w: Option<String>, r: Option<String>| {
            let (a, b) = (w.is_some(), r.is_some());
            let (w, r) = (w.unwrap_or_default(), r.unwrap_or_default());
            let diff = rendered(dir.len() + w.len() + r.len() + 128, |d| {
                t262_compare(dir.as_bytes(), w.as_bytes(), r.as_bytes(), a, b, d)
            });
            if !diff.is_empty() {
                diffs.push(diff);
            }
        };
        for ((dir, c), id) in self.dirs.iter().zip(hits) {
            compare(
                dir,
                rows.get(id as usize).map(fields),
                Some(self.fields(dir, c)),
            );
        }
        for &i in &order[..missing as usize] {
            let r = &rows[i as usize];
            compare(text(r.key.lo, r.key.hi), Some(fields(r)), None);
        }
        diffs
    }
    pub fn table(rows: &BTreeMap<String, Counts>) -> String {
        let mut out = rendered(256, |d| t262_header(&[], true, d));
        let mut all = [0u64; 7];
        for (dir, row) in rows {
            let c = row.map(|n| n as u64);
            if checked() {
                t262_sum(&c, true).unwrap();
            }
            out += &rendered(256 + dir.len(), |d| t262_row(dir.as_bytes(), &c, d));
            assert!(t262_accumulate(&mut all, &c, checked()).unwrap());
        }
        if checked() {
            t262_sum(&all, true).unwrap();
        }
        out += &rendered(256, |d| t262_row(b"all", &all, d));
        out
    }
    pub fn ranked(&self) -> Vec<(&str, usize)> {
        let mut data = Vec::new();
        let mut rows = Vec::new();
        let mut counts = Vec::new();
        let mut entries = Vec::new();
        for (r, &n) in &self.reasons {
            rows.push(key_row(&mut data, r));
            counts.push(n as u64);
            entries.push((r.as_str(), n));
        }
        let mut ids = vec![0; entries.len()];
        assert!(t262_order(&data, &rows, &counts, 2, &mut ids).unwrap());
        ids.into_iter().map(|i| entries[i as usize]).collect()
    }
}
