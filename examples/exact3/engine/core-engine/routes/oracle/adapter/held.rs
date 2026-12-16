#[derive(Default)]
pub(super) struct Covered(core::cell::Cell<(k::CeCoverStore, Vec<u64>)>);

impl Covered {
    fn invalidate(&self, moved: bool) {
        let (mut cache, mut held) = self.0.take();
        k::ce_routes_invalidate(moved, &mut cache).unwrap();
        held.truncate(cache.count as usize);
        self.0.set((cache, held));
    }
    pub fn clear(&self) {
        self.invalidate(true);
    }
    pub fn forget(&self) {
        self.invalidate(false);
    }
    #[cfg(test)]
    pub fn is_held(&self) -> bool {
        let loan = self.0.take();
        let found = k::ce_routes_is_held(loan.0.count).unwrap();
        self.0.set(loan);
        found
    }
    #[cfg(not(exact_native))]
    fn interval(&self, fresh: Option<core::ops::Range<u32>>) -> Option<core::ops::Range<u32>> {
        let (mut cache, mut held) = self.0.take();
        let mut pair = [0; 2];
        let got = fresh.is_some();
        let value = fresh.unwrap_or_default();
        if got {
            held.resize(2, 0)
        }
        let status = k::ce_routes_interval(
            got,
            value.start,
            value.end,
            &mut cache,
            &mut held,
            &mut pair,
        )
        .unwrap();
        self.0.set((cache, held));
        match status {
            0 => None,
            1 => Some(pair[0]..pair[1]),
            _ => unreachable!(),
        }
    }
    fn query(&self, path: &[u64], moved: &[u64], fresh: Option<Option<Vec<u64>>>) -> Option<bool> {
        let (mut cache, mut held) = self.0.take();
        let update = fresh.is_some();
        let nodes = fresh.flatten();
        if let Some(ref nodes) = nodes {
            held.resize(3 + moved.len() + nodes.len(), 0)
        }
        let mut loaded = vec![0; held.len()];
        let status = k::ce_routes_cover(
            path,
            moved,
            nodes.as_deref().unwrap_or_default(),
            update,
            nodes.is_some(),
            &mut cache,
            &mut held,
            &mut loaded,
        )
        .unwrap();
        self.0.set((cache, held));
        match status {
            0 => Some(false),
            1 => Some(true),
            2 => None,
            _ => unreachable!(),
        }
    }
}
