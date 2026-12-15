use std::path::{Path,PathBuf};
use std::sync::Mutex;
static SKIP:std::sync::OnceLock<usize>=std::sync::OnceLock::new();
mod original;
mod adapted;
#[allow(unused_imports)] mod bindings {include!("abi/batch.rs");}
use bindings::ffi as dt_ffi;
static TRACE: Mutex<Vec<String>>=Mutex::new(Vec::new());
mod script {
    #[derive(Debug,Clone)]
    pub struct Event(pub usize);
    impl Event {pub fn lean(&self)->String{self.0.to_string()}}
    #[derive(Debug,Clone)]
    pub struct Case{pub path:Option<std::path::PathBuf>,pub source:String,pub events:Vec<Event>}
}
use script::Case;
mod exact_plan {
    pub struct Plan {pub data:String,pub component_defs:Vec<u32>}
}
mod contract {
    use super::*;
    pub fn compile(s:&str)->Result<exact_plan::Plan,String>{
        if s.contains("refuse"){return Err(format!("refused {s}"))}
        Ok(exact_plan::Plan{data:s.into(),component_defs:if s.contains("lift"){vec![1]}else{vec![]}})
    }
    pub fn compile_path_source(p:&Path,s:&str)->Result<exact_plan::Plan,String>{
        compile(&format!("{} {s}",p.display()))
    }
    pub mod lean{
        use super::*;
        pub fn lean(s:&str,n:&str)->Result<String,String>{
            if s.contains("emit"){Err(format!("emit {s}"))}else{Ok(format!("{n} {s}"))}
        }
        pub fn lean_path(p:&Path,n:&str)->Result<String,String>{lean(&format!("path {}",p.display()),n)}
    }
}
mod oracle{
    use super::*;
    pub struct Oracle;
    impl Oracle{
        pub fn for_case(_:&exact_plan::Plan,_:&Case)->Self{Self}
        pub fn text(&self)->String{"call".into()}
    }
}
mod observe {
    use super::*;
    pub fn run(plan:exact_plan::Plan,oracle:oracle::Oracle,events:&[script::Event])->(Vec<String>,Option<oracle::Oracle>){
        (vec![plan.data,format!("{events:?}")],(!events.is_empty()).then_some(oracle))
    }
}
mod leanrun {
    use super::*;
    #[derive(Debug,Clone)]
    pub struct LeanCase{pub name:String,pub program:String,pub oracle:String,pub events:Vec<String>}
    pub fn run(cases:&[LeanCase],_:&Path,tag:&str)->Result<Vec<Vec<String>>,String>{
        TRACE.lock().unwrap().push(format!("{tag} {cases:?}"));
        if cases.iter().any(|c|c.program.contains("failed")) {return Err(format!("{tag} refused"))}
        Ok(cases.iter().map(|c|vec![c.program.clone(),"lean".into()]).collect())
    }
}
mod property_corpus {
    use super::*;
    pub fn check(c:&Case,lines:&[String],_:bool)->Result<(),String>{
        if c.source.contains("prop") || c.source.contains("left") && lines[1]!="lean" {
            Err(format!("property {}",lines[1]))
        } else {Ok(())}
    }
}
fn work_dir()->PathBuf {PathBuf::new()}
fn clone_case(c:&leanrun::LeanCase)->leanrun::LeanCase{c.clone()}
fn strip_lifted_component_lines(mut lines:Vec<String>)->Vec<String>{lines.push("projected".into()); lines}
fn compare(r:Vec<String>,l:Vec<String>)->Verdict{
    if r[0].contains("diff"){Verdict::Diff(l)}else{Verdict::Agree}
}
#[derive(Debug)]
enum Verdict { Refused(String),Emit(String),Agree,Expectation(String),Diff(Vec<String>) }
#[derive(Debug)]
struct Outcome {case:Case,verdict:Verdict,observations:Option<(Vec<String>,Vec<String>)>}
#[derive(Debug)]
struct Prepared {rust:Vec<String>,has_component_defs:bool,lean:leanrun::LeanCase}

fn random(seed:&mut u64,n:usize)->usize {
    *seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    (*seed>>32) as usize % n
}
fn hex(s:&[u8])->String{s.iter().map(|v|format!("{v:02x}")).collect()}
fn trace()->Vec<String>{
    let mut t=std::mem::take(&mut *TRACE.lock().unwrap());
    t.sort(); // the order across worker threads is unspecified
    t
}
fn main(){
    let rounds=std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    if let Some(i)=std::env::args().nth(2) {SKIP.set(i.parse().unwrap()).unwrap();}
    let mut seed=1090;
    let modes=["ok","refuse","emit","prop","left","diff","lift diff","prop diff","lift","failed"];
    for n in 0..96 {
        let cases=(0..n%15).map(|i|{
            let s=modes[random(&mut seed,modes.len())].to_string();
            Case{path:(i%2==0).then(||s.clone().into()),source:s,events:(0..i%4).map(script::Event).collect()}
        }).collect::<Vec<_>>();
        let batch=n%7;
        let want=original::check(cases.clone(),batch,"café");
        let before=trace();
        let got=adapted::check(cases,batch,"café");
        assert_eq!(format!("{want:?}"),format!("{got:?}"),"{n}");
        assert_eq!(before,trace(),"{n}");
    }
    let examples=["","+","0","1","2","3","+4","-1"," 2","2 ","2x","++3","01","999",
                  "18446744073709551615","18446744073709551616","000000000000000000000000000123","é","9\n"];
    for i in 0..rounds {
        let mut env=examples[i%examples.len()].to_owned();
        if i>=examples.len() {
            env=format!("{}",seed);
            if i%3==0{env.insert(random(&mut seed,env.len()+1),['+','0',' ','9','-','a'][i%6]);}
        }
        let count=random(&mut seed,37);
        let width=random(&mut seed,13);
        let cpu=random(&mut seed,13);
        let jobs=env.parse::<usize>().unwrap_or_else(|_| if cpu==0{2}else{(cpu/2).max(1)});
        let mut plan=[0;3];
        let got=dt_ffi::dt_batch_plan(count as u64,width as u64,cpu as u64,env.as_bytes(),&mut plan).unwrap();
        assert_eq!(got,jobs as u64);
        let batches=count.div_ceil(width.max(1));
        assert_eq!(plan,[width.max(1) as u64,batches as u64,jobs.min(batches) as u64]);
        let index=if i==0 {usize::MAX} else {seed as usize};
        let tag=examples[i%examples.len()];
        assert_eq!(adapted::dt_label(tag,false,index),format!("{tag}-{index}"));
        assert_eq!(adapted::dt_label(tag,true,index),format!("p{index}"));
        if i<examples.len()+12 {
            println!("{}\t{count}\t{width}\t{cpu}\t{jobs}\t{batches}\t{}\t{}\t{index}\t{}\t{}",hex(env.as_bytes()),jobs.min(batches),
                     hex(tag.as_bytes()),hex(format!("{tag}-{index}").as_bytes()),hex(format!("p{index}").as_bytes()));
        }
    }
}
