//! Recorder for fixture construction only. Nothing here supplies a UI observation.
#![allow(unused_variables,unused_mut,dead_code)]
use serde_json::{json,Value};
use std::{fs,path::{Path,PathBuf},sync::atomic::{AtomicUsize,Ordering}};
type Result<T>=std::result::Result<T,String>;
fn root()->PathBuf {PathBuf::from(".")}
fn prepare_native()->Result<()> {Ok(())}
fn emit(v:Value){println!("{v}")}
fn strings(words:&[&str])->Vec<String>{words.iter().map(|s|s.to_string()).collect()}
fn run(program:&str,args:&[String])->Result<()> {
    assert_eq!(program,"/usr/bin/plutil");
    emit(json!(["plist",args]));
    Ok(())
}
struct Simulator;
impl Simulator {
    fn named(_: &str)->Result<Self>{Ok(Self)}
    fn delete(self)->Result<()>{Ok(())}
    fn install(&self,p:&Product)->Result<()>{
        emit(json!(["install",p.bundle]));
        Ok(())
    }
}
fn run_field_xctest(_: &Simulator,case:&str)->Result<()> {
    emit(json!(["xctest",case]));
    Ok(())
}
struct Options {simulator:bool,development:bool,reference:bool}
struct Product {bundle:PathBuf}
mod build {
    use super::*;
    fn capture(o:Options,name:&str,path:&Path,kind:&str)->Result<Product> {
        assert!(o.simulator&&!o.reference);
        static NEXT:AtomicUsize=AtomicUsize::new(0);
        let index=NEXT.fetch_add(1,Ordering::Relaxed);
        let bundle=PathBuf::from(format!("job-{index}/Field.app"));
        fs::create_dir_all(&bundle).unwrap();
        fs::copy(path,format!("source-{index}.contract")).unwrap();
        emit(json!(["build",kind,o.development,name,path,bundle]));
        Ok(Product{bundle})
    }
    pub(super) fn build_app_from(o:Options,name:&str,path:&Path)->Result<Product> {
        capture(o,name,path,"app")
    }
    pub(super) fn build_image_field_probe(o:Options,name:&str,path:&Path)->Result<Product> {
        capture(o,name,path,"image")
    }
}
mod views;
fn record_plan(p:&exact_plan::Plan) {
    use exact_apple_tool::selection;
    assert!(!p.bindings.iter().any(|b|exact_core_plan::active_press_cue(p,&b)));
    assert!(!exact_core_link::plan_uses_foreground_blur(p));
    let v=views::project(p);
    let tabs:Vec<_>=p.routes.iter().map(|r|u8::from(r.tab)).collect();
    emit(json!(["plan",{
        "nodes":v.nodes,"bindings":v.bindings,"events":v.events,"spans":v.spans,"text":v.text,
        "derives":v.derives,"pool":&p.code[..],"timers":p.timers.len(),"tabs":tabs,
        "reports":selection::reports(p),"required":selection::required_inputs(p),
        "Image":selection::native(p,"Image"),"Svg":selection::native(p,"Svg"),
        "hints":selection::native_hints(p)
    }]));
}
fn walk_capturing(_: &mut Simulator,product:&Product,cold:&str,steps:&[Value],seed:&str,captures:impl Fn(usize)->bool)->Result<()> {
    static NEXT:AtomicUsize=AtomicUsize::new(0);
    let capture=NEXT.fetch_add(1,Ordering::Relaxed)+970;
    let extra_arguments:&[&str]=&[];
    // ARGS
    let mut paths=vec![];
    for index in 0..=steps.len(){
        assert!(!captures(index));
        let checkpoint=format!("{name}.{index}");
        let final_state=index==steps.len();
        let file=if final_state {&name} else {&checkpoint};
        paths.push(file.to_string());
    }
    emit(json!(["walk",product.bundle,capture,serde_json::to_string(steps).unwrap(),arguments,paths]));
    Ok(())
}
// FIXTURES
mod field_turn;
fn main()->Result<()>{
    std::env::set_current_dir(std::env::var_os("FORMS_SCRATCH").unwrap()).unwrap();
    field_turn::record_cases()
}
