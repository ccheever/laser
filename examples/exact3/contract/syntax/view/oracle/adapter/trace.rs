// Only the differential binary enables capture. Prefixes use byte sizes.
// Mutable scratch is fresh except for the frame and production rows.
struct Trace(Vec<u8>);
impl Trace {
    fn number(&mut self, n: u32) {
        self.0.extend(n.to_le_bytes());
    }
    fn bytes(&mut self, b: &[u8]) {
        self.number(view_index(b.len()));
        self.0.extend(b);
    }
    fn words(&mut self, w: &[u32]) {
        self.number(view_index(w.len()));
        for n in w {
            self.number(*n)
        }
    }
    fn begin(
        op: u32,
        pos: u32,
        tokens: &[u32],
        text: &[u8],
        f: &[u32],
        rows: &[u32],
        keys: &[u32],
        names: &[u8],
        context: &[u8],
    ) -> Option<Self> {
        std::env::var_os("CS_VIEW_TRACE")?;
        let mut t = Trace(vec![]);
        t.number(op);
        t.number(pos);
        t.words(tokens);
        t.bytes(text);
        t.words(f);
        t.words(rows);
        t.words(keys);
        t.bytes(names);
        t.bytes(context);
        Some(t)
    }
    // A step K refused for short scratch, with the lengths it was given.
    fn refused(mut self, dst: usize, events: usize, status: u32) {
        use std::io::Write;
        self.number(view_index(dst));
        self.number(view_index(events));
        self.number(status);
        std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open("refusals.bin")
            .unwrap()
            .write_all(&self.0)
            .unwrap();
    }
    fn finish(mut self, s: u32, k: u32, f: &[u32], rows: &[u32], dst: &[u8], events: &[u32]) {
        use std::io::Write;
        self.number(s);
        self.number(k);
        self.words(f);
        self.words(rows);
        self.bytes(&dst[..f[3] as usize]);
        self.words(if f[6] == NONE {
            &[]
        } else {
            &events[..4 * f[6] as usize]
        });
        std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open("calls.bin")
            .unwrap()
            .write_all(&self.0)
            .unwrap();
    }
}
