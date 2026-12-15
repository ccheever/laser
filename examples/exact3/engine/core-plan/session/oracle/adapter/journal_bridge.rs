// Only K decides which source
// indices survive each commit.
// Port owns the committed byte frames. Keep a projection only while
// Rust callers can borrow the &[String] returned by journal().
pub(super) struct Journal {
    port: Port,
    view: core::cell::OnceCell<Vec<String>>,
}

impl Journal {
    pub(super) fn new(port: Port) -> Self {
        Self {
            port,
            view: core::cell::OnceCell::new(),
        }
    }

    fn reserve_lengths(&self, lengths: &[u64]) -> Result<(), super::CoreFault> {
        if lengths.is_empty() {
            return Ok(());
        }
        match self
            .port
            .0
            .borrow_mut()
            .send(0, 49, &[], lengths, &mut [0; 10])
            .unwrap()
        {
            0 => Ok(()),
            6 => Err(super::CoreFault::AllocationRefused),
            code => panic!("journal reserve status {code}"),
        }
    }

    // A caller knowing only the number of lines can reserve their
    // headers. Settlement knows the byte lengths and reserves both.
    #[cfg(test)]
    pub(super) fn reserve(&mut self, n: usize) {
        self.reserve_lengths(&vec![0; n]).unwrap();
    }

    pub(super) fn push(&mut self, line: String) {
        let status = self
            .port
            .0
            .borrow_mut()
            .send(0, 9, line.as_bytes(), &[], &mut [0; 10])
            .unwrap();
        assert_eq!(status, 0);
        self.view.take();
    }

    pub(super) fn extend(&mut self, lines: Vec<String>) {
        for line in lines {
            self.push(line);
        }
    }

    pub(super) fn lines(&self) -> &[String] {
        self.view.get_or_init(|| {
            let mut host = self.port.0.borrow_mut();
            let mut width = [0];
            assert_eq!(host.send(0, 50, &[], &[], &mut width).unwrap(), 0);
            let mut packed = vec![0; width[0] as usize + 1];
            assert_eq!(host.send(0, 50, &[], &[], &mut packed).unwrap(), 0);
            assert_eq!(packed[0], width[0]);
            let mut lines = Vec::new();
            let mut cursor = 1;
            while cursor < packed.len() {
                let header = packed[cursor];
                assert_eq!(header as u32, 0);
                cursor += 1;
                let len = (header >> 32) as usize;
                let end = cursor + len.div_ceil(8);
                let mut bytes = Vec::with_capacity((end - cursor) * 8);
                for word in &packed[cursor..end] {
                    bytes.extend_from_slice(&word.to_le_bytes());
                }
                bytes.truncate(len);
                lines.push(String::from_utf8(bytes).unwrap());
                cursor = end;
            }
            if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
                std::eprintln!("K journal view {} words {}", lines.len(), width[0]);
            }
            lines
        })
    }

    pub(super) fn prepare(&self, mut lines: Vec<String>) -> Result<Vec<String>, super::CoreFault> {
        use super::CoreFault::AllocationRefused;
        let mut text = Vec::new();
        let mut ends = Vec::new();
        let mut ids = Vec::new();
        ends.try_reserve_exact(lines.len())
            .map_err(|_| AllocationRefused)?;
        ids.try_reserve_exact(lines.len())
            .map_err(|_| AllocationRefused)?;
        ids.resize(lines.len(), 0);
        for line in &lines {
            text.try_reserve(line.len())
                .map_err(|_| AllocationRefused)?;
            text.extend_from_slice(line.as_bytes());
            ends.push(text.len() as u64);
        }
        let answer =
            native::ffi::cp_session_once(&text, &ends, &mut ids).map_err(|_| AllocationRefused)?;
        match answer >> 32 {
            0 => (),
            6 => return Err(AllocationRefused),
            code => panic!("journal status {code}"),
        }
        let count = answer as usize;
        #[cfg(not(exact_core_no_std))]
        if !lines.is_empty() && std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K journal {} lines {}", lines.len(), count);
        }
        for (dst, &src) in ids[..count].iter().enumerate() {
            lines.swap(dst, src as usize);
            ends[dst] = lines[dst].len() as u64;
        }
        self.reserve_lengths(&ends[..count])?;
        lines.truncate(count);
        Ok(lines)
    }
}
