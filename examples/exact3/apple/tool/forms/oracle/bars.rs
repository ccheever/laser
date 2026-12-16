//! Record native-bar compiler inputs. Repeated overwrites of a Swift file
//! must be snapshotted at the call, before the next variant is written.
#![allow(unused_variables)]
use std::{fs,path::{Path,PathBuf},process::Command};
use std::sync::atomic::{AtomicUsize,Ordering};

fn repo_root()->PathBuf { PathBuf::from(env!("RUST_TREE")) }
fn field(s:&str)->String {
    assert!(!s.contains(['\t','\n','\0']));
    s.replace(repo_root().to_str().unwrap(),"@ROOT")
}
fn show(name:&str,cmd:&Command){
    assert_eq!(cmd.get_program(),"xcrun");
    print!("{name}");
    for arg in cmd.get_args(){print!("\t{}",field(arg.to_str().unwrap()))}
    println!();
}
mod tempfile {
    use super::*;
    pub struct Temp(PathBuf);
    impl Temp {pub fn path(&self)->&Path {&self.0}}
    pub fn tempdir()->Result<Temp,String>{
        static NEXT:AtomicUsize=AtomicUsize::new(0);
        let path=PathBuf::from(format!("probe-{}",NEXT.fetch_add(1,Ordering::Relaxed)));
        fs::create_dir_all(&path).unwrap();
        Ok(Temp(path))
    }
}
struct Options { simulator:bool, development:bool, reference:bool }
mod build {
    use super::*;
    pub fn compile_app_from(o:Options,name:&str,source:&Path)->Result<(),String> {
        println!("product\t{}\t{}\t{}\t{}\t{}",o.simulator,o.development,o.reference,name,field(source.to_str().unwrap()));
        Ok(())
    }
}
fn snapshot(sources:&[&Path],defines:&[&str],out:&Path,cmd:&Command) {
    static INDEX:AtomicUsize=AtomicUsize::new(0);
    let n=INDEX.fetch_add(1,Ordering::Relaxed);
    let dir=PathBuf::from(format!("case-{n}"));
    fs::create_dir_all(&dir).unwrap();
    print!("input\t{n}\t{}\t{}",out.display(),defines.len());
    for def in defines {print!("\t{def}")}
    for source in sources {
        print!("\t{}",field(source.to_str().unwrap()));
        if source.is_relative(){
            let dest=dir.join(source);
            fs::create_dir_all(dest.parent().unwrap()).unwrap();
            fs::copy(source,dest).unwrap();
        }
    }
    println!();
    show("compile",cmd);
}
struct SimulatorLease{udid:String}
// ORIGINAL_CONSTRUCTORS
fn main(){
    search_font_survives_editor_changes_and_style_removal();
    native_back_and_tab_bar_identifiers_bind_rename_clear_with_w1_seeds();
    test_identifiers_fixture_compiles_for_ios_in_development_and_release();
    link_menu_tracks_the_opening_and_live_submenu();
}
