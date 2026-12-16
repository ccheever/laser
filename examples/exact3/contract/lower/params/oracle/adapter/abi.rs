pub fn pairs<'a>(rows: impl Iterator<Item = (&'a str, &'a str)>) -> Vec<u8> {
    let mut data = Vec::new();
    for (k, v) in rows {
        data.extend(u32::try_from(k.len()).unwrap().to_le_bytes());
        data.extend(u32::try_from(v.len()).unwrap().to_le_bytes());
        data.extend(k.as_bytes());
        data.extend(v.as_bytes());
    }
    data
}

pub fn flags(glue: (bool, bool), q: Option<char>) -> u32 {
    (glue.0 as u32) | ((glue.1 as u32) << 1) | ((q.unwrap_or_default() as u32) << 8)
}

pub fn quote(q: u32) -> Option<char> {
    char::from_u32(q).filter(|&c| c != '\0')
}

pub fn string(mut dst: Vec<u8>, n: u32) -> String {
    assert!(n as usize <= dst.len());
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}
pub fn trace(name: &str) {
    use std::io::Write;
    if let Ok(path) = std::env::var("CL_PARAMS_TRACE") {
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .unwrap();
        f.write_all(format!("{name}\n").as_bytes()).unwrap();
    }
}

// Instrumentation only. Count one observation per process and entry,
// without doing any I/O in the steady state.
#[macro_export]
macro_rules! trace_once {
    ($name:expr) => {{
        static SEEN: std::sync::Once = std::sync::Once::new();
        SEEN.call_once(|| $crate::trace($name));
    }};
}

// Borrowed document.lsrk wire format. Keep the fields outside the
// current pass empty. The owner supplies text and spans by value.
#[derive(Default)]
pub struct Syntax {
    pub rows: Vec<u32>,
    pub cells: Vec<u64>,
    pub ranges: Vec<u32>,
    pub kinds: Vec<u8>,
    pub edges: Vec<u32>,
    pub text: Vec<u8>,
}
impl Syntax {
    pub fn new() -> Self {
        let mut s = Self::default();
        s.list(&[]);
        s.string("");
        s.row(2, 0, &[0; 5]);
        s
    }
    pub fn row(&mut self, kind: u32, tag: u32, fields: &[u32]) -> u32 {
        let id = u32::try_from(self.rows.len() / 4).unwrap();
        let first = self.cells.len().try_into().unwrap();
        self.cells.extend(fields.iter().copied().map(u64::from));
        self.rows
            .extend([kind, tag, first, self.cells.len().try_into().unwrap()]);
        id
    }
    pub fn list(&mut self, items: &[u32]) -> u32 {
        let id = self.kinds.len().try_into().unwrap();
        self.kinds.push(1);
        self.ranges.push(self.edges.len().try_into().unwrap());
        self.edges.extend(items);
        self.ranges.push(self.edges.len().try_into().unwrap());
        id
    }
    pub fn string(&mut self, s: &str) -> u32 {
        let id = self.kinds.len().try_into().unwrap();
        self.kinds.push(0);
        self.ranges.push(self.text.len().try_into().unwrap());
        self.text.extend(s.as_bytes());
        self.ranges.push(self.text.len().try_into().unwrap());
        id
    }
    pub fn optional(&mut self, s: Option<&str>) -> u32 {
        s.map_or(u32::MAX, |x| self.string(x))
    }
    pub fn component(&mut self, name: u32, params: u32, view: u32, span: u32) -> u32 {
        let anatomy = self.row(13, 0, &[0, 0]);
        let members = self.row(134, 0, &[0, 0, 0]);
        let mut fields = [0; 21];
        fields[0] = name;
        fields[16..].copy_from_slice(&[view, params, anatomy, members, span]);
        self.row(39, 0, &fields)
    }
    pub fn file(&mut self, components: &[u32], app: u32, packages: &[u32], styles: &[u32]) -> u32 {
        let expressions = self.row(17, 0, &[0]);
        let names = self.row(16, 0, &[0, 0, 0, 0, expressions, u32::MAX, u32::MAX]);
        let mut fields = [0; 29];
        fields[0] = names;
        fields[1] = u32::MAX;
        fields[7] = self.list(styles);
        fields[15] = u32::MAX;
        fields[16] = app;
        fields[17] = self.list(packages);
        fields[26] = self.list(components);
        fields[27] = u32::MAX;
        self.row(20, 0, &fields)
    }
}

// The Forma parser's size/tag/line/column header and text fields.
// Unobserved condition lists and metadata stay in the borrowed Design.
#[derive(Default)]
pub struct FormaInput(pub Vec<u8>);
impl FormaInput {
    fn word(&mut self, n: u32) {
        self.0.extend(n.to_le_bytes());
    }
    fn string_field(&mut self, s: &str) {
        self.word(s.len().try_into().unwrap());
        self.0.extend(s.as_bytes());
    }
    pub fn row(&mut self, tag: u32, line: u32, col: u32, name: &str, value: &str, value_col: u32) {
        let start = self.0.len();
        for x in [0, tag, line, col] {
            self.word(x)
        }
        if tag != 11 {
            self.string_field(name)
        }
        if matches!(tag, 3..=6 | 11) {
            if tag != 11 {
                self.word(u32::MAX)
            }
            self.word(value_col);
            self.string_field(value);
        }
        let size = u32::try_from(self.0.len() - start).unwrap();
        self.0[start..start + 4].copy_from_slice(&size.to_le_bytes());
    }
    pub fn word_at(bytes: &[u8], at: usize) -> u32 {
        u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
    }
    pub fn field(bytes: &[u8], at: usize) -> String {
        let n = Self::word_at(bytes, at) as usize;
        String::from_utf8(bytes[at + 4..at + 4 + n].to_vec()).unwrap()
    }
}
