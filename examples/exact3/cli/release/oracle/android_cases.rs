#![allow(dead_code,unused_imports)]
use exact_op::{Arg,Request,Outcome};
use exact_toolchain_api::DistributionProfile;
use serde_json::{json,Value};
use std::{cell::{Cell,RefCell},ffi::{OsString,OsStr},path::{Path,PathBuf},process::{Command,Output,ExitStatus},os::unix::process::ExitStatusExt,io,hint::black_box};
mod k { include!(env!("XCLI_BINDINGS")); }
include!("reader.rs");
mod stock { use super::*; include!("stock_android.rs"); }
mod typed { use super::*; include!("typed_android.rs"); }

thread_local!{
    static ID:Cell<u32>=Cell::new(0);
    static TIME:Cell<bool>=Cell::new(false);
    static LOG:RefCell<Vec<Value>>=RefCell::new(vec![]);
    static STEPS:RefCell<Vec<Value>>=RefCell::new(vec![]);
    static REPLIES:RefCell<Vec<u32>>=RefCell::new(vec![]);
}
fn fail(i:u32)->bool {ID.get()%24==i}
fn log(f:impl FnOnce()->Value) {
    if !TIME.get(){ LOG.with_borrow_mut(|v|v.push(f())); }
}
fn err()->io::Error { io::Error::other("mock failure 💡") }
fn capture(s:&k::XcliAndroidStaging,facts:&[u32],profile:&str,dest:&str,mode:&[u8],path:&str,detail:&str,bytes:&[u8],permit:bool,answer:&[u8]){
    if TIME.get(){return}
    let history=REPLIES.with_borrow(|v|v.clone());
    STEPS.with_borrow_mut(|v|v.push(json!([s.step,facts,profile,dest,std::str::from_utf8(mode).unwrap(),path,detail,bytes,permit,history,answer])));
}
fn record_reply(r:u32) {if !TIME.get(){REPLIES.with_borrow_mut(|v|v.push(r))}}
fn probe(p:&Path)->bool {
    log(||json!(["is_file",p]));
    if p.ends_with("app.contract"){!fail(1)}else{!fail(5)}
}
fn host_root(s:&str)->Option<OsString>{
    log(||json!(["root",s]));
    (ID.get()/24&1!=0).then(||"core".into())
}
mod fs {
    use super::*;
    pub fn create_dir_all(p:&Path)->io::Result<()>{
        log(||json!(["mkdir",p]));
        if fail(6){Err(err())}else{Ok(())}
    }
    pub fn read(p:&Path)->io::Result<Vec<u8>> {
        log(||json!(["read",p]));
        match ID.get()%24 {
            10=>Err(err()),11=>Ok(vec![]),12=>Ok(b"PK\x03".to_vec()),
            13=>Ok(b"PK\x04\x03".to_vec()),15=>Ok(b"PK\x03\x04".to_vec()),
            _=>Ok(b"PK\x03\x04\xff\x00verified".to_vec())
        }
    }
    pub fn rename(from:&Path,to:&Path)->io::Result<()>{
        log(||json!(["rename",from,to]));
        if fail(14){Err(err())}else{Ok(())}
    }
}
mod tempfile {
    use super::*;
    pub struct Builder(String);
    pub struct Dir(PathBuf);
    impl Dir {pub fn path(&self)->&Path{&self.0}}
    impl Drop for Dir{fn drop(&mut self){log(||json!(["drop",self.0]))}}
    impl Builder {
        pub fn new()->Self{Self(String::new())}
        pub fn prefix(mut self,s:&str)->Self{self.0=s.into();self}
        pub fn tempdir_in(self,out:&Path)->io::Result<Dir>{
            log(||json!(["stage",out,self.0]));
            if fail(7){Err(err())}else{Ok(Dir(out.join(self.0+"tmp")))}
        }
    }
}
struct HostCommand(Command);
impl HostCommand {
    fn new(p:impl AsRef<OsStr>)->Self{Self(Command::new(p))}
    fn arg(&mut self,v:impl AsRef<OsStr>)->&mut Self{self.0.arg(v);self}
    fn args(&mut self,v:impl IntoIterator<Item=impl AsRef<OsStr>>)->&mut Self{self.0.args(v);self}
    fn current_dir(&mut self,v:&Path)->&mut Self{self.0.current_dir(v);self}
    fn output(&mut self)->io::Result<Output>{
        log(||json!(["command",self.0.get_program().to_str(),self.0.get_current_dir(),self.0.get_args().map(|x|x.to_str()).collect::<Vec<_>>()]));
        if fail(8){return Err(err())}
        let code=if fail(9){1<<8}else{0};
        let stderr=match ID.get()/24 {
            0=>vec![],1=>b"\xffone\r\n\n\rtwo\n".to_vec(),
            _=>(0..24).map(|i|format!("line {i}\r\n")).collect::<String>().into_bytes(),
        };
        Ok(Output{status:ExitStatus::from_raw(code),stdout:vec![],stderr})
    }
}
fn req(i:u32)->Request{
    let arg=|s:&str| Some(Arg::String(s.to_owned()));
    let profile=if fail(3){arg("beta")}else if i/24&1==0{None}else{arg("direct")};
    let mut r=Request{
        verb:"build",host:Some("android"),target:None,argv:vec![],cwd:"app".into(),
        flags:[("unsigned",fail(2)||fail(1)),("allow-unpinned-host-pack",fail(4))].into(),
        args:[("profile",profile),("out",match i/24%4{0=>None,1=>arg(""),2=>arg("out folder"),_=>arg("/other/é\"")})].into(),
    };
    for (n,key) in ["sdk","bundle-id","version","build-number","host-pack"].into_iter().enumerate(){
        r.args.insert(key,if fail(n as u32+16) || fail(2) {arg("")}else{None});
    }
    r
}
fn main(){
    let cases=(0..192).map(|i|{ID.set(i);req(i)}).collect::<Vec<_>>();
    let time=std::env::args().nth(1);
    TIME.set(time.is_some());
    let profile=DistributionProfile::parse("direct").unwrap();
    let mode=json!({"tag":"android","cached":true});
    let start=std::time::Instant::now();
    for idx in 0..if time.is_some(){3072}else{192} {
        let i=idx%192;
        ID.set(i);
        let r=&cases[i as usize];
        let release=i>=96;
        if let Some(arm)=&time {
            let invoke=if arm=="adapter"{typed::build_android}else{stock::build_android};
            let _=black_box(invoke(black_box(r),release,profile,mode.clone()));
            continue
        }
        let original=stock::build_android(r,release,profile,mode.clone());
        let effects=LOG.take();
        let actual=typed::build_android(r,release,profile,mode.clone());
        assert_eq!(effects,LOG.take(),"effects {i}");
        let result=match (original,actual) {
            (Ok(a),Ok(b))=>{
                assert_eq!((&a.result,&a.text,&a.artifacts,&a.findings,&a.next),(&b.result,&b.text,&b.artifacts,&b.findings,&b.next),"{i}");
                json!([a.result,a.text,a.artifacts])
            }
            (Err(a),Err(b))=>{assert_eq!(a,b,"error {i}");json!(a)}
            _=>panic!("outcome {i}")
        };
        REPLIES.take();
        println!("{}",json!([i,result,effects,STEPS.take()]));
    }
    if time.is_some(){println!("{} 3072",start.elapsed().as_nanos())}
}
