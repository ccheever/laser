use contract_syntax::Span;
use std::path::Path;

pub struct Rows {
    pub text: Vec<u8>,
    pub rows: Vec<u32>,
}
impl Rows {
    pub fn new() -> Self {
        Self {
            text: vec![],
            rows: vec![],
        }
    }
    pub fn push(&mut self, kind: u32, span: &Span, path: Option<&Path>, id: &str, message: &str) {
        self.rows
            .extend([kind, span.line, span.col, u32::from(path.is_some())]);
        for bytes in [
            path.map_or(&[][..], |p| p.as_os_str().as_encoded_bytes()),
            id.as_bytes(),
            message.as_bytes(),
        ] {
            self.text.extend(bytes);
            self.rows.push(self.text.len().try_into().unwrap());
        }
    }
}
