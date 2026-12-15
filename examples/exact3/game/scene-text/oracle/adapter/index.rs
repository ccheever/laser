// Rust owns the backing allocations and typed return values. K computes
// all ranks, range boundaries and namespace decisions.
use st_k::StKey;
#[derive(Default)]
pub(crate) struct Index {
    pub(crate) data: Vec<u8>,
    pub(crate) keys: Vec<StKey>,
    order: Vec<u32>,
}
impl Index {
    pub(crate) fn push(&mut self, name: &str, major: u64, minor: u64) {
        let at = self.data.len().try_into().unwrap();
        self.data.extend_from_slice(name.as_bytes());
        let past = self.data.len().try_into().unwrap();
        self.keys.push(StKey {
            at,
            past,
            major,
            minor,
        });
    }
    pub(crate) fn build(&mut self) {
        self.order.resize(self.keys.len(), 0);
        assert!(st_k::st_order(&self.data, &self.keys, &mut self.order).unwrap());
    }
    pub(crate) fn find(&self, key: &str) -> &[u32] {
        let mut pair = [0; 2];
        assert!(st_k::st_range(
            &self.data,
            &self.keys,
            &self.order,
            key.as_bytes(),
            &mut pair
        )
        .unwrap());
        &self.order[pair[0] as usize..pair[1] as usize]
    }
    pub(crate) fn indices(&self) -> &[u32] {
        &self.order
    }
    pub(crate) fn classify(&self, mode: u32, flags: u32) -> (u64, Vec<u64>) {
        let mut decisions = vec![0; self.keys.len()];
        let probes =
            st_k::st_scene_keys(&self.data, &self.keys, mode, flags, &mut decisions).unwrap();
        (probes.try_into().unwrap(), decisions)
    }
}
pub(crate) fn ordered<T>(items: Vec<T>, project: fn(&T) -> (&str, u64, u64)) -> Vec<T> {
    let mut index = Index::default();
    for item in &items {
        let (name, major, minor) = project(item);
        index.push(name, major, minor);
    }
    index.build();
    let mut slots: Vec<_> = items.into_iter().map(Some).collect();
    index
        .indices()
        .iter()
        .map(|&i| slots[i as usize].take().unwrap())
        .collect()
}
