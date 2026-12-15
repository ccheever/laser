// Transparent recorders for the primitives called by the pinned helpers.
// Both programs execute the operations in a fresh private directory.
use std::{cell::RefCell,io,path::Path,fs as real};
use super::Result;
thread_local! { static LOG: RefCell<Vec<[u64;5]>>=RefCell::new(Vec::with_capacity(4)); }

fn note(op:u64,handle:u64,arg:u64,flags:u64,errno:u64) {
    LOG.with_borrow_mut(|log|log.push([op,handle,arg,flags,errno]));
}

fn operation<T>(op:u64,handle:u64,arg:u64,flags:u64,value:io::Result<T>)->io::Result<T> {
    let errno=value.as_ref().err().map_or(0,|e|e.raw_os_error().unwrap_or(-1) as i64 as u64);
    note(op,handle,arg,flags,errno);
    value
}

struct File(real::File);
impl File {
    fn lock(&self)->io::Result<()> {
        operation(14,7,0,2,self.0.lock())
    }
}
struct OpenOptions {flags:u64}
impl OpenOptions {
    fn new()->Self {Self {flags:0}}
    fn create(&mut self,enabled:bool)->&mut Self {self.flags|=enabled as u64;self}
    fn write(&mut self,enabled:bool)->&mut Self {self.flags|=(enabled as u64)<<1;self}
    fn truncate(&mut self,enabled:bool)->&mut Self {self.flags|=(enabled as u64)<<2;self}
    fn open(&self,path:&Path)->io::Result<File> {
        operation(2,1,0,self.flags,real::OpenOptions::new().create(self.flags&1!=0)
            .write(self.flags&2!=0).truncate(self.flags&4!=0).open(path).map(File))
    }
}
mod fs {
    use super::*;
    pub fn remove_dir_all(path:&Path)->io::Result<()> {
        operation(30,1,0,0,real::remove_dir_all(path))
    }
    pub fn copy(a:&Path,b:&Path)->io::Result<u64> {
        operation(29,1,2,0,real::copy(a,b))
    }
    pub fn rename(a:&Path,b:&Path)->io::Result<()> {
        operation(10,1,2,0,real::rename(a,b))
    }
}

#[cfg(target_os="macos")]
mod libc {
    use super::*;
    pub unsafe fn clonefile(a:*const i8,b:*const i8,flags:u32)->i32 {
        let result=unsafe {::libc::clonefile(a,b,flags)};
        let error=if result==0 {0} else {io::Error::last_os_error().raw_os_error().unwrap()};
        note(28,1,2,flags as u64,error as u64);
        result
    }
}

pub(super) fn replay() {
    let base=Path::new("target").join(format!("at-file-{}",std::process::id()));
    for (kind,scenario) in [(0,"new"),(0,"old"),(0,"dir"),(0,"absent"),
        (1,"new"),(1,"dir"),(1,"old"),(2,"old"),(2,"exists"),(2,"absent"),
        (2,"bad-target"),(2,"zero"),(3,"dir"),(3,"new"),(3,"exists"),(3,"bad-target")] {
        real::create_dir_all(&base).unwrap();
        let source=base.join(if scenario=="absent" {"none/source"}else{"source"});
        let target=base.join(if scenario=="bad-target" {"none/target"}else{"target"});
        match scenario {
            "dir"=>{real::create_dir(&source).unwrap();real::write(source.join("marker"),b"inside").unwrap();}
            "exists"=>{real::write(&source,b"source").unwrap();real::write(&target,b"destination").unwrap();}
            "zero"=>real::write(&source,b"").unwrap(),
            "old"|"bad-target"=>real::write(&source,b"content").unwrap(),
            _=>{}
        }
        LOG.with_borrow_mut(Vec::clear);
        let status=match kind {
            0=>lock(&source).map(drop),
            1=>remove_if_present(&source),
            2=>transfer(&source,&target),
            3=>activate_catalogue(&source,&target).map_err(|_|io::Error::other("activation")),
            _=>unreachable!(),
        };
        let ops=LOG.with_borrow(Clone::clone);
        let error=status.err().map(|e|e.raw_os_error().unwrap_or(-1));
        let view=|p:&Path| if p.is_dir(){real::read(p.join("marker")).ok()}else{real::read(p).ok()};
        println!("{}",serde_json::json!({"store":"io","kind":kind,"scenario":scenario,"ops":ops,
            "error":error,"source":view(&source),"target":view(&target),"mac":cfg!(target_os="macos")}));
        real::remove_dir_all(&base).unwrap();
    }
}
