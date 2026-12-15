#[derive(Default)]
pub struct TableWork {
    #[cfg(debug_assertions)]
    state: core::cell::Cell<[u64;21]>,
}
impl TableWork {
    pub fn count(&self, _add:impl FnOnce(&mut TableCounters)) {
        #[cfg(debug_assertions)]
        if core_k::core_table_count_enabled(true).unwrap() {
            let mut c=self.read();
            _add(&mut c);
            let mut data=self.state.get();
            assert!(core_k::core_table_publish(&mut data, &[/* ENCODE */]).unwrap());
            self.state.set(data);
        }
    }
    pub fn read(&self)->TableCounters {
        #[cfg(debug_assertions)]
        let state=self.state.get();
        #[cfg(not(debug_assertions))]
        let state=[];
        let mut data=[0;21];
        assert!(core_k::core_table_read(cfg!(debug_assertions),&state,&mut data).unwrap());
        TableCounters{/* DECODE */}
    }
}
