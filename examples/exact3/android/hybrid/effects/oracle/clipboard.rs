impl Writes {
    pub fn observe(&mut self, m: Mount) {
        self.rust_observe(m);
        crate::ah_trace::emit(
            1,
            &crate::ah_trace::words(&[
                m.session,
                m.generation.into(),
                m.lifecycle as u64,
                m.account as u64,
            ]),
            &self.rust_active_ticket().to_le_bytes(),
        );
    }
    pub fn push(&mut self, s: &str) {
        self.rust_push(s);
        crate::ah_trace::emit(2, s.as_bytes(), &[]);
    }
    pub fn next(&mut self) -> Option<(u64, String)> {
        let v = self.rust_next();
        let mut b = Vec::new();
        if let Some((id, s)) = &v {
            b.extend(id.to_le_bytes());
            b.extend(s.as_bytes());
        }
        crate::ah_trace::emit(3, &[], &b);
        v
    }
    pub fn active_ticket(&self) -> u64 {
        let v = self.rust_active_ticket();
        crate::ah_trace::emit(4, &[], &v.to_le_bytes());
        v
    }
    pub fn finish(&mut self, id: u64, ok: bool) {
        self.rust_finish(id, ok);
        crate::ah_trace::emit(
            5,
            &crate::ah_trace::words(&[id, ok.into()]),
            &self.rust_active_ticket().to_le_bytes(),
        );
    }
}
#[test]
fn ah_mount_boundaries() {
    crate::ah_trace::emit(0, &[], &[]);
    let mut w = Writes::default();
    w.push("cold");
    let _ = w.next();
    let mut m = Mount {
        session: 0,
        generation: 0,
        lifecycle: 1,
        account: -1,
    };
    for k in 0..7 {
        match k {
            1 => m.account = 0,
            2 => m.session = 1,
            3 => m.generation = 1,
            4 => m.lifecycle = -1,
            5 => m.account = 1,
            6 => m.lifecycle = 0,
            _ => {}
        }
        w.observe(m);
        w.push("");
        w.push("🦑");
        w.observe(m);
        let id = w.next().map_or(0, |p| p.0);
        w.finish(id + 1, false);
        w.finish(id, true);
        let _ = w.next();
        w.push("cancel");
    }
}
