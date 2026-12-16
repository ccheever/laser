pub(super) struct PageLease(alloc::rc::Rc<core::cell::Cell<[u64;8]>>);
impl PageLease {
    pub(super) fn words(&self)->[u64;8] {self.0.get()}
    fn change(&self,retain:bool)->u32 {
        let mut w=self.words();
        let [tree,storage,version,..]=w;
        let action=tree_k::la_tree_page_hold(&mut w,tree,storage,version,retain).unwrap();
        assert_ne!(action,0);
        self.0.set(w);
        action
    }
}
impl Clone for PageLease {
    fn clone(&self)->Self {
        assert_eq!(self.change(true),1);
        Self(self.0.clone())
    }
}
impl Drop for PageLease {
    fn drop(&mut self){
        assert_eq!(self.change(false)==2,alloc::rc::Rc::strong_count(&self.0)==1);
    }
}
impl StoredText {
    pub(super) fn store(bytes:String,version:TextVersion,tree:u64)->Self {
        // The public transfer preserves the caller's String allocation.
        let mut backing=bytes.into_bytes();
        let mut input=vec![0;backing.len().min(16384)];
        let mut w=[0;8];
        assert!(tree_k::la_tree_page_open(&mut w,tree,backing.as_ptr().addr() as u64,
            version.0,backing.len() as u64).unwrap());
        for dst in backing.chunks_mut(16384){
            let src=&mut input[..dst.len()];
            src.copy_from_slice(dst);
            let at=w[4];
            assert!(tree_k::la_tree_page_write(&mut w,at,src,dst).unwrap());
        }
        let pages=PageLease(alloc::rc::Rc::new(core::cell::Cell::new(w)));
        Self{bytes:String::from_utf8(backing).unwrap(),version,pages,class:k_class(w[5] as u32),
            #[cfg(test)] classified_parts:std::cell::Cell::new(w[6] as usize)}
    }
}
