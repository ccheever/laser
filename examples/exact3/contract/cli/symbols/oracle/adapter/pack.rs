use contract_syntax::{Attr, Expr, Span};

#[derive(Default)]
pub struct Pack {
    pub rows: Vec<u8>,
    text: Vec<u8>,
    links: Vec<usize>,
}
impl Pack {
    pub fn word(&mut self, n: u32) {
        self.rows.extend(n.to_le_bytes())
    }
    pub fn count(&mut self, n: usize) {
        self.word(u32::try_from(n).unwrap())
    }
    pub fn span(&mut self, s: Span) {
        for x in [s.line, s.col, s.end_col, s.source_id] {
            self.word(x);
        }
    }
    pub fn string(&mut self, s: &str) {
        self.links.push(self.rows.len());
        self.count(self.text.len());
        self.text
            .extend(u32::try_from(s.len()).unwrap().to_le_bytes());
        self.text.extend(s.as_bytes());
    }
    pub fn opt(&mut self, s: Option<&str>) {
        match s {
            Some(s) => self.string(s),
            None => self.word(u32::MAX),
        }
    }
    pub fn finish(mut self) -> Vec<u8> {
        let offset = u32::try_from(self.rows.len()).unwrap();
        for i in self.links {
            let v = &mut self.rows[i..i + 4];
            let at = u32::from_le_bytes(v.try_into().unwrap());
            v.copy_from_slice(&offset.checked_add(at).unwrap().to_le_bytes());
        }
        self.rows.extend(self.text);
        self.rows
    }
    pub fn element(
        &mut self,
        tag: &str,
        span: Span,
        component: Option<&str>,
        path: &str,
        attrs: &[Attr],
    ) {
        self.string(tag);
        self.span(span);
        self.opt(component);
        self.string(path);
        self.count(attrs.len());
        for a in attrs {
            self.word(a.written as u32);
            self.string(&a.name);
            self.span(a.span);
            if let Expr::Str(value, at) = &a.value {
                self.string(value);
                self.span(*at)
            } else {
                self.opt(None);
                self.span(Span::default())
            }
        }
    }
}

impl Pack {
    pub fn bytes(&mut self, bytes: &[u8]) {
        self.links.push(self.rows.len());
        self.count(self.text.len());
        self.text
            .extend(u32::try_from(bytes.len()).unwrap().to_le_bytes());
        self.text.extend(bytes);
    }
    pub fn offsets(&self) -> &[usize] {
        &self.links
    }
}
