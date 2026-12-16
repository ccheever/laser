    #[inline(never)]
    pub fn push(&mut self, command: Command) {
        use crate::frame_contract as c;
        let mut cursor = c::RcWriter {written: self.written, ..Default::default()};
        assert_eq!(c::rc_writer_append(&mut cursor, 1, 0, 0, true, false).unwrap(), 0);
        if cursor.count == 1 { self.commands.push(command); }
    }

    fn extend(&mut self, data: &[u8], upload: bool) -> Option<ByteRange> {
        use crate::frame_contract as c;
        // ByteRange only narrows the starting offset. The final append
        // can cross 4 GiB. Keep loans bounded even in that last window.
        let mut cursor = c::RcWriter {written: self.written, ..Default::default()};
        if data.is_empty() && upload {
            c::rc_writer_buffer(&mut cursor, 1, 0, 0).unwrap();
            if cursor.count == 0 { return None; }
        }
        let offset = u32::try_from(self.bytes.len()).expect("a frame's bytes fit 4 GiB");
        let mut first = true;
        for chunk in data.chunks(u32::MAX as usize) {
            cursor.length = 0;
            let size = chunk.len() as u32;
            let start = if first && upload {
                c::rc_writer_buffer(&mut cursor, 1, size, size).unwrap()
            } else {
                c::rc_writer_append(&mut cursor, 1, size, size, false, upload).unwrap()
            };
            assert_eq!(start, 0);
            let at = self.bytes.len();
            self.bytes.resize(at + cursor.length as usize, 0);
            assert!(k::rc_frame_copy(chunk, &mut self.bytes[at..]).unwrap());
            first = false;
        }
        self.written = cursor.written;
        Some(ByteRange { offset, length: data.len() as u32 })
    }

    pub(crate) fn arena(&mut self, data: &[u8]) -> ByteRange {
        self.extend(data, false).unwrap()
    }

    #[inline]
    pub fn write(&mut self, buffer: Handle<Buffer>, offset: u64, data: &[u8]) {
        if let Some(bytes) = self.extend(data, true) {
            self.commands.push(Command::WriteBuffer { buffer, offset, bytes });
        }
    }

