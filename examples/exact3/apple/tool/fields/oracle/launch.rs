use exact_apple_tool::{strings,Result};
use serde_json::{json,Value};
use std::{path::PathBuf,cell::RefCell};

thread_local! {static TRACE: RefCell<Vec<String>>=RefCell::default();}
struct Product {identifier:String}
struct Simulator {id:String,pids:Vec<i32>}
mod fs {
    pub fn remove_file(path:std::path::PathBuf)->std::io::Result<()> {
        super::TRACE.with_borrow_mut(|v|v.push(path.file_name().unwrap().to_str().unwrap().into()));
        std::fs::remove_file(path)
    }
}
fn run(program:&str,args:&[String])->Result<String> {
    assert_eq!(program,"xcrun");
    TRACE.with_borrow_mut(|v|v.push(args.join("\0")+"\0"));
    Ok("app: 810".into())
}
include!("launch.inc");
impl Simulator {
    fn documents(&self,_:&Product)->Result<PathBuf> {Ok(std::env::current_dir().unwrap().join("documents"))}
    fn tree(&self,_:&Product,name:&str,pid:i32)->Result<Value> {
        assert_eq!(pid,810);
        TRACE.with_borrow_mut(|v|v.push(name.into()));
        Ok(Value::Null)
    }
}
fn emit(mode:u32,seed:&str,name:&str,args:&[&str]) {
    let product=Product{identifier:"org.exact.notes".into()};
    let mut device=Simulator{id:"owned device".into(),pids:vec![]};
    let dir=device.documents(&product).unwrap();
    std::fs::create_dir_all(&dir).unwrap();
    for stale in [name.to_owned(),format!("after-{name}"),format!("{name}.free")] {
        std::fs::write(dir.join(stale),b"old").unwrap();
    }
    let (_,pid)=device.launch(&product,name,args).unwrap();
    assert_eq!(device.pids,[pid]);
    let trace=TRACE.with_borrow_mut(std::mem::take);
    println!("{}",json!(["launch",mode,seed,name,device.id,product.identifier,trace]));
}
fn main(){
    for (seed,_) in FIELD_SEEDS {
        emit(0,seed,&format!("field-{seed}.json"), &["--notes-suite","--native-field-suite","--applier-seed",seed]);
    }
    for seed in STATE_SEEDS {
        emit(1,seed,&format!("field-state-{seed}.json"), &["--notes-suite","--applier-fixtures","--applier-seed",seed]);
    }
    for seed in ["","uses-identifier-as-node"] {
        emit(1,seed,&format!("window-identity-{seed}.json"), &["--notes-suite","--applier-fixtures","--applier-seed",seed]);
    }
    for seed in NOTE_SEEDS {
        let name=format!("notes-{}.json",if seed.is_empty() {"control"} else {seed});
        emit(2,seed,&name,&["--notes-suite","--applier-seed",seed]);
    }
    emit(2,"","notes-core-control.json",&["--notes-suite","--applier-seed",""]);
    for name in ["timing.json","projection-probe.json","future-piece.json","schema-0.json"] {
        emit(3,"",name,&["--notes-suite","--applier-fixtures"]);
    }
    for seed in PAINT_SEEDS {
        for appearance in ["light","dark"] {
            emit(1,seed.0,&format!("{appearance}-{}.json",seed.0), &["--notes-suite","--applier-fixtures","--applier-seed",seed.0]);
        }
    }
}
