#[derive(Default)]
struct Doc {
    rows: Vec<u32>,
    cells: Vec<u64>,
    ranges: Vec<u32>,
    edges: Vec<u32>,
    bytes: Vec<u8>,
}
impl Doc {
    fn range(&mut self, start: usize, end: usize) -> u32 {
        let id = self.ranges.len() / 2;
        self.ranges.extend([start as u32, end as u32]);
        id as u32
    }
    fn text(&mut self, word: &str) -> u32 {
        let start = self.bytes.len();
        self.bytes.extend(word.as_bytes());
        self.range(start, self.bytes.len())
    }
    fn list(&mut self, words: Vec<u32>) -> u32 {
        let start = self.edges.len();
        self.edges.extend(words);
        self.range(start, self.edges.len())
    }
    fn ty(&mut self, t: &T) -> u32 {
        let (tag, mut fields) = match t {
            T::Enum(v, _) => {
                let ss = v.iter().map(|w| self.text(w)).collect();
                (0, vec![self.list(ss)])
            }
            T::Id(s, c, _) => (1, vec![self.text(s), *c as u32]),
            T::Named(s, _) => (2, vec![self.text(s)]),
            T::Option(t, _) => (3, vec![self.ty(t)]),
            T::List(t, _) => (4, vec![self.ty(t)]),
            T::BoundedList(t, n, _) => (5, vec![self.ty(t), n.get()]),
            T::Action(Some(params), _) => {
                let ps = params.iter().map(|p| self.ty(p)).collect();
                (6, vec![self.list(ps)])
            }
            T::Action(None, _) => (6, vec![u32::MAX]),
            T::Infer(_) => (7, vec![]),
        };
        fields.push(0); // span isn't inspected by Display
        let i = self.rows.len() / 4;
        let a = self.cells.len();
        self.cells.extend(fields.into_iter().map(u64::from));
        self.rows
            .extend([38, tag, a as u32, self.cells.len() as u32]);
        i as u32
    }
}
