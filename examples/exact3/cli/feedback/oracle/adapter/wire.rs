// Typed projections of the K record buffer. The caller owns storage
// until the last projected string has been copied.
#[derive(Default)]
pub struct Record {
    cells: [u64; 20],
    text: Vec<u8>,
}
impl Record {
    fn has(&self, i: usize) -> bool {
        self.cells[0] & (1 << i) != 0
    }
    fn set(&mut self, i: usize, v: u64) {
        self.cells[0] |= 1 << i;
        self.cells[i] = v
    }
    fn raw(&self, i: usize) -> &[u8] {
        let a = self.cells[i] as u32 as usize;
        &self.text[a..a + (self.cells[i] >> 32) as usize]
    }
    fn word(&self, i: usize) -> String {
        std::str::from_utf8(self.raw(i)).unwrap().to_owned()
    }
    fn span(&mut self, i: usize, start: usize) {
        self.set(i, start as u64 | (((self.text.len() - start) as u64) << 32))
    }
    fn put(&mut self, i: usize, s: &str) {
        let a = self.text.len();
        self.text.extend_from_slice(s.as_bytes());
        self.span(i, a)
    }
    fn words(&self, i: usize) -> Vec<String> {
        let mut b = self.raw(i);
        let mut names = vec![];
        while !b.is_empty() {
            let n = u32::from_le_bytes(b[..4].try_into().unwrap()) as usize;
            names.push(std::str::from_utf8(&b[4..4 + n]).unwrap().to_owned());
            b = &b[4 + n..];
        }
        names
    }
    fn list(&mut self, i: usize, words: &[String]) {
        let start = self.text.len();
        for s in words {
            self.text.extend_from_slice(&(s.len() as u32).to_le_bytes());
            self.text.extend_from_slice(s.as_bytes())
        }
        self.span(i, start)
    }
}
pub trait FileRecord: Sized {
    const KIND: u32;
    fn project(b: &Record) -> Self;
    fn pack(&self, b: &mut Record);
    fn parse(bytes: &[u8]) -> Option<Self> {
        let mut b = Record {
            cells: [0; 20],
            text: vec![0; bytes.len() * 2],
        };
        let n = k::xcli_read_record(Self::KIND, bytes, &mut b.text, &mut b.cells).unwrap();
        (n >= 0).then(|| Self::project(&b))
    }
    fn emit(&self, d: &mut Vec<u8>) {
        let mut b = Record::default();
        self.pack(&mut b);
        let start = d.len();
        let mut cap = b.text.len() + 256;
        loop {
            d.resize(start + cap, 0);
            let n = k::xcli_write_record(Self::KIND, &b.text, &b.cells, &mut d[start..]).unwrap();
            if n == -1 {
                cap *= 2;
                continue;
            }
            assert!(n >= 0);
            d.truncate(start + n as usize);
            break;
        }
    }
}
impl FileRecord for SessionMeta {
    const KIND: u32 = 0;
    fn project(b: &Record) -> Self {
        Self {
            session_id: b.word(1),
            run_id: b.has(2).then(|| b.word(2)),
            started_at: b.word(3),
            started_epoch: b.cells[4] as u64,
            last_activity_epoch: b.cells[5] as u64,
            ended_at: b.has(6).then(|| b.word(6)),
            ended_epoch: b.has(7).then(|| b.cells[7] as u64),
            sealed: b.cells[8] != 0,
            cohort_project_id: b.has(9).then(|| b.word(9)),
            base_git_head: b.has(10).then(|| b.word(10)),
        }
    }
    fn pack(&self, b: &mut Record) {
        b.put(1, &self.session_id);
        if let Some(v) = &self.run_id {
            b.put(2, v)
        }
        b.put(3, &self.started_at);
        b.set(4, self.started_epoch as u64);
        b.set(5, self.last_activity_epoch as u64);
        if let Some(v) = &self.ended_at {
            b.put(6, v)
        }
        if let Some(v) = self.ended_epoch {
            b.set(7, v as u64)
        }
        b.set(8, self.sealed as u64);
        if let Some(v) = &self.cohort_project_id {
            b.put(9, v)
        }
        if let Some(v) = &self.base_git_head {
            b.put(10, v)
        }
    }
}
impl FileRecord for CliTelemetryLine {
    const KIND: u32 = 1;
    fn project(b: &Record) -> Self {
        Self {
            id: b.word(1),
            ts: b.word(2),
            epoch: b.cells[3] as u64,
            source: b.word(4),
            component: b.word(5),
            verb: b.word(6),
            target: b.has(7).then(|| b.word(7)),
            exit: b.cells[8] as i32,
            ms: b.cells[9] as u64,
            error_codes: b.words(10),
        }
    }
    fn pack(&self, b: &mut Record) {
        b.put(1, &self.id);
        b.put(2, &self.ts);
        b.set(3, self.epoch as u64);
        b.put(4, &self.source);
        b.put(5, &self.component);
        b.put(6, &self.verb);
        if let Some(v) = &self.target {
            b.put(7, v)
        }
        b.set(8, self.exit as u64);
        b.set(9, self.ms as u64);
        b.list(10, &self.error_codes);
    }
}
impl FileRecord for FeedbackNote {
    const KIND: u32 = 2;
    fn project(b: &Record) -> Self {
        Self {
            id: b.word(1),
            ts: b.word(2),
            component: b.word(3),
            kind: b.word(4),
            area: b.has(5).then(|| b.word(5)),
            capability: b.has(6).then(|| b.word(6)),
            status: b.has(7).then(|| b.word(7)),
            error_code: b.has(8).then(|| b.word(8)),
            seam: b.has(9).then(|| b.word(9)),
            receipt_ref: b.has(10).then(|| b.word(10)),
            cost_min: b.has(11).then(|| b.cells[11] as u32),
            summary: b.word(12),
            detail: b.has(13).then(|| NoteDetail {
                expected: b.has(16).then(|| b.word(16)),
                observed: b.has(17).then(|| b.word(17)),
                workaround: b.has(18).then(|| b.word(18)),
                detail: b.has(19).then(|| b.word(19)),
            }),
            secret_matches: b.cells[14] as usize,
            high_entropy_hits: b.cells[15] as usize,
        }
    }
    fn pack(&self, b: &mut Record) {
        b.put(1, &self.id);
        b.put(2, &self.ts);
        b.put(3, &self.component);
        b.put(4, &self.kind);
        if let Some(v) = &self.area {
            b.put(5, v)
        }
        if let Some(v) = &self.capability {
            b.put(6, v)
        }
        if let Some(v) = &self.status {
            b.put(7, v)
        }
        if let Some(v) = &self.error_code {
            b.put(8, v)
        }
        if let Some(v) = &self.seam {
            b.put(9, v)
        }
        if let Some(v) = &self.receipt_ref {
            b.put(10, v)
        }
        if let Some(v) = self.cost_min {
            b.set(11, v as u64)
        }
        b.put(12, &self.summary);
        if let Some(detail) = &self.detail {
            b.set(13, 1);
            if let Some(v) = &detail.expected {
                b.put(16, v)
            }
            if let Some(v) = &detail.observed {
                b.put(17, v)
            }
            if let Some(v) = &detail.workaround {
                b.put(18, v)
            }
            if let Some(v) = &detail.detail {
                b.put(19, v)
            }
        }
        b.set(14, self.secret_matches as u64);
        b.set(15, self.high_entropy_hits as u64);
    }
}
impl FileRecord for ReceiptAck {
    const KIND: u32 = 3;
    fn project(b: &Record) -> Self {
        Self {
            ts: b.word(1),
            receipt_id: b.word(2),
            reason: b.word(3),
            secret_matches: b.cells[4] as usize,
            high_entropy_hits: b.cells[5] as usize,
        }
    }
    fn pack(&self, b: &mut Record) {
        b.put(1, &self.ts);
        b.put(2, &self.receipt_id);
        b.put(3, &self.reason);
        b.set(4, self.secret_matches as u64);
        b.set(5, self.high_entropy_hits as u64);
    }
}

pub fn load_session_meta(project_dir: &Path, sid: &str) -> Option<SessionMeta> {
    let bytes = fs::read(session_dir(project_dir, sid).join(store_name(4))).ok()?;
    SessionMeta::parse(&bytes)
}
pub fn save_session_meta(project_dir: &Path, meta: &SessionMeta) -> Result<(), String> {
    let mut bytes = vec![];
    meta.emit(&mut bytes);
    write_atomic(
        &session_dir(project_dir, &meta.session_id).join(store_name(4)),
        &bytes,
    )
}
pub fn read_jsonl<T: FileRecord>(path: &Path) -> Vec<T> {
    let raw = fs::read(path).unwrap_or_default();
    let mut cursor = [0; 3];
    let mut records = vec![];
    while k::xcli_record_line(&raw, &mut cursor).unwrap() == 1 {
        if let Some(item) = T::parse(&raw[cursor[1] as usize..cursor[2] as usize]) {
            records.push(item)
        }
    }
    records
}
fn append_single_jsonl<T: FileRecord>(path: &Path, item: &T) -> Result<(), String> {
    let mut bytes = vec![];
    item.emit(&mut bytes);
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| e.to_string())?;
    f.write_all(&bytes).map_err(|e| e.to_string())
}
