    #[inline(never)]
    pub fn push(&mut self, command: Command) {
        self.reserve_frame(0, 0);
        self.commands.push(command);
    }

    pub(crate) fn reserve_frame(&mut self, kind: u32, size: u32) {
        let start = crate::frame_contract::rc_frame_reserve(&mut self.prefix, kind, size).unwrap();
        assert!(start <= u32::MAX as u64, "frame reservation refused");
    }

    pub(crate) fn extend_frame(&mut self, data: &[u8], kind: u32) -> ByteRange {
        let offset = u32::try_from(self.bytes.len()).expect("a frame's bytes fit 4 GiB");
        for (i, chunk) in data.chunks(u32::MAX as usize).enumerate() {
            self.reserve_frame(if i != 0 && kind == 2 {3} else {kind}, chunk.len() as u32);
            let at = self.bytes.len();
            self.bytes.resize(at + chunk.len(), 0);
            assert!(k::rc_frame_copy(chunk, &mut self.bytes[at..]).unwrap());
        }
        ByteRange { offset, length: data.len() as u32 }
    }

    pub(crate) fn arena(&mut self, data: &[u8]) -> ByteRange {
        self.extend_frame(data, 1)
    }

    #[inline]
    pub fn write(&mut self, buffer: Handle<Buffer>, offset: u64, data: &[u8]) {
        if data.is_empty() {
            self.reserve_frame(2, 0);
            return;
        }
        let bytes = self.extend_frame(data, 2);
        self.commands.push(Command::WriteBuffer { buffer, offset, bytes });
    }
