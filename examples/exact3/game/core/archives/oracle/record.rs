use exact_game_core::AutosaveError;
use exact_game_durable::{Store,Refusal};
use std::cell::RefCell;
#[allow(dead_code, unused_imports)]
mod gc {include!(env!("GC_ABI"));}
#[path="auto.rs"] mod auto;
mod reader {include!(concat!(env!("AR_DIR"),"/oracle/adapter/reader.rs"));}
type Log=Vec<(String,Result<Option<Vec<u8>>,Refusal>)>;
struct Probe<'a,S>(&'a S,RefCell<Log>);
impl<S:Store> Store for Probe<'_,S>{
 fn put(&mut self,_:&str,_:&[u8])->Result<(),Refusal>{unreachable!()}
 fn drop(&mut self,_:&str)->Result<(),Refusal>{unreachable!()}
 fn names(&self)->Result<Vec<String>,Refusal>{unreachable!()}
 fn get(&self,key:&str)->Result<Option<Vec<u8>>,Refusal>{
    let r=self.0.get(key);
    self.1.borrow_mut().push((key.into(),r.clone()));
    r
 }
}
struct Replay(RefCell<Log>);
impl Store for Replay{
 fn put(&mut self,_:&str,_:&[u8])->Result<(),Refusal>{unreachable!()}
 fn drop(&mut self,_:&str)->Result<(),Refusal>{unreachable!()}
 fn names(&self)->Result<Vec<String>,Refusal>{unreachable!()}
 fn get(&self,key:&str)->Result<Option<Vec<u8>>,Refusal>{
    let (name,r)=self.0.borrow_mut().remove(0);
    assert_eq!(key,name);r
 }
}
fn assemble_autosave<S:Store>(store:&S,prefix:&str)->Result<Vec<u8>,AutosaveError>{
   let p=Probe(store,RefCell::default());
   let expected=exact_game_core::assemble_autosave(&p,prefix);
   let log=p.1.into_inner();
   let mut w=exact_game_core::data::Writer::new();
   w.str(prefix);
   w.len(log.len());
   for (name,res) in &log{
       w.str(name);
       match res {Ok(Some(b))=>{w.u8(1);w.bytes(b)},Ok(None)=>w.u8(0),Err(e)=>{w.u8(2);w.str(&format!("{e:?}"))}}
   }
   match &expected {Ok(b)=>{w.u8(1);w.bytes(b)},Err(e)=>{w.u8(0);w.str(&format!("{e:?}"))}}
   record("assembly",w.as_bytes());
   let r=Replay(RefCell::new(log));
   let got=reader::assemble_autosave(&r,prefix);
   assert!(r.0.borrow().is_empty());
   assert_eq!(got,expected);
   expected
}
fn record(kind:&str,b:&[u8]){
 use std::io::Write;
 let t=std::thread::current();
 let name=t.name().unwrap();
 let mut f=std::fs::OpenOptions::new().create(true).append(true).open(format!("trace/{kind}-{name}")).unwrap();
 f.write_all(&(b.len() as u32).to_le_bytes()).unwrap();f.write_all(b).unwrap();
}
