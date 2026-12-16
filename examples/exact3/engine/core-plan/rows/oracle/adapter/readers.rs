use super::index::Snapshot;
use alloc::{string::String, vec};

#[derive(Clone,Default)]
pub(in crate::state) struct Readers(Snapshot);
impl Readers {
    pub(super) fn member(&self,id:&str)->bool { self.0.owner.borrow_mut().position(0,self.0.token,id.as_bytes(),&mut [0]).unwrap() }
    pub fn count(&self, cell: usize) -> usize { self.0.count(cell) }
    pub fn contains(&self, cell: usize) -> bool { self.count(cell)!=0 }
    pub fn add(&mut self, cell:usize, id:&str) { self.change(cell,id,true); }
    pub fn change(&mut self, cell:usize,id:&str,reads:bool) {self.0.write(cell,id,reads.then_some(1));}
    pub fn cells(&self) -> impl Iterator<Item=usize> + '_ {
        let mut start=Some(0);
        core::iter::from_fn(move || {
            let mut cell=[0];
            if !self.0.owner.borrow_mut().next_cell(0,self.0.token,start?,&mut cell).unwrap(){return None;}
            start=cell[0].checked_add(1);
            Some(usize::try_from(cell[0]).unwrap())
        })
    }
    pub fn ids(&self,cell:usize) -> impl Iterator<Item=String> + '_ {
        (0..self.count(cell)).map(move |rank| {
            let mut session=self.0.owner.borrow_mut();
            let mut read=|dst:&mut [u8]| session.reader(0,self.0.token,cell.try_into().unwrap(),rank.try_into().unwrap(),dst).unwrap().checked_sub(1).unwrap() as usize;
            let mut bytes=vec![0;32];
            let n=read(&mut bytes);
            if n>bytes.len() {
                bytes.resize(n,0);
                assert_eq!(read(&mut bytes),n);
            }
            bytes.truncate(n);
            String::from_utf8(bytes).unwrap()
        })
    }
}
