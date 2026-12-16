// The original support::presented owns ordering, propagation and
// teardown. Host primitives report one injected failure per trace.
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use serde_json::{json, Value};
type Result<T> = std::result::Result<T,String>;

#[derive(Default)]
struct Host {
    fail: usize,
    trace: Vec<u8>,
    seed: String,
}
thread_local! {static HOST: RefCell<Host> = RefCell::new(Host::default());}

fn step(operation:u8) -> Result<()> {
    HOST.with(|state| {
        let mut h=state.borrow_mut();
        h.trace.push(operation);
        if h.trace.len()==h.fail {Err(operation.to_string())} else {Ok(())}
    })
}

fn root() -> PathBuf { PathBuf::from("fixture") }
mod fs {
    use super::*;
    pub fn create_dir_all(_: &Path) -> Result<()> {step(2)}
    pub fn write(path:impl AsRef<Path>,_:impl AsRef<[u8]>) -> Result<()> {
        step(if path.as_ref().ends_with("readback.json"){17}else{3})
    }
    pub fn copy(_:PathBuf,_:PathBuf) -> Result<()> {step(4)}
    pub fn remove_file(_:&Path) -> Result<()> {step(16)}
}
mod build {
    use super::*;
    pub fn prebuild_resident()->Result<()> {step(1)}
    pub fn build_resident_from(_:&str,_:&Path,_:&Path)->Result<()> {step(5)}
}
struct Simulator { id:String }
impl Simulator {
    fn named(name:&str)->Result<Self> {step(6)?; Ok(Self{id:name.into()})}
    fn install(&mut self,_:&())->Result<()> {step(7)}
    fn start(&mut self,_:&(),args:&[&str])->Result<u32> {
        HOST.with(|h|h.borrow_mut().seed=args[1].into());
        step(10)?;
        Ok(31)
    }
    fn stop(&mut self,pid:u32)->Result<()> {assert_eq!(pid,31);step(15)}
    fn delete(&mut self)->Result<()> {step(18)}
}
mod exact_apple_tool {
    use super::*;
    pub fn strings(args:&[&str])->Vec<String> {args.iter().map(|v|v.to_string()).collect()}
    pub fn sdk_tool(_:&str,args:&[String])->Result<()> {
        step(if args[3]=="appearance"{8}else{9})
    }
}
enum Record { Open(String), Style{test_id:String,property:String}, Press(String) }
fn connect(_:&Path)->Result<()> {step(11)}
fn exchange(_:&mut (),r:Record,_:Option<(&Path,Value)>)->Result<Value> {
    step(match r {Record::Open(_)=>12,Record::Style{..}=>13,Record::Press(_)=>14})?;
    Ok(Value::Null)
}
mod typography {pub fn geometry(_:&serde_json::Value)->Vec<String> {vec![]}}
fn compare(_:&Value)->Vec<&'static str>{vec![]}
mod support { include!("support.inc"); }

fn main() {
    for family in [2,3] {
        let (n,seeds) = if family==2 {
            (11, vec![("kerning-dropped","kerning")])
        } else {
            (10,vec![("tabular-figures-dropped","numeric"),("underline-missing","underline"),("italic-dropped","italic")])
        };
        let mut failures=vec![0];
        while let Some(fail)=failures.pop() {
            HOST.with(|h|*h.borrow_mut()=Host{fail,..Host::default()});
            let outcome=support::presented("probe",String::new(),
                |_|(0..n).map(|i|(i.to_string(), Value::Null)).collect(),&seeds,
                |_|HOST.with(|h|seeds.iter().filter(|x|x.0==h.borrow().seed)
                    .map(|x|x.1.to_owned()).collect()), n*12*(seeds.len()+1));
            let code=outcome.err().map(|s|s.parse::<u32>().unwrap()).unwrap_or(0);
            HOST.with(|h| {
                let h=h.borrow();
                if fail==0 {
                    for op in 1..=18 {
                        failures.push(h.trace.iter().position(|x|*x==op).unwrap()+1);
                    }
                    failures.push(h.trace.len());
                    failures.push(h.trace.iter().rposition(|x|*x==13).unwrap()+1);
                }
                let trace:String=h.trace.iter().map(|x|format!("{x:02x}")).collect();
                println!("{}",json!([family,fail,trace,code]));
            })
        }
    }
}
