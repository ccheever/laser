//! The recorder supplies an SDK path token and a writable scratch directory.
//! Never sign, install, launch, or contact a device service.
#![allow(unused_variables,unused_mut,dead_code)]
use std::{fs,path::{Path,PathBuf},sync::atomic::{AtomicUsize,Ordering}};
type Result<T>=std::result::Result<T,String>;
fn root()->PathBuf {PathBuf::from(".")}
fn strings(words:&[&str])->Vec<String>{words.iter().map(|s|s.to_string()).collect()}
fn sdk_tool(command:&str,args:&[String])->Result<String>{
    println!("sdk\t{command}\t{}",args.join("\t"));
    Ok("@SDK".into())
}
fn run_swift(args:&[String],dir:&Path)->Result<()>{
    static NEXT:AtomicUsize=AtomicUsize::new(0);
    let index=NEXT.fetch_add(1,Ordering::Relaxed);
    let case=PathBuf::from(format!("case-{index}"));
    for file in args.iter().filter(|s|s.ends_with(".swift")){
        let path=case.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::copy(file,path).unwrap();
    }
    println!("swift\t{index}\t{}",args.join("\t"));
    Ok(())
}
fn run(command:&str,args:&[String])->Result<()>{
    println!("sign\t{command}\t{}",args.join("\t"));
    Ok(())
}
mod applier_helpers;
mod modal_sheet_bounds {
    use super::*;
    pub struct ModalBoundsSim;
    pub fn run_probe_record(_: &mut ModalBoundsSim,product:&str,record:&str,args:&[&str])->Result<Vec<String>>{
        println!("request\t{product}\t{record}{}",args.iter().map(|arg| format!("\t{arg}")).collect::<String>());
        Ok(vec![])
    }
    fn repo_root()->PathBuf {root()}
    // BOUNDS
}
// MODALS
fn main()->Result<()>{
    fs::create_dir_all("bounds").unwrap();
    modal_sheet_bounds::bounds()?;
    a_modal_waits_for_a_ready_presenter_and_is_presented_when_it_clears()?;
    a_modal_chain_records_only_presented_groups_reorders_and_presents_on_window_entry()
}
