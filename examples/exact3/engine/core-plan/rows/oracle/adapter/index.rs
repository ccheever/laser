use alloc::rc::Rc;
use core::cell::RefCell;
use super::storage::host::Session;

pub(super) struct Snapshot {
    pub owner: Rc<RefCell<Session>>,
    pub token: u64,
}
impl Default for Snapshot {
    fn default() -> Self {
        let mut session = Session::new(1).unwrap();
        session.create(0).unwrap();
        let token = session.fork(0,0).unwrap();
        assert_ne!(token,0);
        Self { owner: Rc::new(RefCell::new(session)), token }
    }
}
impl Clone for Snapshot {
    fn clone(&self) -> Self {
        let token = self.owner.borrow_mut().fork(0,self.token).unwrap();
        assert_ne!(token,0);
        Self { owner: self.owner.clone(), token }
    }
}
impl Drop for Snapshot {
    fn drop(&mut self) {
        assert!(self.owner.borrow_mut().retire(0,self.token).unwrap());
    }
}
impl Snapshot {
    pub fn write(&mut self, cell: usize, key: &str, value: u64) {
        assert_eq!(self.owner.borrow_mut().change(0,self.token,cell.try_into().unwrap(),key.as_bytes(),value).unwrap(),0);
    }
    pub fn count(&self, cell: usize) -> usize {
        self.owner.borrow_mut().count(0,self.token,cell.try_into().unwrap()).unwrap() as usize
    }
}
#[derive(Clone,Default)]
pub(super) struct PositionMap(Snapshot);
impl PositionMap {
    #[cfg(debug_assertions)]
    pub(super) fn len(&self) -> usize { self.0.count(0) }
    pub(super) fn get(&self, key: &str) -> Option<usize> {
        self.0.owner.borrow_mut().position(0,self.0.token,key.as_bytes()).unwrap().checked_sub(1).map(|p| p as usize)
    }
    pub(super) fn indexed(&self,key:&str) -> usize {self.get(key).expect("indexed occurrence")}
    pub(super) fn insert(&mut self, key: &str, value: usize) { self.0.write(0,key,value as u64+1); }
    pub(super) fn remove(&mut self, key: &str) {self.0.write(0,key,0);}
}
