// Borrowed projections for single-query calls. The full document has its own
// checked builder. Irrelevant fields are omitted from these input loans.
#[derive(Default)]
pub(crate) struct View<'a> {
    pub rows: Vec<u32>,
    pub cells: Vec<u64>,
    pub ranges: Vec<u32>,
    pub edges: Vec<u32>,
    pub bytes: Vec<u8>,
    pub strings: Vec<&'a str>,
}
impl<'a> View<'a> {
    pub fn row(&mut self, kind: u32, tag: u32, fields: &[u32]) -> u32 {
        let id = self.rows.len() / 4;
        let start = self.cells.len();
        self.cells.extend(fields.iter().map(|&v| v as u64));
        self.rows.extend([
            kind,
            tag,
            u32::try_from(start).unwrap(),
            u32::try_from(self.cells.len()).unwrap(),
        ]);
        id.try_into().unwrap()
    }
    pub fn word(&mut self, word: &'a str) -> u32 {
        let id = self.strings.len();
        self.strings.push(word);
        self.ranges.push(u32::try_from(self.bytes.len()).unwrap());
        self.bytes.extend_from_slice(word.as_bytes());
        self.ranges.push(self.bytes.len().try_into().unwrap());
        id.try_into().unwrap()
    }
    pub fn list(&mut self, ids: Vec<u32>) -> u32 {
        let id = self.strings.len();
        self.strings.push("");
        self.ranges.push(u32::try_from(self.edges.len()).unwrap());
        self.edges.extend(ids);
        self.ranges.push(self.edges.len().try_into().unwrap());
        id.try_into().unwrap()
    }
    pub fn control(&mut self, value: &'a Expr) -> u32 {
        match value {
            Expr::Str(s, _) => {
                let id = self.word(s);
                self.row(58, 1, &[id])
            }
            Expr::Ternary(_, a, b, _) => {
                let l = self.control(a);
                let r = self.control(b);
                self.row(58, 14, &[0, l, r])
            }
            Expr::Match { some, none, .. } => {
                let l = self.control(some);
                let r = self.control(none);
                self.row(58, 15, &[0, 0, l, r])
            }
            Expr::EnumMatch { arms, .. } => {
                let ids = arms
                    .iter()
                    .map(|arm| {
                        let id = self.control(&arm.body);
                        self.row(81, 0, &[0, id])
                    })
                    .collect();
                let list = self.list(ids);
                self.row(58, 18, &[0, 0, list])
            }
            Expr::Let { body, .. } => {
                let id = self.control(body);
                self.row(58, 22, &[0, 0, id])
            }
            _ => self.row(58, 4, &[]),
        }
    }
}
