fn ibx_key(raw: &str) -> Vec<u8> {
    if u32::try_from(raw.len()).is_err() {
        return Vec::new();
    }
    let room = raw
        .len()
        .saturating_mul(6)
        .clamp(64, u32::MAX as usize - 14);
    let mut host = vec![0; room];
    let mut key = vec![0; host.len() + 14];
    let n = crate::k::ibx_origin(raw.as_bytes(), &mut host, &mut key).unwrap();
    key.truncate(n as usize);
    key
}

impl IbexActorRuntime {
    fn set_label(&mut self, slot: u32, text: &str) {
        let n = self.label_bytes.len();
        let need = n - self.labels[slot as usize].size as usize + text.len();
        u32::try_from(need).expect("K timer label pool");
        self.label_bytes.resize(n.max(need), 0);
        let end = crate::k::ibx_set_label(
            &mut self.labels,
            &mut self.label_bytes,
            n as u32,
            slot,
            text.as_bytes(),
        )
        .unwrap();
        self.label_bytes.truncate((end - 1) as usize);
    }
}
