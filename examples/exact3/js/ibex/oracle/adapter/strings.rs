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
        let size =
            crate::k::ibx_reservation(bytes, wide, limit.saturating_sub(self.out.len()) as u64)
                .map_err(|_| refused())? as usize;
        if size == 0 {
            return Err(refused());
        }
        self.make_room(size)?;
        let mark = self.out.len();
        self.out.resize(mark + size, 0);
        let tail = &mut self.out[mark..];
        match crate::k::ibx_string(bytes, wide, tail, 0, (limit - mark) as u64) {
            Ok(n) if n > 0 => {
                self.out.truncate(mark + n as usize);
                Ok(())
            }
            _ => {
                self.out.truncate(mark);
                Err(refused())
            }
        }
    }
}
