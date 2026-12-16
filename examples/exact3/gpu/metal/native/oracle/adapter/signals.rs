// Each SDK block owns a single local destination and a single ticket.
// The guard spans only K's state transition. The callback may reenter.
struct Delivery(std::sync::Mutex<gm_callbacks::GmSignal>);

impl Delivery {
    fn open(tag: u32) -> Self {
        let mut signal = gm_callbacks::GmSignal::default();
        assert!(gm_callbacks::gm_signal_open(&mut signal, tag, 1, 1).unwrap());
        Self(std::sync::Mutex::new(signal))
    }

    fn finish(&self, ok: bool, status: u64) -> u32 {
        let mut signal = self.0.lock().unwrap();
        gm_callbacks::gm_signal_finish(
            &mut signal,
            1,
            ok,
            true,
            status,
            MTLCommandBufferStatus::Completed.0 as u64,
        )
        .unwrap()
    }
}
