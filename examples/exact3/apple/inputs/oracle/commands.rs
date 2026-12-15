// Exercise the original two private modules with deterministic engine
// completions. The same driver is compiled again over the scratch shims.
#![allow(dead_code)]
extern crate self as exact_apple_session;
use std::{ffi::c_void, sync::{Arc,Mutex}};
pub type HapticEmit = Option<extern "C" fn(*mut c_void,u8)>;
pub type ClipboardEmit = Option<extern "C" fn(*mut c_void,*const u8,usize)>;
#[cfg(mixed)]
mod bindings {include!("abi/inputs.rs");}
#[cfg(mixed)]
use bindings::ffi as k;
mod commands {include!("commands.inc");}
mod haptics {include!("haptics.inc");}

struct Meta {closed:bool, haptics:Vec<u8>, clipboard:Vec<String>}
type Shared=(Arc<Mutex<Meta>>,);
struct WorkerSession {meta:Shared}
struct WorkerCore {meta:Shared, loaded:Loader}
struct Loader {engine:Inputs}
struct Inputs {flags:u32, calls:String}
impl Inputs {
    fn take_haptics(&mut self,mut f:impl FnMut(u8)){
        self.calls.push('h');
        if self.flags&1!=0 {for v in [0,127,255,0] {f(v)}}
    }
    fn take_clipboard_writes(&mut self,mut f:impl FnMut(&str)){
        self.calls.push('c');
        if self.flags&2!=0 {for s in ["","é","a\0b","🚌"] {f(s)}}
    }
}
impl WorkerCore {
    fn publish_modules(&mut self)->bool{
        self.loaded.engine.calls.push('m');
        self.loaded.engine.flags&4!=0
    }
    fn publish_window_intents(&mut self)->bool{
        self.loaded.engine.calls.push('w');
        self.loaded.engine.flags&8!=0
    }
}
struct Seen {meta:Shared, trace:Vec<String>}
impl Seen {
    fn add(&mut self,value:String){
        let unlocked=self.meta.0.try_lock().is_ok();
        self.trace.push(format!("{unlocked}:{value:?}"))
    }
}
extern "C" fn cue(ctx:*mut c_void,b:u8){unsafe{(*ctx.cast::<Seen>()).add(b.to_string())}}
extern "C" fn write(ctx:*mut c_void,p:*const u8,n:usize){
    unsafe{(*ctx.cast::<Seen>()).add(String::from_utf8(std::slice::from_raw_parts(p,n).to_vec()).unwrap())}
}
unsafe extern "C" fn wake(ctx:*mut c_void){(*ctx.cast::<Seen>()).add("wake".into())}
unsafe extern "C" fn release(ctx:*mut c_void){(*ctx.cast::<Seen>()).add("release".into())}
fn main(){
    if std::env::args().nth(1).as_deref()==Some("poison") {return poisoned()}
    for flags in 0..512 {
        let meta=(Arc::new(Mutex::new(Meta{closed:flags&16!=0,
            haptics:if flags&32!=0{vec![4]}else{vec![]},
            clipboard:if flags&64!=0{vec!["old".into()]}else{vec![]}})),);
        let mut worker=WorkerCore{meta:meta.clone(),loaded:Loader{engine:Inputs{flags,calls:String::new()}}};
        let mut session=WorkerSession{meta:meta.clone()};
        let mut seen=Seen{meta,trace:vec![]};
        let ctx=std::ptr::addr_of_mut!(seen).cast();
        let raw=std::ptr::addr_of_mut!(session).cast();
        let first=worker.publish_host_commands();
        let next=worker.publish_host_commands();
        let callback=commands::HostWake{ctx:ctx as usize,wake:if flags&128!=0{Some(wake)}else{None},
                                       drop_fn:if flags&256!=0{Some(release)}else{None}};
        callback.call();
        drop(callback);
        unsafe{
            haptics::exact_worker_take_haptics(std::ptr::null_mut(),ctx,Some(cue));
            commands::exact_worker_take_clipboard(std::ptr::null_mut(),ctx,Some(write));
            haptics::exact_worker_take_haptics(raw,ctx,None);
            commands::exact_worker_take_clipboard(raw,ctx,None);
            for _ in 0..2 {
                haptics::exact_worker_take_haptics(raw,ctx,Some(cue));
                commands::exact_worker_take_clipboard(raw,ctx,Some(write));
            }
        }
        let m=session.meta.0.lock().unwrap();
        println!("{flags} {first} {next} {} {:?} {:?} {:?}",worker.loaded.engine.calls,seen.trace,m.haptics,m.clipboard);
    }
}

fn poisoned() {
    use std::panic::{catch_unwind,AssertUnwindSafe};
    for flags in [0,1,2,3,16,17,18,19] {
        let meta=(Arc::new(Mutex::new(Meta{closed:flags&16!=0,haptics:vec![],clipboard:vec![]})),);
        let poisoned=catch_unwind(||{
            let _guard=meta.0.lock().unwrap();
            panic!("poison the test lock");
        });
        assert!(poisoned.is_err() && meta.0.is_poisoned());
        let mut worker=WorkerCore{meta:meta.clone(),loaded:Loader{engine:Inputs{flags,calls:String::new()}}};
        let result=catch_unwind(AssertUnwindSafe(||worker.publish_host_commands()));
        let message=match result {
            Ok(v)=>format!("returned {v}"),
            Err(payload)=>match payload.downcast::<String>() {
                Ok(s)=>*s,
                Err(other)=>String::from(*other.downcast::<&str>().unwrap()),
            },
        };
        let m=meta.0.lock().err().unwrap().into_inner();
        println!("{flags} {message} {} {:?} {:?}",worker.loaded.engine.calls,m.haptics,m.clipboard);
    }
}
