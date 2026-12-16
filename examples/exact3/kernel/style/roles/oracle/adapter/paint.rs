// Borrow each external registry once per requested resource. K projects
// the session colors and determines fallback, resolution and text.
struct Paint {
    rows: Vec<k::KsPaintRow>,
    pool: Vec<u8>,
}
impl Paint {
    #[track_caller]
    fn new(root: Packed, mode: u32) -> Self {
        let mut p = Self {
            rows: Vec::new(),
            pool: Vec::new(),
        };
        if root.tag == 2 || root.tag == 7 {
            let owner = bound();
            let s = owner.0.borrow();
            p.rows.resize(s.keys.len(), Default::default());
            assert!(k::ks_roles_layers(&s.keys, &s.tags, &s.bits, &mut p.rows).unwrap());
            let count = if root.tag == 7 { s.keys.len() } else { 1 };
            for i in 0..count {
                let request = k::ks_roles_request(
                    &s.keys,
                    &s.tags,
                    &s.bits,
                    root,
                    mode,
                    i.try_into().unwrap(),
                )
                .unwrap();
                p.borrow_resource(request);
            }
        } else {
            p.borrow_resource(root);
        }
        p
    }
    fn borrow_resource(&mut self, c: Packed) {
        let mut wide = k::KsWideValue::default();
        let mut words = Vec::new();
        let (native, stored, profiled);
        let (text, web, fallback) = match unpack(c) {
            Some(ColorValue::Platform(i)) => {
                let Some(p) = platform(i) else { return };
                native = p;
                (
                    &*native.text,
                    native.web.as_deref().unwrap_or(""),
                    Some(native.fallback),
                )
            }
            Some(ColorValue::Wide(i)) => {
                let Some(w) = super::wide::wide(i) else {
                    return;
                };
                stored = w;
                wide.dark = if stored.dark.is_some() { 5 } else { u32::MAX };
                wide.lightModern = stored.modern[0].into();
                wide.darkModern = stored.modern[1].into();
                for v in [Some(stored.light), stored.dark].into_iter().flatten() {
                    words.extend(v.c.map(f64::to_bits));
                    words.push(v.alpha.to_bits());
                    let mut flags = v.space as u64;
                    for (i, missing) in v.missing.into_iter().enumerate() {
                        flags |= (missing as u64) << (8 + i);
                    }
                    words.push(flags);
                }
                (&*stored.text, "", None)
            }
            Some(ColorValue::Profiled(i)) => {
                let Some(v) = super::profiled::profiled(i) else {
                    return;
                };
                profiled = v;
                (&*profiled.text, "", None)
            }
            _ => return,
        };
        let start = self.pool.len();
        self.pool.resize(start + text.len() + web.len(), 0);
        self.rows.push(
            k::ks_roles_attach(
                c,
                pack(fallback),
                &wide,
                &words,
                start.try_into().unwrap(),
                text.as_bytes(),
                web.as_bytes(),
                &mut self.pool,
            )
            .unwrap(),
        );
    }
    fn render(&self, c: Packed, wire: bool) -> String {
        let neutral = column() == Column::Neutral;
        let active = LIVE.get().previous != 0;
        let write = |dst: &mut [u8]| {
            k::ks_roles_render(c, &self.rows, &self.pool, neutral, active, wire, dst).unwrap()
                as usize
        };
        let mut bytes = vec![0; write(&mut [])];
        assert_eq!(write(&mut bytes), bytes.len());
        String::from_utf8(bytes).unwrap()
    }
    fn resolve(mut self, c: Packed, dark: bool) -> Color {
        let used = self.rows.len();
        let table = REPORTED.read().ok();
        let reports = table.as_ref().map_or(&[][..], |t| &t.1[..]);
        self.rows.resize(used + reports.len(), Default::default());
        let n = k::ks_roles_composite(&mut self.rows, used.try_into().unwrap(), reports).unwrap();
        Color(
            k::ks_roles_sample(
                c,
                &self.rows[..n as usize],
                dark,
                column() == Column::Neutral,
            )
            .unwrap(),
        )
    }
}
