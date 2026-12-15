use crate::rc_native as k;
struct Counts {
    index: std::cell::Cell<k::GDTree>,
    nodes: Vec<u64>,
    #[cfg(all(test, debug_assertions))]
    scan: bool,
}
impl Counts {
    fn new(values: Vec<(u32, u32)>) -> Self {
        let packed: Vec<_> = values
            .iter()
            .map(|&(i, n)| (u64::from(i) << 32) | u64::from(n))
            .collect();
        let mut nodes = vec![0; values.len() * 6];
        let t = k::rc_count_index(&packed, &mut nodes).unwrap();
        assert_eq!(t.code, 0);
        Self {
            index: std::cell::Cell::new(t),
            nodes,
            #[cfg(all(test, debug_assertions))]
            scan: false,
        }
    }
    fn next(&self, at: u32, end: u32) -> Option<(u32, u32)> {
        #[cfg(all(test, debug_assertions))]
        let scan = self.scan;
        #[cfg(not(all(test, debug_assertions)))]
        let scan = false;
        let t = k::rc_count_next(&self.index.get(), &self.nodes, at, end, scan).unwrap();
        self.index.set(t);
        t.found.then_some(((t.old >> 32) as u32, t.old as u32))
    }
}
