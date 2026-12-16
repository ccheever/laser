pub struct KeyCharges(RefCell<crate::k::owner::host::Session>);

impl Default for KeyCharges {
    fn default()->Self {
        let mut s=crate::k::owner::host::Session::new(1).unwrap();
        s.create(0).unwrap();
        Self(RefCell::new(s))
    }
}
impl Clone for KeyCharges {
    fn clone(&self)->Self {
        let copy=Self::default();
        let mut s=self.0.borrow_mut();
        for i in 0..s.key_count(0).unwrap() {
            copy.record(s.region(0,i).unwrap(),s.bytes(0,i).unwrap().try_into().unwrap());
        }
        copy
    }
}
impl KeyCharges {
    pub fn get(&self,region:u32)->Option<usize>{
        let mut s=self.0.borrow_mut();
        let i=s.find_key(0,region).unwrap();
        (i!=u32::MAX).then(||s.bytes(0,i).unwrap().try_into().unwrap())
    }
    pub fn record(&self,region:u32,bytes:usize){
        assert!(self.0.borrow_mut().record_key(0,region,bytes.try_into().unwrap()).unwrap());
    }
}

impl KeyCharges {
    pub(crate) fn staged(&self,index:usize,operation:u32)->usize {
        let n=self.0.borrow_mut().staged(0,index.try_into().unwrap(),operation).unwrap();
        assert_ne!(n,u64::MAX);
        n.try_into().unwrap()
    }
}
