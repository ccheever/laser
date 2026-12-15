impl DeviceThread {
    fn reservation(host: bool, release: bool) -> u32 {
        let mut state = [DEVICES.get() as u64, EXCLUSIVE.get() as u64];
        let main = host && !release && MainThreadMarker::new().is_some();
        let code = gm_surfaces::gm_surfaces_claim(&mut state, host, main, release).unwrap();
        DEVICES.set(state[0] as usize);
        EXCLUSIVE.set(state[1] != 0);
        code
    }
    pub fn claim(host: bool) -> Result<Rc<Self>, String> {
        match Self::reservation(host, false) {
            0 => Ok(Rc::new(Self { host })),
            1 => Err("frame thread already owns a device; fix: detach and drop it first".into()),
            2 => Err("host device needs a frame thread; fix: make it off main".into()),
            _ => unreachable!(),
        }
    }
}
impl Drop for DeviceThread {
    fn drop(&mut self) {
        Self::reservation(self.host, true);
    }
}
