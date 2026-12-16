// Keep synthetic's cache decisions, substitute only its build and
// checker completions, clock-free file trace and incoming walk.
use std::cell::RefCell;
use std::path::PathBuf;
use serde_json::json;
type Snapshot=String;
type Expressions=Vec<(String,bool)>;
#[derive(Default)]
struct Checker{made:bool,failed:bool}
impl Checker{
    fn made(&mut self,_:&str){self.made=true;}
    fn failed(&self,_:&str)->bool{self.failed}
}
#[derive(Default)]
struct Server{
    dir:PathBuf,source:String,last_key:String,known:bool,checked:u8,
    kept:Option<(String,u8)>,rows:Option<(String,u8,(),())>,
    synthetic:Option<(String,Expressions,Option<u8>)>,checker:Checker,now:Option<String>,
}
struct Build{
    candidates:Expressions,kept:Option<u8>,rows:u8,paths:(),left:(),retention:Option<u8>,stale:bool,reused:bool
}
#[derive(Default)]
struct Probe { row:[u8;8],built:bool,reuse:u8,log:String }
thread_local!{static PROBE:RefCell<Probe>=RefCell::default();}
fn retention_build(_:&std::path::Path,kept:Option<u8>)->Build{
    PROBE.with(|v|{
        let mut p=v.borrow_mut();
        p.built=true;
        p.reuse=kept.unwrap_or_default();
        let [_,_,_,k,r,n,s,u]=p.row;
        Build{candidates:vec![(n.to_string(),false)],kept:(k>0).then_some(k),rows:r,paths:(),left:(),
              retention:(n!=0).then_some(n),stale:s!=0,reused:u!=0}
    })
}
impl Server{
    fn sources_key(&self)->String{self.source.clone()}
    fn retention_key(&self,snap:&Snapshot)->String{snap.clone()}
    fn known(&mut self,_:&str)->bool{self.checked+=1;self.known}
    fn snapshot(&self)->Result<Snapshot,()>{self.now.clone().ok_or(())}
}
include!("retention_body.rs");
fn main(){
    for line in std::fs::read_to_string("retention.ndjson").unwrap().lines(){
        let commands:Vec<[u8;8]>=serde_json::from_str(line).unwrap();
        let mut s=Server::default();
        let mut trace=vec![];
        for row in commands{
            PROBE.with(|v|*v.borrow_mut()=Probe{row,..Probe::default()});
            let [key,source,known,_,_,_,_,_]=row;
            let name=key.to_string();
            s.known=known!=0;
            s.checker.made=false;
            s.source=source.to_string();
            s.checked=0;
            let result=s.synthetic(&name);
            let mode=if PROBE.with(|v|v.borrow().built){2}else{u8::from(result.is_some())};
            let reuse=PROBE.with(|v|v.borrow().reuse);
            let log=PROBE.with(|v|v.borrow().log.clone());
            assert_eq!(s.last_key,name);
            let (cached,exprs,ret)=s.synthetic.as_ref().map(|(k,e,r)|(k.parse::<u8>().unwrap(),e[0].0.parse::<u8>().unwrap(),r.unwrap_or_default())).unwrap_or_default();
            s.checker.failed=source%2==1;
            s.now=(source!=0).then(||source.to_string());
            let under=s.known_under(&name);
            trace.push(json!([mode,reuse,log,s.kept.as_ref().map_or(0,|x|x.1),s.rows.as_ref().map_or(0,|x|x.1),
                              cached,exprs,ret,s.checker.made,under]));
        }
        println!("{}",json!(trace));
    }
}
