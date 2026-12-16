pub(super) struct Covered(crate::state::Storage);
impl Covered {
    fn load(&self)->Vec<u64>{
        let mut k=self.0.0.borrow_mut();
        let n=k.load(0,&mut []).unwrap();
        let mut words=vec![0;n as usize];
        assert_eq!(k.load(0,&mut words).unwrap(),n);
        words
    }
    pub fn clear(&self){self.0.0.borrow_mut().forget(0,true).unwrap();}
    pub fn forget(&self){self.0.0.borrow_mut().forget(0,false).unwrap();}
    #[cfg(not(exact_native))]
    fn seat(&self,read:impl FnOnce()->core::ops::Range<u32>)->core::ops::Range<u32>{
        let held=self.load();
        if held.is_empty(){
            let seat=read();
            assert!(self.0.0.borrow_mut().save(0,&[seat.start.into(),seat.end.into()]).unwrap());
            return seat
        }
        held[0] as u32..held[1] as u32
    }
    fn hold(&self,moved:&[u64],nodes:&BTreeSet<SlotId>){
        let ids:Vec<_>=nodes.iter().copied().map(number).collect();
        let mut words=self.load();
        words.resize(3+moved.len()+ids.len(),0);
        assert!(input_k::ce_input_coverage(moved,&ids,&mut words).unwrap());
        assert!(self.0.0.borrow_mut().save(0,&words).unwrap());
    }
    #[cfg(test)]
    pub fn is_held(&self)->bool{self.load().len()>2}
    fn read<T>(&self,moved:&[u64],read:impl FnOnce(&[u64])->T)->Option<T>{
        let words=self.load();
        let first=input_k::ce_input_cached(&words,moved).unwrap();
        (first!=0).then(||read(&words[first as usize..]))
    }
}
