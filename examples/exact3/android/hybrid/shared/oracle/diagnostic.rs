use crate::ah_k as k;

#[derive(Default)]
pub(crate) struct Diagnostic {
    words: [u32; 3],
    bytes: Vec<u8>,
}
impl Diagnostic {
    pub(crate) fn clear(&mut self) {
        self.set(0, 0, "", "");
    }
    pub(crate) fn set(&mut self, tag: u32, code: u32, text: &str, fix: &str) {
        loop {
            let count = k::ah_message_write(
                &mut self.words,
                &mut self.bytes,
                tag,
                code,
                text.as_bytes(),
                fix.as_bytes(),
            )
            .unwrap();
            assert_ne!(count, u64::MAX);
            if count <= self.bytes.len() as u64 {
                break;
            }
            self.bytes.resize(count as usize, 0);
        }
    }
}
impl std::ops::Deref for Diagnostic {
    type Target = str;
    fn deref(&self) -> &str {
        let n = k::ah_message_view(&self.words, self.bytes.len().try_into().unwrap()).unwrap();
        std::str::from_utf8(&self.bytes[..n as usize]).unwrap()
    }
}
impl std::fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self)
    }
}
