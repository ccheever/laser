pub(super) struct Refusals(core::cell::RefCell<input_k::holds::host::Session>);
impl Default for Refusals {
    fn default()->Self{
        let mut k=input_k::holds::host::Session::new(1).unwrap();
        k.create(0).unwrap();
        Self(core::cell::RefCell::new(k))
    }
}
impl Refusals{
    pub(crate) fn push(&mut self,revision:u64){
        assert!(self.0.get_mut().refuse(0,revision).unwrap())
    }
    pub(crate) fn contains(&self,revision:u64)->bool{
        self.0.borrow_mut().refused(0,revision).unwrap()
    }
    #[cfg(test)]
    pub(crate) fn is_empty(&self)->bool{self.0.borrow_mut().refused_count(0).unwrap()==0}
    #[cfg(test)]
    fn values(&self)->Vec<u64>{
        let mut k=self.0.borrow_mut();
        (0..k.refused_count(0).unwrap()).map(|i|k.refused_at(0,i).unwrap()).collect()
    }
}
#[cfg(test)]
impl core::fmt::Debug for Refusals{
    fn fmt(&self,f:&mut core::fmt::Formatter<'_>)->core::fmt::Result{self.values().fmt(f)}
}
#[cfg(test)]
impl PartialEq<Vec<u64>> for Refusals{
    fn eq(&self,other:&Vec<u64>)->bool{self.values()==*other}
}
impl Receiver{
    pub(crate) fn captured(&self)->bool{self.refused.0.borrow_mut().captured(0).unwrap()}
    pub(crate) fn capture(&mut self,on:bool){assert!(self.refused.0.get_mut().capture(0,on).unwrap());}
}
