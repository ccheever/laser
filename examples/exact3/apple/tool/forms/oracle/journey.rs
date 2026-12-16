//! Input recorder, never an XCTest or simulator host.
#![allow(unused_variables,dead_code)]
use std::{path::{Path,PathBuf},fs,sync::atomic::{AtomicUsize,Ordering}};
use serde_json::json;
type Result<T>=std::result::Result<T,Failure>;
#[derive(Debug)]
enum Failure { Internal(String), Environment(String) }
impl From<String> for Failure {fn from(s:String)->Self{Self::Internal(s)}}
impl From<&str> for Failure {fn from(s:&str)->Self{s.to_owned().into()}}
impl std::fmt::Display for Failure {
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{
        match self {Self::Internal(s)|Self::Environment(s)=>f.write_str(s)}
    }
}
fn root()->PathBuf {PathBuf::from(std::env::var_os("RUST_TREE").unwrap())}
fn emit(tag:&str,args:&[String]) {
    let raw=serde_json::to_string(&(tag,args)).unwrap();
    println!("{}",raw.replace(root().to_str().unwrap(),"@ROOT"));
}
fn run(name:&str,args:&[String])->Result<String>{
    assert!(matches!(name,"xcodebuild"|"xcrun"));
    emit(name,args);
    Ok(String::new())
}
struct Scratch(PathBuf);
impl Scratch {
    fn create()->Result<Self>{
        static NEXT:AtomicUsize=AtomicUsize::new(0);
        let n=NEXT.fetch_add(1,Ordering::Relaxed);
        let path=PathBuf::from(format!("job-{n}"));
        fs::create_dir(&path).unwrap();
        emit("case",&[path.display().to_string()]);
        Ok(Self(path))
    }
}
mod simulator {
    use super::*;
    pub fn simctl(words:&[&str])->Result<String>{
        assert!(matches!(words[0],"get_app_container"|"install"));
        emit("simctl",&words.iter().map(|s|s.to_string()).collect::<Vec<_>>());
        Ok(format!("@DATA-{}",words[2]))
    }
}
mod exact_session_ios {
    use super::*;
    pub struct IsolatedSimulator;
    impl IsolatedSimulator {
        pub fn create(dir:&Path,name:&str,_:&Path,id:&str)->Result<Self>{
            emit("lease",&[dir.display().to_string(),name.into(),id.into()]);
            Ok(Self)
        }
        pub fn id(&self)->&str{"FORM-UDID"}
    }
}
mod build {
    use super::*;
    #[derive(Clone,Copy)]
    pub struct Options {pub simulator:bool,pub development:bool,pub reference:bool}
    pub struct Product {pub identifier:String,pub bundle:PathBuf}
    pub fn prebuild(sim:bool)->Result<()> {
        assert!(sim);
        emit("prebuild",&["simulator".into()]);
        Ok(())
    }
    pub fn record(kind:&str,name:&str,src:&Path)->Result<Product>{
        static NEXT:AtomicUsize=AtomicUsize::new(0);
        let n=NEXT.fetch_add(1,Ordering::Relaxed);
        let bundle=PathBuf::from(format!("slot-{n}/Hello.app"));
        let identifier=format!("org.example.slot{n}");
        let path=if src.is_dir(){src.join("app.contract")}else{src.into()};
        fs::copy(&path,format!("input-{n}.contract")).unwrap();
        emit("product",&[kind.into(),name.into(),path.display().to_string(),identifier.clone(),bundle.display().to_string()]);
        Ok(Product{identifier,bundle})
    }
    pub fn build_app_from(opts:Options,name:&str,src:&Path)->Result<Product>{
        assert!(opts.simulator && !opts.reference);
        record(if opts.development{"development"}else{"release"},name,src)
    }
    pub fn build_resident_from(name:&str,_:&Path,src:&Path)->Result<Product>{record("resident",name,src)}
    pub mod resident {
        use super::*;
        pub type Publication=Product;
        pub struct Resident;
        impl Resident {
            pub fn preflight(name:&str,src:&Path)->Result<()> {
                emit("preflight",&[name.into(),src.display().to_string()]);
                Ok(())
            }
            pub fn launch(name:&str,_:&Path,src:&Path)->Result<Product>{record("resident",name,src)}
        }
    }
}
mod products;
mod commands;
mod journey;
fn main()->Result<()>{
    std::env::set_current_dir(std::env::var_os("FORMS_SCRATCH").unwrap()).unwrap();
    commands::record_all()?;
    let base=root().join("apps/navigation-forms");
    let mut check=|name:&str,result:Result<()>| {
        emit("helper",&[name.into(),result.err().map(|e|e.to_string()).unwrap_or_default()]);
    };
    check("counted",products::counted_source(&base,Path::new("counted")));
    check("seeded",products::seeded_source(&base,Path::new("seeded")));
    check("without-submit",products::without_submit_source(&base,Path::new("no-submit")));
    let pair=products::build_both(&base,Path::new("both"));
    pair.development?; pair.release?;
    products::seeded_development(&base,Path::new("stamp"))?;
    products::seeded_release(&base)?;
    products::without_submit_release(&base)?;
    assert!(products::replace_once("x","z","").is_err());
    assert!(products::replace_once("xx","x","").is_err());
    Ok(())
}
