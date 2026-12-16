mod witness {
    use std::cell::RefCell;
    thread_local! {
        static COUNTS: RefCell<[u64;CALL_COUNT]> = const { RefCell::new([0;CALL_COUNT]) };
        static SILENT: Option<String> = std::env::var("CP_ROWS_SILENT").ok();
        static EARLY: bool = std::env::var_os("CP_ROWS_METHOD").is_some() || std::env::var_os("CP_ROWS_SKIP").is_some();
    }
    pub fn hit(id:usize) { COUNTS.with(|counts| counts.borrow_mut()[id]+=1); }
    fn count(id:usize)->u64 { COUNTS.with(|counts| counts.borrow()[id]) }
    pub struct Guard(&'static str,usize,u64);
    pub fn expect(name:&'static str,id:usize)->Guard { Guard(name,id,count(id)) }
    impl Drop for Guard {
        fn drop(&mut self) {
            if std::thread::panicking() || EARLY.with(|v| *v){return}
            let observed=SILENT.with(|s|s.as_deref()!=Some(self.0)) && count(self.1)>self.2;
            assert!(observed,"missing K call in {}",self.0);
        }
    }
}
