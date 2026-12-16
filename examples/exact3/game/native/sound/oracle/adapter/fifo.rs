// The generated rows own order and all metadata. Only opaque Rust
// values live in the parallel slots, indexed by the token K returns.
use crate::k::{NsQueue,NsMessage,ns_push,ns_pop};
struct Pending<T>{
    q:NsQueue,
    rows:Vec<NsMessage>,
    slots:Vec<Option<T>>,
}
impl<T> Default for Pending<T>{
    fn default()->Self{Self{q:Default::default(),rows:Vec::new(),slots:Vec::new()}}
}
impl<T> Pending<T>{
    fn push(&mut self,g:u64,kind:u32,f:Format,slot:Option<T>){
        loop{
            let id=ns_push(&mut self.q,&mut self.rows,g,f.rate,f.channels.into(),kind).unwrap();
            if id==0{
                self.rows.resize(self.rows.len()*2+1,Default::default());
                self.slots.resize_with(self.rows.len(),||None);
                continue;
            }
            self.slots[id as usize-1]=slot;
            break
        }
    }
    fn pop(&mut self)->Option<(u64,u32,Format,Option<T>)>{
        let mut row=NsMessage::default();
        let id=ns_pop(&mut self.q,&mut self.rows,&mut row).unwrap();
        if id==0{return None}
        Some((row.generation,row.kind,Format{rate:row.rate,channels:row.channels as u16},self.slots[id as usize-1].take()))
    }
}
