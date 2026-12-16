//! Record probe construction without scheduling an Xcode or simulator process.
#![allow(unused_variables,dead_code)]
use std::path::{Path,PathBuf};
use std::process::Command;
use std::fs;
mod applier_helpers;
type Result<T> = std::result::Result<T,String>;

fn repo_root()->PathBuf { PathBuf::from(env!("DIALOG_ROOT")) }
fn field(s:&str)->String {
    assert!(!s.contains(['\t','\n','\0']));
    s.replace(repo_root().to_str().unwrap(),"@ROOT")
}
fn words(values:&[String])->String {
    values.iter().map(|v|field(v)).collect::<Vec<_>>().join("\t")
}
fn strings(values:&[&str])->Vec<String> { values.iter().map(|s|s.to_string()).collect() }
mod tempfile {
    use super::*;
    pub struct Temp(PathBuf);
    impl Temp { pub fn path(&self)->&Path { &self.0 } }
    pub fn tempdir()->Result<Temp> {
        let base=PathBuf::from(std::env::var_os("DIALOG_TEMP").unwrap());
        assert!(base.is_relative());
        fs::create_dir_all(&base).map_err(|e|e.to_string())?;
        Ok(Temp(base))
    }
}
mod exact_apple_tool {
    use super::*;
    pub type Result<T>=super::Result<T>;
    pub mod build {
        use super::*;
        pub struct Product {
            pub bundle:PathBuf, pub executable:PathBuf, pub identifier:String,
            pub executable_bytes:u64, pub bundle_bytes:u64, pub ledger:(),
        }
    }
    pub fn strings(values:&[&str])->Vec<String> { super::strings(values) }
    pub fn sdk_tool(program:&str, args:&[String])->Result<String> {
        assert_eq!(program,"xcrun");
        assert_eq!(args,["--sdk","iphonesimulator","--show-sdk-path"]);
        Ok("@SDK".into())
    }
    pub fn run_swift(args:&[String],_dir:&Path)->Result<()> {
        println!("compile\t{}",words(args));
        Ok(())
    }
    pub fn run(program:&str,args:&[String])->Result<()> {
        assert_eq!(program,"/usr/bin/codesign");
        println!("sign\t{}",words(args));
        Ok(())
    }
}
fn begin(dir:&Path,tag:&str,module:&str,defines:&[&str],files:&[&Path]) {
    let paths=files.iter().map(|p|p.to_str().unwrap().into()).collect::<Vec<_>>();
    println!("build\t{}\t{}\t{}\t{}\t{}\t{}",dir.display(),tag,module,
             defines.len(),words(&strings(defines)),words(&paths));
}
struct TestSim;
fn run_probe(_device:&mut TestSim,product:&exact_apple_tool::build::Product,record:&str,args:&[&str])->Result<((),())> {
    let udid="DIALOG-UDID";
    let docs=Path::new("Documents");
    let params=strings(args);
    println!("request\t{}\t{}\t{}\t{}\t{}",udid,docs.display(),product.identifier,record,words(&params));
    // ORIGINAL_LAUNCH
    assert_eq!(launch.get_program(),"xcrun");
    let argv=launch.get_args().map(|a|a.to_str().unwrap().to_string()).collect::<Vec<_>>();
    println!("launch\t{}",words(&argv));
    Ok(((),()))
}
// ORIGINAL_BUILD
fn modal()->Result<()> {
    // ORIGINAL_MODAL
    Ok(())
}
// ORIGINAL_COMPILE
fn popover() {
    // ORIGINAL_POPOVER
}
fn main()->Result<()> {
    std::env::set_var("DIALOG_TEMP","modal");
    modal()?;
    std::env::set_var("DIALOG_TEMP","anchor");
    popover();
    Ok(())
}

