use contract_syntax::{Attr, Expr};
use std::collections::BTreeMap;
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

    // One range per distinct spelling once the pool grows beyond 64 KiB.
    // Keep the fixed prefix (including y) contiguous and preserve the
    // occurrence stream even when two occurrences borrow the same bytes.
    fn intern(&mut self, s: &'a str, pool: &mut BTreeMap<&'a str, [u32; 2]>) -> [u32; 2] {
        if self.text.len() < 65536 && s.len() < 65536 {
            return self.string(s);
        }
        *pool.entry(s).or_insert_with(|| self.string(s))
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
        let mut pool = BTreeMap::new();
        for a in attrs {
            let range = result.intern(&a.name, &mut pool);
            result.rows.extend(range);
            let pos = result.rows.len();
            result.rows.push(0);
            let mut stack = vec![&a.value];
            while let Some(e) = stack.pop() {
                let (kind, [start, end]) = match e {
                    Expr::None(_) => (0, [0, 0]),
                    Expr::Str(s, _) => (1, result.intern(s, &mut pool)),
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
