//! Compile the input-producing portions of the pinned cases in a disposable example.
//! Every output is a request. There are no simulated UIKit results.
#![allow(dead_code,unused_imports,unused_variables,unused_mut)]
use serde_json::{json,Value};
use std::{fs,path::{Path,PathBuf},sync::atomic::{AtomicUsize,Ordering}};
type Result<T>=std::result::Result<T,String>;
fn root()->PathBuf {PathBuf::from(".")}
fn prepare_native()->Result<()> {Ok(())}
fn emit(v:Value){println!("{v}")}
struct Simulator {id:String}
impl Simulator {
    fn named(_: &str)->Result<Self>{Self::create()}
    fn create()->Result<Self>{Ok(Self{id:"NAV-UDID".into()})}
}
#[derive(Clone,Copy)]
struct Options {simulator:bool,development:bool,reference:bool}
struct Product {bundle:PathBuf}
mod build {
    use super::*;
    pub(super) fn build_app_from(o:Options,name:&str,path:&Path)->Result<Product> {
        assert!(o.simulator&&!o.reference);
        static NEXT:AtomicUsize=AtomicUsize::new(0);
        let index=NEXT.fetch_add(1,Ordering::Relaxed);
        let bundle=PathBuf::from(format!("job-{index}/Phase.app"));
        fs::create_dir_all(&bundle).unwrap();
        fs::copy(path,format!("source-{index}.contract")).unwrap();
        emit(json!(["build",o.development,name,path,bundle]));
        Ok(Product{bundle})
    }
}
fn strings(words:&[&str])->Vec<String>{words.iter().map(|s|s.to_string()).collect()}
fn sdk_tool(command:&str,words:&[String])->Result<()> {
    emit(json!(["appearance",command,words]));
    Ok(())
}
// APPEARANCE
// FIXTURES
// WALK
fn walk_with_capture(device:&mut Simulator,product:&Product,cold:&str,steps:&[Value],
                     seed:&str,extra_arguments:&[&str],
                     _:impl Fn(&Simulator,&str,&Value,usize,&Path)->Result<Option<PathBuf>>)->Result<Value>{
    static NEXT:AtomicUsize=AtomicUsize::new(0);
    let capture=NEXT.fetch_add(1,Ordering::Relaxed)+970;
    // ARGS
    let mut frames=vec![];
    // FRAME
        let mut paths=vec![if final_state{name.clone()}else{checkpoint.clone()},screenshot];
        if !final_state{paths.push(format!("{checkpoint}.advance"))}
        frames.push(paths);
    }
    emit(json!(["walk",product.bundle,capture,serde_json::to_string(steps).unwrap(),arguments,frames]));
    Ok(Value::Null)
}
mod dismissal;
mod viewport_work;
mod paint_capture;
mod painted_repairs;
fn main()->Result<()> {
    std::env::set_current_dir(std::env::var_os("NAV_SCRATCH").unwrap()).unwrap();
    dismissal::cases()?;
    viewport_work::cases()?;
    painted_repairs::cases()
}
