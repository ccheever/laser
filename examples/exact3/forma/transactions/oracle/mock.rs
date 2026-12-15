//! Replace only std::fs in the source copied for the oracle example.
use std::{cell::RefCell,io::{Error,Result},path::Path};
thread_local!{
    static HOST:RefCell<(u8,bool,String,Vec<u8>)>=Default::default();
}
pub fn start(fail:u8,regular:bool,text:&str){
    HOST.with(|h|*h.borrow_mut()=(fail,regular,text.into(),vec![]))
}
pub fn trace()->Vec<u8>{HOST.with(|h|h.borrow().3.clone())}
fn event(id:u8)->Result<()>{
    HOST.with(|h|{
        let mut data=h.borrow_mut();data.3.push(id);
        if data.0==id {Err(Error::other("I/O error"))}else{Ok(())}
    })
}
pub struct Metadata;
impl Metadata{
    pub fn is_file(&self)->bool{HOST.with(|h|h.borrow().1)}
    pub fn permissions(&self){}
}
pub fn symlink_metadata(_: &Path)->Result<Metadata>{event(1)?;Ok(Metadata)}
pub struct OpenOptions;
impl OpenOptions{
    pub fn new()->Self{Self}
    pub fn write(self,w:bool)->Self{assert!(w);self}
    pub fn create_new(self,c:bool)->Self{assert!(c);self}
    pub fn open(self,p:&Path)->Result<File>{
        assert_eq!(p,Path::new("app.forma.edit"));event(2)?;Ok(File)
    }
}
pub struct File;
impl File{
    pub fn set_permissions(&self,_:())->Result<()>{event(3)}
    pub fn write_all(&mut self,b:&[u8])->Result<()>{assert_eq!(b,b"new");event(4)}
    pub fn sync_all(&self)->Result<()>{event(5)}
}
pub fn read_to_string(_: &Path)->Result<String>{
    event(6)?;Ok(HOST.with(|h|h.borrow().2.clone()))
}
pub fn rename(_: &Path,_:&Path)->Result<()>{event(7)}
pub fn remove_file(_: &Path)->Result<()>{event(8)}
