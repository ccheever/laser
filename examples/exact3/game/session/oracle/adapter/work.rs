use exact_game_core::Looks;
#[derive(Default)]
pub(super) struct Work {
    #[cfg(debug_assertions)]
    state: crate::ffi::GsWork,
}
impl Work {
    #[cfg(debug_assertions)]
    fn charge(&mut self, op: u32, [a, b]: [u64; 2]) {
        assert!(crate::ffi::gs_work(&mut self.state, op, a, b).unwrap());
    }
    pub(super) fn accept(&mut self) {
        #[cfg(debug_assertions)]
        self.charge(0, [0; 2]);
    }
    pub(super) fn lookup(&mut self) {
        #[cfg(debug_assertions)]
        self.charge(1, [0; 2]);
    }
    pub(super) fn callback(&mut self) {
        #[cfg(debug_assertions)]
        self.charge(2, [0; 2]);
    }
    pub(super) fn new_lifetime(&mut self) {
        #[cfg(debug_assertions)]
        self.charge(3, [0; 2]);
    }
    pub(super) fn observe(&mut self, _looks: &Looks) {
        #[cfg(debug_assertions)]
        self.charge(4, _looks.publication_name_work());
    }
    #[cfg(all(test, debug_assertions))]
    pub(super) fn seed_visual_scan(&mut self) {
        self.charge(5, [0; 2]);
    }
}
#[cfg(debug_assertions)]
impl super::PublicationReader {
    pub fn work(&self) -> [u64; 7] {
        let [a, b] = self.names.work();
        let mut result = [0; 7];
        assert!(
            crate::ffi::gs_publication_reader_work(&self.work.state, a, b, &mut result).unwrap()
        );
        result
    }
}
