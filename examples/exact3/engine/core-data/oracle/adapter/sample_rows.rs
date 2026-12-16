
// Only Book's borrowed slice crosses back into the host. Publish that
// immutable result once at the end of lowering. All queries use K.
struct SampleRows {
    store: core::cell::RefCell<k::owner::host::Session>,
    published: Box<[usize]>,
}

impl Default for SampleRows {
    fn default() -> Self {
        let mut s=k::owner::host::Session::new(1).unwrap();
        s.create(0).unwrap();
        Self {store:s.into(),published:Box::default()}
    }
}

impl SampleRows {
    fn push(&mut self, row:usize) {
        assert!(self.store.get_mut().link_terminal(0,row as u64).unwrap());
    }
    fn publish(&mut self) {
        let store=self.store.get_mut();
        let mut rows=vec![0;store.terminal_count(0).unwrap() as usize];
        assert!(store.terminal_rows_copy(0,&mut rows).unwrap());
        self.published=rows.into_iter().map(|x|usize::try_from(x).unwrap()).collect();
    }
    fn contains(&self, row:usize)->bool {
        self.store.borrow_mut().terminal_contains(0,row as u64).unwrap()
    }
}
