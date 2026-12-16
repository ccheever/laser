impl EnvelopeManifest {
    fn generate(&self, ts: bool, slots: Option<&NamedSlotMap>) -> (u64, String) {
        let (s, m) = pack_manifest(self, slots);
        let mut used = vec![0; self.components.len().max(1)];
        let mut buf = vec![0; ss_bindings::extent(1024 + 8 * s.len() + m.len() * 64)];
        loop {
            let r =
                ss_bindings::ffi::ss_envelope_manifest(&s, &m, ts, &mut used, &mut buf).unwrap();
            if r as u32 == 5 {
                buf.resize(ss_bindings::grow(buf.len()), 0);
                continue;
            }
            assert_eq!(r as u32, 0);
            buf.truncate((r >> 32) as usize);
            return (used[0], String::from_utf8(buf).unwrap());
        }
    }
    pub fn envelope_digest(&self) -> u64 {
        self.generate(false, None).0
    }
    pub fn generate_typescript_sdk(&self) -> String {
        self.generate(true, None).1
    }
    pub fn generate_typescript_sdk_with_slots(&self, slots: Option<&NamedSlotMap>) -> String {
        self.generate(true, slots).1
    }
}
