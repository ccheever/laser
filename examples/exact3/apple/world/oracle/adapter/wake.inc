impl WakeCallback {
    fn request(&self, closing: bool) {
        let req = crate::k::aw_wake(self.context as u64, self.signal.is_some(),
                                    self.release.is_some(), closing).unwrap();
        let target = match req.slot {
            0 => return,
            1 => self.signal,
            2 => self.release,
            _ => unreachable!(),
        };
        target.unwrap()(req.context as usize);
    }
    fn fire(&self) { self.request(false); }
}

impl Drop for WakeCallback {
    fn drop(&mut self) { self.request(true); }
}
