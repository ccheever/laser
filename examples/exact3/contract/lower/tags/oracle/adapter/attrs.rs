use contract_syntax::{Attr, Expr, Span, UnOp};

pub struct Stream {
    pub data: Vec<u8>,
    pub offsets: Vec<u32>,
}

impl Stream {
    pub fn new() -> Self {
        Self {
            data: Vec::new(),
            offsets: Vec::new(),
        }
    }
    pub fn push(&mut self, name: &str, value: &Expr) {
        use contract_syntax::TemplatePart;
        let mut inner = value;
        let mut depth: usize = 0;
        while let Expr::Unary(UnOp::Neg, e, _) = inner {
            inner = e;
            depth += 1;
        }
        let (kind, payload) = match (inner, depth) {
            (Expr::Str(word, _), 0) => (1, word.as_bytes().to_vec()),
            (Expr::Bool(v, _), 0) => (2 + *v as usize, vec![]),
            (Expr::Number(n, _), d) => {
                (if d == 0 { 4 } else { 6 - d % 2 }, n.to_le_bytes().to_vec())
            }
            (Expr::Call(name, _, _), 0) => (7, name.as_bytes().to_vec()),
            (Expr::Template(parts, _), 0) => (
                8,
                parts
                    .iter()
                    .filter_map(|p| match p {
                        TemplatePart::Text(t) => Some(t.as_bytes()),
                        _ => None,
                    })
                    .flatten()
                    .copied()
                    .collect(),
            ),
            _ => (0, vec![]),
        };
        self.offsets.push(self.data.len().try_into().unwrap());
        self.data.push(kind as u8);
        self.data
            .extend(u32::try_from(name.len()).unwrap().to_le_bytes());
        self.data
            .extend(u32::try_from(payload.len()).unwrap().to_le_bytes());
        self.data.extend(name.as_bytes());
        self.data.extend(payload);
    }
    pub fn attrs(attrs: &[Attr]) -> Self {
        let mut stream = Self::new();
        for a in attrs {
            stream.push(&a.name, &a.value);
        }
        stream
    }
    pub fn fixed(tag: &super::Tag) -> Self {
        let mut stream = Self::new();
        for &(id, value) in tag.fixed_styles {
            stream.push(id.name(), &Expr::Str(value.into(), Span::default()));
        }
        stream
    }
}
