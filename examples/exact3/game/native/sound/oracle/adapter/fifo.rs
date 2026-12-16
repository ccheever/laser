// The generated rows own order and all metadata. Only opaque Rust
// values live in the parallel slots, indexed by the token K returns.
use crate::k::{NsQueue,NsMessage,ns_push,ns_pop};
struct Pending<T,const LIMIT:u32={u32::MAX}>{
    next:Option<Box<Self>>,
    q:NsQueue,
    rows:Vec<NsMessage>,
    slots:Vec<Option<T>>,
}
impl<T,const LIMIT:u32> Default for Pending<T,LIMIT>{
    fn default()->Self{Self{next:None,q:Default::default(),rows:Vec::new(),slots:Vec::new()}}
}
impl<T,const LIMIT:u32> Pending<T,LIMIT>{
    fn push(&mut self,g:u64,kind:u32,f:Format,slot:Option<T>){
        let mut tail=self;
        while let Some(ref mut next)=tail.next{tail=next;}
        loop{
            let id=ns_push(&mut tail.q,&mut tail.rows,g,f.rate,f.channels.into(),kind).unwrap();
            if id!=0{
                tail.slots[id as usize-1]=slot;
                return
            }
            let n=crate::k::ns_page(tail.rows.len() as u32,LIMIT).unwrap();
            if n==0{
                tail=tail.next.insert(Box::default());
            }else{
                tail.rows.resize(n as usize,Default::default());
                tail.slots.resize_with(n as usize,||None);
            }
        }
    }
    fn pop(&mut self)->Option<(u64,u32,Format,Option<T>)>{
        let mut row=NsMessage::default();
        loop{
            let id=ns_pop(&mut self.q,&mut self.rows,&mut row).unwrap();
            if id!=0{
                return Some((row.generation,row.kind,Format{rate:row.rate,channels:row.channels as u16},self.slots[id as usize-1].take()))
            }
            *self=*self.next.take()?;
        }
    }
}
