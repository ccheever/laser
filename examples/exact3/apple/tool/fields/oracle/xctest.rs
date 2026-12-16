// The original function receives scripted file and xcodebuild completions.
// Preserve argv boundaries, including empty arguments and spaces in paths.
use serde_json::json;
use std::{cell::RefCell, path::{Path, PathBuf}};
type Result<T> = std::result::Result<T,String>;
struct Simulator { id: String }
#[derive(Default)]
struct Host {
    requests: Vec<String>,
    fault: usize,
    output: String,
    printed: String,
}
thread_local! { static HOST: RefCell<Host> = RefCell::default(); }
fn root() -> PathBuf { "repo tree".into() }
mod build {
    pub fn product_directory(name: &str) -> super::PathBuf {
        super::root().join("target/skelios").join(name)
    }
}
fn request(args: &[&str]) -> Result<()> {
    HOST.with_borrow_mut(|h| {
        h.requests.push(args.join("\0"));
        if h.requests.len()==h.fault { Err(h.fault.to_string()) } else { Ok(()) }
    })
}
fn run(program: &str,args: &[String]) -> Result<String> {
    request(&[program,&args.join("\0")])?;
    Ok(HOST.with_borrow(|h| h.output.clone()))
}
mod fs {
    use super::*;
    pub fn create_dir_all(path: &Path) -> Result<()> {
        request(&["mkdir",path.to_str().unwrap()])
    }
    pub fn copy(from: PathBuf, to: PathBuf) -> Result<()> {
        request(&["copy",from.to_str().unwrap(),to.to_str().unwrap()])
    }
    pub fn write(path: PathBuf,data: &str) -> Result<()> {
        request(&["write",path.to_str().unwrap(),data])
    }
}
macro_rules! eprintln {
    ($format:literal) => { HOST.with_borrow_mut(|h| {h.printed.push_str(&format!($format));h.printed.push('\n');}) }
}
mod fixture {
    use super::*;
    include!("xctest.inc");
}
fn main() {
    let device=Simulator{id:"test device".into()};
    for test in ["testResidentKeyboardReturn","testKeyboardReturn","testTypingBurst","Édit range","","nested/suite/","/rooted","/"] {
        let output=if test=="Édit range" {"no matching lines\n"} else {"ignored\r\nx UIKIT FIELD A\r\nUIKIT FIELD B\nUIKIT FIELD\nUIKIT FIELD C\r"};
        for fault in 0..=6 {
            HOST.with_borrow_mut(|h| *h=Host{fault,output:output.into(),..Default::default()});
            let result=fixture::run_field_xctest(&device,test);
            HOST.with_borrow(|h| {
                let error=result.err().map(|e| e.parse::<usize>().unwrap()).unwrap_or(0);
                println!("{}",json!(["xctest",root(),build::product_directory("field-burst"),device.id,
                    test,output,fault,h.requests,h.printed,error]));
            });
        }
    }
}
