use design_styles::host::Session as StyleSession;

struct StyleBlock(RefCell<StyleSession>);

impl Default for StyleBlock {
    fn default() -> Self {
        let mut owner = StyleSession::new(1).unwrap();
        owner.create(0).unwrap();
        StyleBlock(RefCell::new(owner))
    }
}

impl StyleBlock {
    fn add(&mut self, tag: u8, key: &[u8], text: &str) {
        assert!(self.0.get_mut().add(0, tag, key, text.as_bytes()).unwrap());
    }

    fn loan(&self) -> (Vec<u8>, Vec<u32>) {
        let mut s = self.0.borrow_mut();
        let size = s.size(0).unwrap();
        let mut text = vec![0; (size >> 32) as usize];
        let mut spans = vec![0; 2 * (size as u32 as usize)];
        assert!(s.dump(0, &mut text, &mut spans).unwrap());
        (text, spans)
    }

    fn assess(&self, other: &Self, same: bool, omitted: bool, shadow: bool) -> (u32, u32) {
        let (text, spans) = other.loan();
        let w = self
            .0
            .borrow_mut()
            .assess(0, &text, &spans, same, omitted, shadow)
            .unwrap();
        let w = u32::try_from(w).unwrap();
        (w & 255, w >> 8)
    }

    fn pair(&self, scheme: &str) -> Result<Option<Self>, i32> {
        let (text, spans) = self.loan();
        let mut next = Self::default();
        match next
            .0
            .get_mut()
            .fork(0, &text, &spans, scheme.as_bytes())
            .unwrap()
        {
            0 => Ok(None),
            1 => Ok(Some(next)),
            -10 => Err(-10),
            other => panic!("invalid style snapshot {other}"),
        }
    }

    fn document(&self) -> String {
        let mut s = self.0.borrow_mut();
        let mut css = vec![0; 256];
        let mut n = s.document(0, &mut css).unwrap();
        if n <= -2 {
            css.resize((-2 - n) as usize, 0);
            n = s.document(0, &mut css).unwrap();
        }
        css.truncate(usize::try_from(n).unwrap());
        String::from_utf8(css).unwrap()
    }
}

// Large fields travel in independent native loans. Keep the directory
// in host memory and reduce the equality facts through K's sheet policy.
type StyleRows = std::collections::BTreeMap<(u8, Vec<u8>), String>;
struct Styles {
    flat: StyleBlock,
    pages: Option<StyleRows>,
    used: usize,
    limit: usize,
}
impl Default for Styles {
    fn default() -> Self {
        Self {
            flat: StyleBlock::default(),
            pages: None,
            used: 0,
            limit: 1 << 26,
        }
    }
}
impl Styles {
    fn loan(&self) -> (Vec<u8>, Vec<u32>) {
        self.flat.loan()
    }
    fn rows(&self) -> StyleRows {
        if let Some(rows) = &self.pages {
            return rows.clone();
        }
        let (text, meta) = self.flat.loan();
        let mut start = 0;
        meta.chunks_exact(2)
            .map(|f| {
                let at = start;
                let split = start + f[0] as usize;
                start = split + f[1] as usize;
                (
                    (text[at], text[at + 1..split].to_vec()),
                    String::from_utf8(text[split..start].to_vec()).unwrap(),
                )
            })
            .collect()
    }
    fn add(&mut self, tag: u8, key: &[u8], text: &str) {
        let charge = key.len() + text.len() + 8;
        if self.pages.is_none() && charge <= self.limit.saturating_sub(self.used) {
            self.flat.add(tag, key, text);
            self.used += charge;
            return;
        }
        if self.pages.is_none() {
            self.pages = Some(self.rows());
            self.flat = StyleBlock::default()
        }
        let mut name = Vec::with_capacity(key.len());
        let mut value = String::with_capacity(text.len());
        for k in key.chunks(self.limit) {
            let mut block = StyleBlock::default();
            block.add(tag, k, "");
            name.extend_from_slice(&block.loan().0[1..]);
        }
        let mut rest = text;
        while !rest.is_empty() {
            let n = rest.floor_char_boundary(self.limit.min(rest.len()));
            let mut block = StyleBlock::default();
            block.add(tag, &[], &rest[..n]);
            value.push_str(std::str::from_utf8(&block.loan().0[1..]).unwrap());
            rest = &rest[n..];
        }
        assert!(self
            .pages
            .as_mut()
            .unwrap()
            .insert((tag, name), value)
            .is_none());
    }
    fn assess(&self, b: &Self, same: bool, omitted: bool, shadow: bool) -> (u32, u32) {
        if self.pages.is_none() && b.pages.is_none() {
            return self.flat.assess(&b.flat, same, omitted, shadow);
        }
        let (left, right) = (self.rows(), b.rows());
        let (mut x, mut y) = (StyleBlock::default(), StyleBlock::default());
        for tag in [1, 2, 16, 32, 128] {
            let mut a = left.iter().filter(|((t, _), _)| *t == tag);
            let mut b = right.iter().filter(|((t, _), _)| *t == tag);
            if a.clone().eq(b.clone()) {
                continue;
            }
            if tag == 128
                && a.clone().count() == 1
                && b.clone().count() == 1
                && a.next().unwrap().0 == b.next().unwrap().0
            {
                y.add(tag, b"a", "changed");
            }
            x.add(tag, b"a", "");
        }
        x.assess(&y, same, omitted, shadow)
    }
    fn pair(&self, scheme: &str) -> Result<Option<Self>, i32> {
        if self.pages.is_none() && self.used + scheme.len() + 32 <= self.limit {
            return self.flat.pair(scheme).map(|opt| {
                opt.map(|flat| Self {
                    flat,
                    pages: None,
                    used: self.limit,
                    limit: self.limit,
                })
            });
        }
        let mut rows = self.rows();
        let keys: Vec<_> = rows
            .keys()
            .filter(|(t, _)| *t == 128)
            .map(|(_, k)| k.clone())
            .collect();
        let mut summary = StyleBlock::default();
        if !keys.is_empty() {
            summary.add(128, b"0", "");
            if keys.iter().all(|k| rows.contains_key(&(16, k.clone()))) {
                summary.add(16, b"0", "")
            } else if keys.len() > 1 {
                summary.add(128, b"1", "")
            }
        }
        let Some(paired) = summary.pair("")? else {
            return Ok(None);
        };
        let (text, meta) = paired.loan();
        let tail = *meta.last().unwrap() as usize;
        let key = keys[0].clone();
        rows.insert((16, key.clone()), String::new());
        let sheet = rows.get_mut(&(128, key)).unwrap();
        sheet.push_str(std::str::from_utf8(&text[text.len() - tail..text.len() - 1]).unwrap());
        let mut input = Self {
            limit: self.limit,
            ..Self::default()
        };
        input.add(1, &[], scheme);
        sheet.push_str(input.rows().values().next().unwrap());
        sheet.push('}');
        Ok(Some(Self {
            pages: Some(rows),
            limit: self.limit,
            ..Self::default()
        }))
    }
    fn document(&self) -> String {
        let Some(rows) = &self.pages else {
            return self.flat.document();
        };
        let mut suffix = StyleBlock::default();
        suffix.add(128, b"", "");
        let mut out = rows.iter().next_back().unwrap().1.clone();
        out.push_str(&suffix.document());
        out
    }
}
