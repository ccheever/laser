// Execute the same deterministic child through the original and linked APIs.
#![allow(dead_code)]
use std::{io::Write,path::{Path,PathBuf},process::Command};
#[derive(Debug, PartialEq)]
enum Failure { Environment(String), Internal(String) }
impl Failure { fn environment(message:String)->Self { Self::Environment(message) } }
type Result<T> = std::result::Result<T,Failure>;
#[path="adapter/bridge.rs"] mod ci;
mod original {
    use super::*;
    include!(concat!(env!("RUST_TREE"),"/apple/tool/src/build/catalogue_recipe.rs"));
}
mod linked {
    use super::*;
    include!("adapter/recipe.rs");
}
fn main() {
    if let Some(value)=std::env::args().nth(1) {
        let seed=value.parse::<u32>().unwrap();
        let bytes=(0..seed*9).map(|i| (i*31+seed) as u8).collect::<Vec<_>>();
        std::io::stdout().write_all(&bytes).unwrap();
        std::io::stderr().write_all(&[b'E',0xff,b'\n']).unwrap();
        std::process::exit((seed%3) as i32);
    }
    let cwd=std::env::current_dir().unwrap();
    let exe=std::env::current_exe().unwrap();
    for seed in 0..120 {
        let mut args=vec![seed.to_string(),String::new(),"é spaced".repeat(seed%11)];
        if seed%13==0 {args.push("bad\0arg".into());}
        let program=if seed%7==0 {cwd.join("missing-ci-child")} else {exe.clone()};
        let run=|| Command::new(&program);
        let label=program.to_str().unwrap();
        let want=original::run_recipe_command(&cwd,run(),label,&args);
        assert_eq!(want,linked::run_recipe_command(&cwd,run(),label,&args));
    }
    println!("120");
}
