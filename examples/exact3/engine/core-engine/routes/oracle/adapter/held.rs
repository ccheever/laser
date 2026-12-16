#[derive(Default)]
pub(super) struct Covered(core::cell::Cell<Vec<u64>>);

impl Covered {
    pub fn clear(&self) {
        self.0
            .set(Vec::with_capacity(k::ce_routes_clear().unwrap() as usize))
    }
    pub fn forget(&self) {
        let mut held = self.0.take();
        held.truncate(k::ce_routes_forget(held.len() as _).unwrap() as usize);
        self.0.set(held)
    }
    #[cfg(test)]
    pub fn is_held(&self) -> bool {
        let held = self.0.take();
        let found = k::ce_routes_is_held(held.len() as _).unwrap();
        self.0.set(held);
        found
    }
    #[cfg(not(exact_native))]
    fn interval(&self, fresh: Option<core::ops::Range<u32>>) -> Option<core::ops::Range<u32>> {
        let mut held = self.0.take();
        let mut pair = [0; 2];
        let got = fresh.is_some();
        let value = fresh.unwrap_or_default();
        if got {
            held.resize(2, 0)
        }
        let status =
            k::ce_routes_interval(got, value.start, value.end, &mut held, &mut pair).unwrap();
        self.0.set(held);
        match status {
            0 => None,
            1 => Some(pair[0]..pair[1]),
            _ => unreachable!(),
        }
    }
    fn query(&self, path: &[u64], moved: &[u64], fresh: Option<Option<Vec<u64>>>) -> Option<bool> {
        let mut held = self.0.take();
        let update = fresh.is_some();
        let nodes = fresh.flatten();
        if let Some(ref nodes) = nodes {
            held.resize(3 + moved.len() + nodes.len(), 0)
        }
        let status = k::ce_routes_cover(
            path,
            moved,
            nodes.as_deref().unwrap_or_default(),
            update,
            nodes.is_some(),
            &mut held,
        )
        .unwrap();
        self.0.set(held);
        match status {
            0 => Some(false),
            1 => Some(true),
            2 => None,
            _ => unreachable!(),
        }
    }
}
