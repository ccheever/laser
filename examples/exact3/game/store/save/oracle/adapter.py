"""The host retains and drops page tables and invokes each typed row codec."""


def install(src, stock, replace, body):
    t = (stock/'capture.rs').read_text()
    t = replace(t, '        let same = |column:', '        let tables = capture.tables.iter();', '''
        let current = self.columns.len() as u64;
        let captured = capture.tables.len() as u64;
        let check = |entries: &[u64]| {
            assert!(crate::k::gs_capture_match(current, captured, entries).unwrap(),
                "the capture is of another store; restore a capture of this store, or `open` it");
        };
        let mut batch = [0; 96];
        let mut used = 0;
        let pairs = self.columns.iter().zip(&capture.tables).zip(&capture.fallbacks)
            .map(|((c, t), f)| (c, t, *f))
            .chain([(&self.generations, &capture.generations, None), (&self.alive, &capture.alive, None)]);
        for (c, t, f) in pairs {
            batch[used] = u64::from(Rc::ptr_eq(&c.table.kind, &t.kind));
            batch[used+1] = c.fallback.map_or(u64::MAX, |v| v as u64);
            batch[used+2] = f.map_or(u64::MAX, |v| v as u64);
            used += 3;
            if used == batch.len() {
                check(&batch);
                used = 0;
            }
        }
        if used != 0 { check(&batch[..used]); }
''')
    t = t.replace('replaced.pages += if at < components { changed } else { 0 };', '''
            let mut out = [0];
            assert!(crate::k::gs_restore_charge(replaced.pages, changed, at as u64,
                components as u64, &mut out).unwrap(), "attempt to add with overflow");
            replaced.pages = out[0];''')
    (src/'capture.rs').write_text(t)
    path = src/'column/codec.rs'
    before, t = path.read_text().split('    pub fn encode_span(')
    t = replace(t, '        let mut runs:', '        // SAFETY: same as above;', '''
        // SAFETY: the non-null page is stable for this read hold.
        let words = unsafe { Kind::mask(ptr) }.each_ref().map(|c| c.get());
        let mut header = [0; 2052];
        let n = crate::k::gs_span_header(self.index(page, 0), &words[..self.page_rows()/64],
            &mut header).unwrap();
        if n == 0 { return false; }
        w.raw(&header[..n as usize]);
''')
    path.write_text(before+'    pub fn encode_span('+t)
