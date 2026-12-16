#![allow(dead_code)]
use std::collections::BTreeMap;
use std::sync::Barrier;
type Result<T> = std::result::Result<T, Failure>;
#[derive(Debug, PartialEq)]
struct Failure(String);
impl Failure {
    fn environment(s: impl Into<String>) -> Self { Self(s.into()) }
}
fn tool_command(program: &str) -> std::process::Command { std::process::Command::new(program) }
struct Entry { id: usize, directory: Option<String> }
impl From<&str> for Failure {
    fn from(s:&str)->Self {Self(if s=="archive recipe lacks its directory" {"missing"} else {s}.into())}
}
fn entry_words(entry:&Entry)->std::borrow::Cow<'_,[String]>{
    std::borrow::Cow::Owned(entry.directory.as_ref().map(|name|vec!["--target-dir".into(),name.clone()]).unwrap_or_default())
}
impl Entry {
    fn recipe_directory(&self) -> Result<&std::ffi::OsStr> {
        self.directory.as_deref().map(std::ffi::OsStr::new)
            .ok_or_else(|| Failure("missing".into()))
    }
}
mod reference {
    include!(concat!(env!("RUST_TREE"),"/apple/tool/src/build/catalogue_recipe_runner.rs"));
}
#[path="adapter/bridge.rs"] mod ci;
#[path="adapter/runner.rs"] mod linked;

include!("receipts.rs");
include!("runner_bench.rs");
fn main() {
    if let Some(workload)=std::env::args().nth(1) {
        return measure(&workload,&std::env::args().nth(2).unwrap());
    }
    receipts();
    for cores in [0, 1, 36, usize::MAX] {
        for value in ["default", "1", "+1", "-1", "0", "123", "-2147483648", "2147483648", ""] {
            assert_eq!(reference::jobs_for(cores,value), linked::jobs_for(cores,value));
        }
    }
    let mut seed=0x77f8131du32;
    let mut checked=0;
    for i in 0..10000 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let n=(seed%20) as usize;
        let entries:Vec<_>=(0..n).map(|id|Entry {
            id, directory: if id==1 && i%7==0 {None} else {Some(format!("group-{}",id%(1+i%3)))},
        }).collect();
        let jobs=if i%13==0 {0} else if i%3==0 {8} else {1};
        let execute=|e:&Entry,weight|if e.id==i%23 {Err(Failure(format!("at {}",e.id)))} else {Ok((e.id,weight))};
        let expected=reference::run(&entries,jobs,execute);
        assert_eq!(expected,linked::run(&entries,jobs,execute));
        checked+=1;
    }
    // Two different shares identify the workers independently of launch order.
    let entries=[Entry{id:0,directory:Some("a".into())},Entry{id:1,directory:Some("b".into())}];
    for fail in [true,false] {
        let barrier=Barrier::new(2);
        let execute=|_:&Entry,weight:usize|{
            barrier.wait();
            if fail { Err(Failure(weight.to_string())) } else { Ok(weight) }
        };
        assert_eq!(reference::run(&entries,3,execute),linked::run(&entries,3,execute));
        checked+=1;
    }
    println!("{checked}");
}
