//! Observe registration, polling and first-change order under deterministic OS responses.
#![allow(dead_code,unused_imports,non_camel_case_types)]
use std::{path::{Path,PathBuf},io,cell::Cell};
thread_local! {
    static STEP:Cell<i32>=const{Cell::new(0)};
    static CHECK:Cell<bool>=const{Cell::new(false)};
    static TOKEN:Cell<i32>=const{Cell::new(10)};
}
fn mode()->String {std::env::args().nth(1).unwrap()}
fn checking()->bool {CHECK.with(|b|b.get())}
fn fail(s:&str)->bool {mode()==s}
fn last_error()->io::Error {
    if STEP.with(|s|s.get())==1 && fail("retry"){return io::ErrorKind::Interrupted.into()}
    if fail("empty"){return io::ErrorKind::WouldBlock.into()}
    io::Error::other("failed")
}
mod fs {
    use super::*;
    pub struct Meta(bool);
    impl Meta {
        pub fn dev(&self)->u64 {if self.0 && fail("dev"){u64::MAX}else{1}}
        pub fn ino(&self)->u64 {if self.0 && fail("ino"){0}else{2}}
        pub fn ctime(&self)->i64 {if self.0 && fail("sec"){-3}else{3}}
        pub fn ctime_nsec(&self)->i64 {if self.0 && fail("ns"){5}else{4}}
        pub fn file_type(&self)->&Self {self}
        pub fn is_symlink(&self)->bool {!(self.0 && fail("type"))}
    }
    fn observe(op:&str,p:&Path)->io::Result<bool> {
        let change=checking() && p==Path::new("/b");
        println!("{op} {}",p.display());
        if (!checking() && fail(op)) || (change && fail(&format!("gone-{op}"))){Err(io::Error::other("failed"))}
        else{Ok(change)}
    }
    pub fn metadata(p:&Path)->io::Result<Meta>{observe("stat",p).map(Meta)}
    pub fn symlink_metadata(p:&Path)->io::Result<Meta>{observe("lstat",p).map(Meta)}
    pub fn read_link(p:&Path)->io::Result<PathBuf> {
        let change=observe("target",p)?;
        Ok(if change && fail("target-change"){"/to/other"}else if change && fail("alias"){"/to//./dir"}else{"/to/dir"}.into())
    }
}
mod libc {
    use super::*;
    pub type c_int=i32;
    pub type c_void=std::ffi::c_void;
    pub const IN_MOVE_SELF:u32=2048;
    pub const IN_DELETE_SELF:u32=1024;
    pub const IN_IGNORED:u32=32768;
    pub const F_SETFD:i32=1;
    pub const FD_CLOEXEC:i32=1;
    pub const IN_NONBLOCK:i32=1;
    pub const IN_CLOEXEC:i32=2;
    pub const O_EVTONLY:i32=1;
    pub const O_DIRECTORY:i32=2;
    pub const O_CLOEXEC:i32=4;
    pub const EVFILT_VNODE:i32=1;
    pub const EV_ADD:i32=1;
    pub const EV_CLEAR:i32=2;
    pub const NOTE_DELETE:i32=1;
    pub const NOTE_RENAME:i32=2;
    pub const NOTE_REVOKE:i32=4;
    pub struct timespec {pub tv_sec:i64,pub tv_nsec:i64}
    #[derive(Clone,Copy)]
    pub struct kevent {pub ident:usize,pub filter:i32,pub flags:i32,pub fflags:i32,pub data:i32,pub udata:*mut c_void}
    #[repr(C)]
    pub struct inotify_event {pub wd:i32,pub mask:u32,pub cookie:u32,pub len:u32}
    fn request(label:&str,value:i32)->i32 {
        println!("{label}");
        if fail(label){-1}else{value}
    }
    fn handle()->i32 {TOKEN.with(|t|t.replace(t.get()+1))}
    pub unsafe fn close(fd:i32)->i32 {println!("close {fd}");0}
    pub unsafe fn kqueue()->i32 {request("kqueue",5)}
    pub unsafe fn fcntl(_:i32,_:i32,_:i32)->i32 {request("cloexec",0)}
    pub unsafe fn open(_:*const i8,_:i32)->i32 {request("open",handle())}
    pub unsafe fn inotify_init1(_:i32)->i32 {request("inotify",5)}
    pub unsafe fn inotify_add_watch(_:i32,_:*const i8,mask:u32)->i32 {
        assert_eq!(mask,3072);
        request("add",handle())
    }
    fn event()->i32 {
        let i=STEP.with(|s|s.replace(s.get()+1));
        println!("poll");
        if i!=0 {return 0}
        if fail("poll")||fail("retry")||fail("empty"){return -1}
        match mode().as_str() {"unknown"=>99,"rename"|"delete"|"ignore"|"noise"=>11,_=>0}
    }
    pub unsafe fn kevent(_:i32,changes:*const kevent,n:i32,out:*mut kevent,_:i32,_:*const timespec)->i32 {
        if n==1 {
            assert_eq!((*changes).fflags,7);
            return request("register",0)
        }
        let id=event();
        if id<=0{return id}
        (*out).ident=id as usize;
        1
    }
    pub unsafe fn read(_:i32,buf:*mut c_void,_:usize)->isize {
        let id=event();
        if id<=0{return id as isize}
        let mask=match mode().as_str() {"ignore"=>IN_IGNORED,"delete"=>IN_DELETE_SELF,"noise"=>64,_=>IN_MOVE_SELF};
        std::ptr::write_unaligned(buf.cast::<inotify_event>(),inotify_event{wd:id,mask,cookie:0,len:0});
        std::mem::size_of::<inotify_event>() as isize
    }
}
include!("watch_original.rs");
fn run()->io::Result<Option<PathBuf>> {
    let mut w=DirWatch::default();
    let role=std::env::args().nth(2).unwrap();
    let entries=if fail("nul"){vec!["/bad\0dir"]}else{vec!["/a","//a/./","/b","/c"]};
    if role!="link" {for p in &entries {w.watch(Path::new(p))?;}}
    if role!="dir" {for p in &entries {w.watch_symlink(Path::new(p))?;}}
    CHECK.with(|b|b.set(true));
    println!("check");
    w.first_changed()
}
fn main(){
    match run(){
        Ok(Some(p))=>println!("changed {}",p.display()),
        Ok(None)=>println!("clean"),
        Err(e)=>println!("error {e}"),
    }
}
