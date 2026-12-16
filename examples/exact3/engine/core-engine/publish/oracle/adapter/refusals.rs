#[cfg(exact_native)]
pub(super) struct Refusals(core::cell::RefCell<publish_k::view::host::Session>);
#[cfg(exact_native)]
impl Refusals {
    pub(super) fn push(&mut self,r:u64){assert!(self.0.get_mut().refuse(0,r).unwrap());}
    pub(super) fn contains(&self,r:u64)->bool{self.0.borrow_mut().refused(0,r).unwrap()}
    #[cfg(test)]
    pub(super) fn is_empty(&self)->bool{self.0.borrow_mut().refused_count(0).unwrap()==0}
}
#[cfg(all(test,exact_native))]
impl core::fmt::Debug for Refusals {
    fn fmt(&self,f:&mut core::fmt::Formatter<'_>)->core::fmt::Result {
        let mut k=self.0.borrow_mut();
        f.debug_list().entries((0..k.refused_count(0).unwrap()).map(|i|k.refused_at(0,i).unwrap())).finish()
    }
}
#[cfg(all(test,exact_native))]
impl PartialEq<Vec<u64>> for Refusals {
    fn eq(&self,other:&Vec<u64>)->bool {
        let mut k=self.0.borrow_mut();
        k.refused_count(0).unwrap() as usize==other.len() &&
        other.iter().enumerate().all(|(i,&v)| k.refused_at(0,i as u32).unwrap()==v)
    }
}

#[cfg(all(test,exact_native))]
#[test]
fn publish_refusal_membership(){
    let mut history=Refusals(core::cell::RefCell::new(crate::state::session()));
    history.push(7);
    assert!(history.contains(7));
    assert!(!history.contains(8));
}
