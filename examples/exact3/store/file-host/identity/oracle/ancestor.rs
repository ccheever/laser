// Run the original publish_ancestor. Each mock only supplies the named
// operation's reply. Stop at the first missing completion. Retain the
// first unanswered operation even if the method attempts cleanup.
mod ancestor {
use std::path::{Path,PathBuf};
use std::cell::RefCell;
type Refusal=u32;
#[derive(Default)]
struct Tape { replies:Vec<u8>, index:usize, pending:u32, last:u32, staged_present:bool, present:bool }
thread_local! {static TAPE:RefCell<Tape>=RefCell::default();}
fn ask(op:u32)->Result<bool,u32> {
    TAPE.with_borrow_mut(|t| {
        t.last=op;
        let Some(&reply)=t.replies.get(t.index) else {
            if t.pending==0 { t.pending=op; }
            return Err(31);
        };
        t.index+=1;
        if op==2 { t.present=reply==1; }
        if op==8 { t.staged_present=reply==1; }
        if reply==2 { Err(31) } else { Ok(reply==1) }
    })
}
fn last()->u32 {TAPE.with_borrow(|t| t.last)}
fn damage(_: &str)->u32 {30}
fn host_error(n:u32)->u32 {n}
const ANCESTOR_PENDING:&str="pending";
const ANCESTOR_PUBLISHED:&str="published";
struct NativeDirectory;
struct Lease;
struct Names;
impl Lease {
    fn namespace(_: &Path,_:bool)->Result<(),u32>{ask(1).map(drop)}
    fn parent(_: &Path)->&Path{Path::new("parent")}
}
impl Names {
    fn exists(&mut self,p:&Path)->Result<bool,u32>{ask(if p==Path::new("final"){2}else{8})}
    fn mkdir(&mut self,_:&Path)->Result<(),u32>{ask(9).map(drop)}
    fn read(&mut self,_:&Path)->Result<(),u32>{ask(13).map(drop)}
    fn rename(&mut self,from:&Path,to:&Path)->Result<(),u32>{
        ask(if from==Path::new("final") {if last()==19 {20}else{17}}
            else if to==Path::new("final") {18} else {21}).map(drop)
    }
    fn directory(&mut self,p:&Path)->Result<(),u32>{ask(if p==Path::new("final"){22}else{19}).map(drop)}
}
fn verified_marker(p:&Path,_:&mut Names)->Result<bool,u32>{ask(if p==Path::new("final"){3}else{14})}
fn publication_stage(_:&Path,_:&mut Names)->Result<PathBuf,u32>{
    if !TAPE.with_borrow(|t|t.present) {ask(7)?;}
    Ok(PathBuf::from("stage"))
}
fn marked_stage(_:&Path,_:&mut Names)->Result<bool,u32>{ask(4)}
fn verified_file(_:&Path,_:&mut Names)->Result<bool,u32>{ask(if last()==4 {5}else{15})}
fn recovery_destination(_:&Path,_:&mut Names)->Result<PathBuf,u32>{ask(6)?;Ok(PathBuf::from("stage"))}
fn claim_directory(_:&Path,_:&mut Names)->Result<(),u32>{
    ask(if TAPE.with_borrow(|t|t.staged_present){11}else{10}).map(drop)
}
fn staging(_:&Path)->Result<PathBuf,u32>{Ok(PathBuf::from(if ask(12)? {"stage"}else{"recovery"}))}
fn mark_publication(_:&Path,_:&mut Names)->Result<bool,u32>{ask(16)}
mod fs {pub fn read_dir(_:&std::path::Path)->Result<(),u32>{Ok(())}}
fn staged_entries(_:(),_:bool)->Result<(),u32>{Ok(())}
impl NativeDirectory {
    fn names(&self)->Names { Names }
    ORIGINAL
}
pub fn run(replies:&[u8])->u32 {
    TAPE.set(Tape{replies:replies.to_vec(),..Default::default()});
    let result=NativeDirectory.publish_ancestor(Path::new("final"));
    let pending=TAPE.with_borrow(|t|t.pending);
    if pending==0 {result.err().unwrap_or(0)} else {pending}
}
}
