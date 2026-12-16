pub(super) struct Covered(core::cell::RefCell<publish_k::view::host::Session>);
impl Default for Covered {
    fn default()->Self{Self(core::cell::RefCell::new(crate::state::session()))}
}
impl Covered {
    pub fn clear(&self){assert!(self.0.borrow_mut().forget(0,true).unwrap());}
    pub fn forget(&self){assert!(self.0.borrow_mut().forget(0,false).unwrap());}
    #[cfg(not(exact_native))]
    fn seat(&self,read:impl FnOnce()->core::ops::Range<u32>)->core::ops::Range<u32>{
        let interval=if self.0.borrow_mut().width(0).unwrap()==0 {read()}else{0..0};
        let span=self.0.borrow_mut().seat(0,interval.start,interval.end).unwrap();
        (span>>32) as u32..span as u32
    }
    fn hold(&self,moved:&[u64],nodes:&BTreeSet<SlotId>){
        let keys:Vec<_>=nodes.iter().copied().map(number).collect();
        let mut scratch=vec![0;3+moved.len()+keys.len()];
        assert!(self.0.borrow_mut().hold(0,moved,&keys,&mut scratch).unwrap());
    }
    #[cfg(test)]
    pub fn is_held(&self)->bool {self.0.borrow_mut().width(0).unwrap()>2}
    fn read<T>(&self,moved:&[u64],read:impl FnOnce(&[u64])->T)->Option<T>{
        let mut scratch=vec![0;self.0.borrow_mut().width(0).unwrap() as usize];
        let start=self.0.borrow_mut().lookup(0,moved,&mut scratch).unwrap();
        (start!=0).then(||read(&scratch[start as usize..]))
    }
}
