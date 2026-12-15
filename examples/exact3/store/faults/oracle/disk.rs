// The wrapper records calls to the unmodified implementation. Each vector
// replays the entire prefix, including refusals and reads after a failure.
use exact_store_faults::{Files as RustFiles,Crash as RustCrash,Image,States};
use exact_store_files::{FileLayer,FileInventory,Refusal};
use std::{cell::RefCell,rc::Rc,io::Write};
#[derive(Default,Clone,Debug)]
struct Trace(Vec<u8>,Vec<u8>);
impl Trace {
 fn step(&mut self,op:u8,id:u32,at:u64,n:u32,data:&[u8],result:Result<(),Refusal>){
    self.0.push(op);
    self.0.extend(id.to_le_bytes());
    self.0.extend(at.to_le_bytes());
    self.0.extend(n.to_le_bytes());
    self.0.extend(data);
    self.1.push(match result{Ok(())=>0,Err(e)=>code(e)});
 }
 fn save(&self){
    let mut f=std::fs::OpenOptions::new().append(true).create(true).open(std::env::var("DISK_VECTORS").unwrap()).unwrap();
    for part in [&self.0,&self.1] {
        f.write_all(&(u32::try_from(part.len()).unwrap()).to_le_bytes()).unwrap();
        f.write_all(part).unwrap();
    }
 }
 fn image(&mut self,image:&Image){
    self.1.extend((u32::try_from(image.len()).unwrap()).to_le_bytes());
    for (id,b) in image {
        self.1.extend(id.to_le_bytes());
        self.1.extend((u32::try_from(b.len()).unwrap()).to_le_bytes());
        self.1.extend(b.iter());
    }
 }
}
fn code(e:Refusal)->u8{match e{Refusal::NotFound=>1,Refusal::ShortRead=>2,Refusal::NoSpace=>3,Refusal::Host(_)=>4,Refusal::AccessDenied(_)=>5}}
#[derive(Clone,Default)]
pub struct Files(RustFiles,Rc<RefCell<Trace>>);
#[derive(Clone,Debug)]
pub struct Crash(RustCrash,Trace);
impl PartialEq for Crash{fn eq(&self,v:&Self)->bool{self.0==v.0}}
impl Files {
 pub fn from_image(m:Image)->Self{
    let mut t=Trace::default();
    for (&i,b) in &m{t.step(9,i,0,u32::try_from(b.len()).unwrap(),b,Ok(()));}
    Self(RustFiles::from_image(m),Rc::new(RefCell::new(t)))
 }
 pub fn crash(&self)->Crash{Crash(self.0.crash(),self.1.borrow().clone())}
 pub fn fail_at(&self,at:usize,e:Refusal){
    self.0.fail_at(at,e.clone());
    self.1.borrow_mut().step(8,0,at as u64,code(e) as u32,&[],Ok(()));
 }
 fn record(&self,op:u8,id:u32,at:u64,n:u32,b:&[u8],r:Result<(),Refusal>)->Result<(),Refusal>{
    let mut t=self.1.borrow_mut();
    t.step(op,id,at,n,b,r.clone());
    t.save();
    r
 }
 pub fn create(&self,id:u32)->Result<(),Refusal>{self.record(6,id,0,0,&[],self.0.create(id))}
 pub fn remove(&self,id:u32)->Result<(),Refusal>{self.record(7,id,0,0,&[],self.0.remove(id))}
}
impl FileLayer for Files {
 fn len(&mut self,id:u32)->Result<u64,Refusal>{
    let v=self.0.len(id);
    let mut t=self.1.borrow_mut();
    t.step(1,id,0,0,&[],v.clone().map(|_|()));
    if let Ok(n)=v{t.1.extend(n.to_le_bytes());}
    t.save();v
 }
 fn read(&mut self,id:u32,at:u64,b:&mut [u8])->Result<(),Refusal>{
    let r=self.0.read(id,at,b);
    let mut t=self.1.borrow_mut();
    t.step(2,id,at,u32::try_from(b.len()).unwrap(),&[],r.clone());
    if r.is_ok(){t.1.extend_from_slice(b);}
    t.save();r
 }
 fn write(&mut self,id:u32,at:u64,b:&[u8])->Result<(),Refusal>{
    let r=self.0.write(id,at,b);
    self.record(3,id,at,u32::try_from(b.len()).unwrap(),b,r)
 }
 fn truncate(&mut self,id:u32,n:u64)->Result<(),Refusal>{
    let r=self.0.truncate(id,n);self.record(4,id,n,0,&[],r)
 }
 fn flush(&mut self,id:u32)->Result<(),Refusal>{
    let r=self.0.flush(id);self.record(5,id,0,0,&[],r)
 }
}
impl FileInventory for Files{
 fn present(&self)->Vec<u32>{
    let ids=self.0.present();
    let mut t=self.1.borrow_mut();
    t.step(10,0,0,0,&[],Ok(()));
    t.1.extend((u32::try_from(ids.len()).unwrap()).to_le_bytes());
    for id in &ids{t.1.extend(id.to_le_bytes());}
    t.save();ids
 }
}
impl Crash{
 pub fn flipped(&self,id:u32,at:u64,bit:u8)->Option<Self>{
    let mut t=self.1.clone();
    let r=self.0.flipped(id,at,bit);
    t.step(11,id,at,bit.into(),&[],if r.is_some(){Ok(())}else{Err(Refusal::NotFound)});
    t.save();r.map(|c|Self(c,t))
 }
 pub fn resolve(&self,path:&str)->Option<Image>{
    let mut t=self.1.clone();
    let r=self.0.resolve(path);
    t.step(12,0,0,u32::try_from(path.len()).unwrap(),path.as_bytes(),if r.is_some(){Ok(())}else{Err(Refusal::NotFound)});
    if let Some(m)=&r{t.image(m);}
    t.save();r
 }
 pub fn states(&self,seed:u64,bound:usize,samples:usize)->States{
    let mut t=self.1.clone();
    let r=self.0.states(seed,bound,samples);
    t.step(13,u32::try_from(bound).unwrap(),seed,u32::try_from(samples).unwrap(),&[],Ok(()));
    t.1.push(r.exhaustive as u8);
    t.1.extend((u32::try_from(r.histories).unwrap()).to_le_bytes());
    t.1.extend((u32::try_from(r.images.len()).unwrap()).to_le_bytes());
    for (m,path) in &r.images{
        t.image(m);
        t.1.extend((u32::try_from(path.len()).unwrap()).to_le_bytes());
        t.1.extend(path.as_bytes());
    }
    t.save();r
 }
}
