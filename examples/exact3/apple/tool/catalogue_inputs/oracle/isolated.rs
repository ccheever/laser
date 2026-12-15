// Compile the exact module independently for a fast development cycle.
#![allow(dead_code)]
use std::collections::BTreeMap;
type Result<T> = std::result::Result<T,Failure>;
#[derive(Debug)]
struct Failure(String);
impl Failure {
    fn environment(s: impl Into<String>) -> Self { Self(s.into()) }
}
struct Entry;
impl Entry {
    fn recipe_directory(&self) -> Result<&std::ffi::OsStr> { unreachable!() }
}
fn tool_command(p:&str) -> std::process::Command {std::process::Command::new(p)}
mod recipe_runner {include!(concat!(env!("RUST_TREE"),"/apple/tool/src/build/catalogue_recipe_runner.rs"));}
include!("jobs.rs");
fn main(){harvest(|c,s,n|println!("{c}\t{s}\t{n}"))}
