use super::{ReplyDecodeErr, ReplyWriter, RuntimeFault};

impl ReplyWriter {
    pub(super) fn write_latin1(&mut self, bytes: &[u8]) -> Result<(), ReplyDecodeErr> {
        self.append_text(bytes, false)
    }

    pub(super) fn write_utf16(&mut self, bytes: &[u8]) -> Result<(), ReplyDecodeErr> {
        self.append_text(bytes, true)
    }

    fn append_text(&mut self, bytes: &[u8], wide: bool) -> Result<(), ReplyDecodeErr> {
        let limit = self.limit_bytes;
        let refused =
            || ReplyDecodeErr::Fault(RuntimeFault::MemoryLimitExceeded { limit_bytes: limit });
        // Even the shortest encoding of a slice this large exceeds MAX_COUNT.
        // Reject it before the generated u32 ABI length conversion.
        if u32::try_from(bytes.len()).is_err() {
            return Err(refused());
        }
        let size =
            crate::k::ibx_reservation(bytes, wide, limit.saturating_sub(self.out.len()) as u64)
                .expect("K reservation trap") as usize;
        if size == 0 {
            return Err(refused());
        }
        self.make_room(size)?;
        let mark = self.out.len();
        self.out.resize(mark + size, 0);
        self.commit_text(bytes, wide, mark)
    }

    // The caller lends initialized bytes after mark. Physical capacity
    // and the logical budget can differ, including for a reused tail.
    pub(super) fn commit_text(
        &mut self,
        bytes: &[u8],
        wide: bool,
        mark: usize,
    ) -> Result<(), ReplyDecodeErr> {
        let limit = self.limit_bytes;
        let refused =
            || ReplyDecodeErr::Fault(RuntimeFault::MemoryLimitExceeded { limit_bytes: limit });
        let tail = &mut self.out[mark..];
        match crate::k::ibx_string(bytes, wide, tail, 0, (limit - mark) as u64) {
            Ok(n) if n > 0 => {
                self.out.truncate(mark + n as usize);
                Ok(())
            }
            Err(error) => {
                self.out.truncate(mark);
                panic!("K string trap: {error:?}");
            }
            Ok(_) => {
                self.out.truncate(mark);
                Err(refused())
            }
        }
    }
}
