// Only the cache fields read by the private collision checks are needed.
use std::collections::{BTreeMap, BTreeSet};
struct Diagnostic(String);
mod diagnostic { pub const INPUT: u32 = 0; }
use diagnostic::INPUT;
fn refusal(_: u32, message: String, _: &str) -> Diagnostic { Diagnostic(message) }
mod assets {
    pub struct Asset { pub published_path: String }
    pub type Cache = std::collections::BTreeMap<String, Asset>;
}
mod output { pub(crate) use crate::folded; }
include!("decisions.rs");

fn hex(data: &str) -> String {
    data.bytes().map(|b| format!("{b:02x}")).collect()
}
fn record(mode: &str, names: Vec<&str>, result: Result<(), Box<Diagnostic>>) {
    let input = names.iter().map(|s|hex(s)).collect::<Vec<_>>().join(",");
    let keys = names.iter().map(|s|hex(&folded(s))).collect::<Vec<_>>().join(",");
    let answer = match result {
        Ok(()) if mode=="agent" => SIDECAR_PATH.to_owned(),
        Ok(()) => String::new(),
        Err(e) => e.0,
    };
    println!("paths {mode} {input} {keys} {}",if answer.is_empty() {"-".into()} else {hex(&answer)});
}
fn main() {
    for paths in [
        vec!["index.html"], vec!["a","A"], vec!["a","A/b","Z","z"],
        vec!["x","X/y","a","a/b"], vec!["é","e\u{301}/index.html"],
        vec!["ß","SS"], vec!["a/b","a/b/c","a"], vec!["","/foo"],
        vec!["A","A/b","A/C"], vec!["abc","ab","ab/","ab//d"],
    ] {
        let names:BTreeSet<_>=paths.into_iter().map(String::from).collect();
        record("publish",names.iter().map(String::as_str).collect(), publish_names(&names));
    }
    for (authored,published,first,second) in [
        ("main","MAIN","main","main/x"), ("é","É.png","E\u{301}/p","é.png"),
        ("src","dist","DIST","src"), ("a","b","ab","b/x"), ("x","x/y","x/y/z","x"),
        ("x","Y","xy","xy/"), ("x","Y","x/Y","y"), ("A","b","b","a/p"),
    ] {
        let assets = BTreeMap::from([(authored.into(),assets::Asset{published_path:published.into()})]);
        let docs = [(String::new(), first.into()),(String::new(),second.into())];
        record("assets",vec![authored,published,first,second],check_document_assets(&docs,&assets));
    }
    let upper=SIDECAR_PATH.to_uppercase();
    for (f,a) in [
        ("x","y"), (SIDECAR_PATH,"y"), ("x",SIDECAR_PATH),
        (&upper[..],SIDECAR_PATH),("index.html",&upper[..]),
        (".well-Known/exact-agent.json","x"),("a/.well-known/exact-agent.json","y"),
    ] {
        let mut files=BTreeMap::from([(f.to_string(),vec![])]);
        let assets=BTreeMap::from([(a.to_string(),())]);
        record("agent",vec![f,a],attach_names(&mut files,&assets,vec![]));
    }
}
