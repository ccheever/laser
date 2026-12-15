use crate::kernel::*;
pub use exact_module_schema::Target;
pub struct ClipboardWriter([u64; 6]);
impl ClipboardWriter {
    pub fn open(session: u64, generation: u64, target: Target, granted: bool) -> Option<Self> {
        let mut w = Self([0; 6]);
        clip_writer_open(
            session,
            generation,
            target == Target::Tvos,
            granted,
            &mut w.0,
        )
        .unwrap()
        .then_some(w)
    }
    pub(crate) fn bytes(&mut self, b: &[u8], foreground: bool) -> Option<u64> {
        std::num::NonZeroU64::new(clip_begin(&mut self.0, b, foreground).unwrap()).map(Into::into)
    }
    pub fn begin(&mut self, text: &str, foreground: bool) -> Option<u64> {
        if !clip_limit(text.len() as u64).unwrap() {
            return None;
        }
        self.bytes(text.as_bytes(), foreground)
    }
    fn close(&mut self) {
        clip_close_writer(&mut self.0).unwrap();
    }
    pub fn finish(&mut self, request: u64, succeeded: bool) -> bool {
        clip_finish(&mut self.0, request, succeeded).unwrap()
    }
}
impl Drop for ClipboardWriter {
    fn drop(&mut self) {
        self.close();
    }
}
