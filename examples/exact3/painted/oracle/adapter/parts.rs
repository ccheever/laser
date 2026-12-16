// The structural wire carries only handles and grammar bytes. No literal
// production contains '@'. Expanded bytes are never scanned for handles.
#[derive(Default)]
pub struct Fields<'a>(Vec<(&'a str, bool)>);
impl<'a> Fields<'a> {
    pub fn lend(&mut self, text: &'a str, quoted: bool) -> String {
        if text.is_empty() {
            return String::new();
        }
        let id = u32::try_from(self.0.len()).expect("field count");
        self.0.push((text, quoted));
        format!("@{id:08x}")
    }
    pub fn expand(&self, frame: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(frame.len());
        let mut buf = Vec::new();
        let mut rest = frame;
        while let Some(at) = rest.iter().position(|&b| b == b'@') {
            out.extend_from_slice(&rest[..at]);
            let id = usize::from_str_radix(std::str::from_utf8(&rest[at + 1..at + 9]).unwrap(), 16)
                .unwrap();
            rest = &rest[at + 9..];
            let (mut text, quoted) = self.0[id];
            // A short first loan exercises boundaries even in small fixtures.
            let mut limit = 4;
            while !text.is_empty() {
                let mut end = text.len().min(limit);
                while !text.is_char_boundary(end) {
                    end -= 1;
                }
                let (piece, tail) = text.split_at(end);
                buf.resize(10 * end + 2, 0);
                let n = k::painted_part(piece.as_bytes(), quoted, &mut buf).unwrap();
                let len = usize::try_from(n).expect("invalid K field loan");
                let edge = usize::from(quoted);
                out.extend_from_slice(&buf[edge..len - edge]);
                text = tail;
                limit = 65536;
            }
        }
        out.extend_from_slice(rest);
        out
    }
}
