// The K event and byte prefixes are the sole parse result. The Rust
// projection borrows them while constructing the public enum values.
struct GridRead {
    events: Vec<u64>,
    spans: Vec<u64>,
    shape: Vec<u64>,
    bytes: Vec<u8>,
}
fn grow_grid(n: usize) -> usize {
    let next = n.saturating_mul(2).min(u32::MAX as usize);
    assert!(next > n, "grid exceeds one K slice");
    next
}
impl GridRead {
    fn parse(s: &str) -> Option<Self> {
        let mut n = 24;
        loop {
            let mut shape=vec![0;n];
            let mut events = vec![0; n];
            let mut spans = vec![0; n];
            let mut bytes = vec![0; n.saturating_mul(4).min(u32::MAX as usize)];
            let count = k::ks_grid_tracks_parse(s.as_bytes(), &mut shape, &mut spans,
                                                 &mut bytes, &mut events).unwrap();
            match count {
                0 => return None,
                u32::MAX => n = grow_grid(n),
                _ => {
                    events.truncate(count as usize);
                    return Some(Self { events, spans, shape, bytes });
                }
            }
        }
    }
    fn text(&self, index: usize) -> &str {
        let span = self.spans[index];
        let p = span as u32 as usize;
        std::str::from_utf8(&self.bytes[p..p + (span >> 32) as usize]).unwrap()
    }
    fn calculation(&self, index: usize, canonical: bool) -> Option<Vec<u64>> {
        let mut n = 32usize;
        loop {
            let mut tree = vec![0; n];
            let size = k::ks_grid_calculation(
                self.text(index).as_bytes(), canonical, &mut vec![0; n],
                &mut vec![0; (4*n+4).min(u32::MAX as usize)], &mut tree, &mut vec![0; n/2],
            ).unwrap();
            if size == u32::MAX as u64 {
                n = grow_grid(n);
                continue;
            }
            if size >> 32 == 0 { return None; }
            tree.truncate((size >> 32) as usize * 2);
            return Some(tree);
        }
    }
}
