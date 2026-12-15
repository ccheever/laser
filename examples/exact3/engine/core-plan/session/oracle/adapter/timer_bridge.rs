impl Port {
    pub(super) fn timer_view(&self, index: usize) -> ([u64;7], Vec<u8>) {
        let mut view = [0; 8];
        view[0] = index as u64;
        let mut host = self.0.borrow_mut();
        let status = host.send(0, 131, &[], &[], &mut view).unwrap();
        let words = view[..7].try_into().unwrap();
        let size = view[7] as usize;
        if status == 0 {
            return (words, Vec::new());
        }
        assert_eq!(status, 6);
        let mut buffer = vec![0; 8 + size.div_ceil(8)];
        buffer[0] = index as u64;
        assert_eq!(host.send(0, 131, &[], &[], &mut buffer).unwrap(), 0);
        let bytes = buffer[8..].iter().flat_map(|w| w.to_le_bytes()).take(size).collect();
        (words, bytes)
    }

    pub(super) fn timer_adjust(&self, index: usize, row: &[u64;7]) {
        let mut msg = [index as u64];
        assert_eq!(self.0.borrow_mut().send(0, 130, &[], row, &mut msg).unwrap(), 0);
    }
}

// One outstanding batch has exclusive publication rights. If staging
// or the surrounding turn fails, drop closes the pending K image.
#[derive(Default)]
pub(super) struct TimerBatch {
    port: Option<Port>,
    count: usize,
}

impl TimerBatch {
    pub(super) fn begin(port: &Port) -> Self {
        assert_eq!(port.call(132, &mut [0;10]), 0);
        Self {port: Some(port.clone()), count: 0}
    }

    pub(super) fn push(&self, index: usize, row: &[u64;7], key: &[u8]) {
        let mut msg = [index as u64];
        let mut host = self.port.as_ref().unwrap().0.borrow_mut();
        assert_eq!(host.send(0, 133, key, row, &mut msg).unwrap(), 0);
    }

    pub(super) fn seal(mut self) -> Self {
        let mut msg = [0;10];
        assert_eq!(self.port.as_ref().unwrap().call(134, &mut msg), 0);
        self.count = msg[0] as usize;
        self
    }

    pub(super) fn len(&self) -> usize { self.count }
    pub(super) fn is_empty(&self) -> bool { self.count == 0 }

    pub(super) fn publish(mut self, slots: &mut [super::timers::TimerSlot]) {
        let Some(port) = self.port.take() else { return };
        #[cfg(test)]
        if std::env::var("CP_TIMER_FAULT").as_deref()==Ok("skip") {
            assert_eq!(port.call(136, &mut [0;10]), 0);
            return;
        }
        let mut msg = [0;10];
        msg[0] = self.count as u64;
        assert_eq!(port.call(135, &mut msg), 0);
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K timer publication {} {}", slots.len(), self.count);
        }
        for (i, slot) in slots.iter_mut().enumerate() {
            let words = port.timer_view(i).0;
            #[cfg(test)]
            let words = if std::env::var("CP_TIMER_FAULT").as_deref() == Ok("reply") {
                [0, words[1], words[2], words[3], words[4], words[5], words[6]]
            } else {
                words
            };
            slot.project(words);
        }
    }
}

impl Drop for TimerBatch {
    fn drop(&mut self) {
        if let Some(port) = self.port.take() {
            assert_eq!(port.call(136, &mut [0;10]), 0);
        }
    }
}
