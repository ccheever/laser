use contract_syntax::{Attr, Expr};
pub(crate) struct Stream<'a> {
    pub text: Vec<u8>,
    pub rows: Vec<u32>,
    sources: Vec<(u32, &'a str)>,
    pub end: u32,
}
impl<'a> Stream<'a> {
    fn string(&mut self, s: &'a str) -> [u32; 2] {
        let a = u32::try_from(self.text.len()).unwrap();
        self.sources.push((a, s));
        self.text.extend_from_slice(s.as_bytes());
        [a, u32::try_from(self.text.len()).unwrap()]
    }

    pub fn new(attrs: impl IntoIterator<Item = &'a Attr>, y: &'a str) -> Self {
        let mut result = Self {
            text: vec![],
            rows: vec![],
            sources: vec![],
            end: 0,
        };
        for word in ["visible", "auto", "hidden", y] {
            result.string(word);
        }
        result.end = u32::try_from(result.text.len()).expect("projection exceeds the K u32 limit");
        for a in attrs {
            let range = result.string(&a.name);
            result.rows.extend(range);
            let pos = result.rows.len();
            result.rows.push(0);
            let mut stack = vec![&a.value];
            while let Some(e) = stack.pop() {
                let (kind, [start, end]) = match e {
                    Expr::None(_) => (0, [0, 0]),
                    Expr::Str(s, _) => (1, result.string(s)),
                    Expr::Ternary(_, a, b, _) => {
                        stack.extend([b.as_ref(), a.as_ref()]);
                        (4, [0, 0])
                    }
                    Expr::Match { some, none, .. } => {
                        stack.extend([none.as_ref(), some.as_ref()]);
                        (4, [1, 1])
                    }
                    Expr::Let { body, .. } => {
                        stack.push(body);
                        (5, [0, 0])
                    }
                    _ => (6, [0, 0]),
                };
                result.rows.extend([kind, start, end]);
                result.rows[pos] = result.rows[pos]
                    .checked_add(1)
                    .expect("too many expression nodes");
            }
        }
        result
    }
    pub fn axis(&self, x: u64) -> Option<&'a str> {
        if x == u64::MAX {
            return None;
        }
        let a = (x >> 32) as u32;
        let b = x as u32;
        let (off, s) = self.sources[self.sources.partition_point(|(off, _)| *off <= a) - 1];
        Some(&s[(a - off) as usize..(b - off) as usize])
    }
}
