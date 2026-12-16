// Loans grow by at most one name per request. K owns all occupied bytes,
// the end offsets and identity of each name, including the empty string.
#[derive(Default)]
struct Names {
    ends: Vec<u32>,
    data: Vec<u8>,
}
impl Names {
    fn name(&mut self, s: &str) -> u32 {
        let n = u32::try_from(self.ends.len()).unwrap();
        self.ends.push(0);
        self.data.resize(self.data.len() + s.len(), 0);
        let handle = k::ce_routes_intern(s.as_bytes(), n, &mut self.ends, &mut self.data).unwrap();
        assert_ne!(handle, 0);
        self.ends.truncate(n.max(handle) as usize);
        self.data.truncate(*self.ends.last().unwrap() as usize);
        handle
    }
}
