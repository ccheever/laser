// Exercise the original private function. Doubles record the operations at
// the carrier and directory boundaries, including cleanup on error.
use std::{cell::RefCell, path::{Path, PathBuf}, sync::Arc};
thread_local! {
    static TRACE: RefCell<(u32, String)> = RefCell::new((0, String::new()));
}
fn op(c: char) -> u32 {
    TRACE.with(|t| {
        let mut row = t.borrow_mut();
        row.1.push(c);
        row.0
    })
}
mod tempfile {
    use super::*;
    pub struct TempDir(PathBuf);
    impl TempDir {pub fn path(&self) -> &Path {&self.0}}
    impl Drop for TempDir { fn drop(&mut self) {op('7');} }
    pub struct Builder;
    impl Builder {
        pub fn new() -> Self {Self}
        pub fn prefix(self, s: &str) -> Self {assert_eq!(s,"replay-"); self}
        pub fn tempdir_in(self, dir: &Path) -> std::io::Result<TempDir> {
            if op('2')==2 {return Err(std::io::Error::other("temp"))}
            Ok(TempDir(dir.join("replay-test")))
        }
    }
}
struct Hosts;
struct Launched;
enum Record { Close, Relaunch }
#[derive(Debug)]
enum Answered { Relaunched, Closed }
#[derive(Debug)]
struct Diagnostic { message: String }
struct Answer {result:Result<Answered,Diagnostic>}
impl Hosts {
    fn launch_resident(&self, carrier:&str, app:&Path, path:&Path) -> Result<Launched,String> {
        assert_eq!(path,app.join("replay-test").join(carrier));
        if op('4')==4 {return Err("launch".into())}
        Ok(Launched)
    }
}
impl Launched {
    fn replay_candidate(&self, path:&Path) -> Result<Option<Self>,String> {
        assert!(path.ends_with("replay-test/staged"));
        match op('3') {3=>Err("copy".into()),8=>Ok(Some(Self)),_=>Ok(None)}
    }
    fn send(&mut self, r:Record) -> Answer {
        Answer {result:match r {
            Record::Relaunch=>match op('5') {
                5=>Err(Diagnostic{message:"refused".into()}),
                6=>Ok(Answered::Closed),
                _=>Ok(Answered::Relaunched),
            },
            Record::Close=>{op('6'); Ok(Answered::Closed)}
        }}
    }
}
mod replay {include!("reference.rs");}
fn main() {
    let root=std::env::current_dir().unwrap();
    for fault in [0,1,2,3,4,5,6,8] {
        TRACE.with(|t| *t.borrow_mut()=(fault,"1".into()));
        let scratch=if fault==1 {root.join("reference.rs")} else {root.clone()};
        let launch=replay::ReplayLaunch{hosts:Arc::new(Hosts),carrier:"staged".into(),app:root.clone(),scratch};
        let result=launch.candidate(&Launched);
        let answer=match result.as_ref() {
            Ok(_)=>"ok",
            Err(_) if fault==1=>"mkdir",
            Err(e)=>e,
        };
        TRACE.with(|t| println!("{}\t{}\t{}",fault,t.borrow().1,answer));
    }
}
