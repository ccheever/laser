use crate::ffi::*;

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
    let mut dst = vec![0; cap];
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
    let mut dst = vec![0; code.len() + text.len() + 640];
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
        let dir = directory(path);
        let row = self.dirs.entry(dir.clone()).or_default();
        let mut counts = row.map(|n| n as u64);
        let list = t262_add(&mut counts, state.index() as u32).unwrap();
        *row = counts.map(|n| n as usize);
        self.selected += 1;
        let names = self.passing.entry(dir).or_default();
        if list < 2 {
            names[list as usize].push(path.into());
        }
        if let Some(r) = reason(state) {
            *self.reasons.entry(r).or_default() += 1;
        }
    }
    pub fn counted(&self) -> usize {
        self.dirs
            .values()
            .map(|c| t262_counted(&c.map(|n| n as u64)).unwrap() as usize)
            .sum()
    }
    pub fn areas(&self) -> BTreeMap<String, Counts> {
        let mut out: BTreeMap<String, Counts> = BTreeMap::new();
        for (dir, counts) in &self.dirs {
            let end = t262_area(dir.as_bytes()).unwrap() as usize;
            let row = out.entry(dir[..end].to_string()).or_default();
            let mut acc = row.map(|n| n as u64);
            assert!(t262_merge(&mut acc, &counts.map(|n| n as u64)).unwrap());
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
            writeln!(out, "{dir} {}", self.fields(dir, c)).unwrap();
        }
        out
    }
    pub fn compare(&self, ledger: &str) -> Vec<String> {
        let mut want = BTreeMap::new();
        for line in ledger.lines() {
            let mut spans = vec![0; 2 * line.len()];
            let n = t262_tokens(line.as_bytes(), &mut spans).unwrap() as usize;
            let mut fields = spans[..n]
                .chunks_exact(2)
                .map(|r| &line[r[0] as usize..r[1] as usize]);
            if let Some(dir) = fields.next() {
                want.insert(dir, fields.collect::<Vec<_>>().join(" "));
            }
        }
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
        for (dir, c) in &self.dirs {
            compare(dir, want.remove(dir.as_str()), Some(self.fields(dir, c)));
        }
        for (dir, w) in want {
            compare(dir, Some(w), None);
        }
        diffs
    }
    pub fn table(rows: &BTreeMap<String, Counts>) -> String {
        let mut out = rendered(256, |d| t262_header(&[], true, d));
        let mut all = [0u64; 7];
        for (dir, row) in rows {
            let c = row.map(|n| n as u64);
            out += &rendered(256 + dir.len(), |d| t262_row(dir.as_bytes(), &c, d));
            assert!(t262_merge(&mut all, &c).unwrap());
        }
        out += &rendered(256, |d| t262_row(b"all", &all, d));
        out
    }
    pub fn ranked(&self) -> Vec<(&str, usize)> {
        let mut v: Vec<_> = self.reasons.iter().map(|(r, n)| (r.as_str(), *n)).collect();
        v.sort_by(|a, b| {
            t262_rank(a.0.as_bytes(), b.0.as_bytes(), a.1 as u64, b.1 as u64)
                .unwrap()
                .cmp(&0)
        });
        v
    }
}
