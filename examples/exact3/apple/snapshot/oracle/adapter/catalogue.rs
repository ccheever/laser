// Lend each raw BTreeMap's keys in iteration order. There is no selected
// node during this pass, which runs once per successful install.
#[derive(Default)]
pub(super) struct Catalogue {
    pub(super) cols: Vec<u32>,
    pub(super) keys: Vec<u64>,
    pub(super) names: Vec<u8>,
}
impl Catalogue {
    fn read(scene:&Snapshot) -> Self {
        struct Rows<'a>(&'a Snapshot, Catalogue);
        impl exact_scene::Visit for Rows<'_> {
            fn side<R:exact_scene::Side>(&mut self) {
                self.1.keys.extend(self.0.rows::<R>().keys().copied());
                self.1.names.extend_from_slice(R::TABLE.name().as_bytes());
                self.1.cols.extend([R::TABLE as u32,R::BY_NODE as u32,
                    self.1.keys.len().try_into().unwrap(),self.1.names.len().try_into().unwrap()]);
            }
        }
        let mut rows=Rows(scene,Self::default());
        exact_scene::each_side(&mut rows);
        rows.1
    }
}
