#![allow(dead_code)]
use std::path::Path;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
#[path = "build/world_audit.rs"]
mod audit;
mod harvest;
use serde_json::{json, Value};
fn frame<I: IntoIterator<Item = impl AsRef<[u8]>>>(items: I) -> Vec<u8> {
    let mut v = vec![];
    for x in items {
        let s = x.as_ref();
        v.extend((s.len() as u32).to_le_bytes());
        v.extend(s);
    }
    v
}
fn emit(op: &str, args: Value, output: Vec<u8>, bad: bool) {
    println!("VECTOR{}", json!([op, args, output, bad]));
}
fn record<T>(op: &str, args: Value, r: &Result<T>, write: impl FnOnce(&T) -> Vec<u8>) {
    emit(
        op,
        args,
        match r {
            Ok(v) => write(v),
            Err(e) => e.to_string().into_bytes(),
        },
        r.is_err(),
    );
}
include!("abi/world.rs");
mod bench;

use std::{collections::BTreeMap, fs, path::PathBuf};
fn root() -> PathBuf {
    PathBuf::from(std::env::var_os("RUST_TREE").unwrap())
}
fn strings(args: &[&str]) -> Vec<String> {
    args.iter().map(|s| s.to_string()).collect()
}
mod swift_hooks {
    pub struct SwiftHooks {
        pub worlds: bool,
        pub canvas: bool,
        pub world_surface: Option<String>,
        pub contact_surfaces: Vec<String>,
    }
}
// Only needed for type checking the original test module here. Cargo
// integration uses the real publication implementation.
mod publication {
    use super::*;
    pub fn worlds(v: &Value) -> Result<BTreeMap<String, String>> {
        Ok(serde_json::from_value(v["worlds"].clone())?)
    }
}
#[path = "apple/tool/src/build/world.rs"]
mod subject;
#[path = "build/world_target.rs"]
mod target;
mod world {
    use super::*;
    // Observe the child request independently of the filesystem, compilers and SDK.
    pub fn build_archive_with_options(
        _root: &Path,
        _app: &Path,
        w: &BTreeMap<String, String>,
        target: &str,
        _out: &Path,
        debug: bool,
        snap: bool,
    ) -> Result<PathBuf> {
        assert!(!w.is_empty());
        assert_eq!(target, "aarch64-apple-darwin");
        Ok(PathBuf::from(format!("{debug}-{snap}")))
    }
}
#[test]
fn harvest_target() {
    let tmp = tempfile::tempdir().unwrap();
    let app = tmp.path();
    for s in [
        "null",
        "{}",
        "{\"worlds\":[]}",
        r#"{"worlds":{"z":"pkg-x","a":"😀","n":true}}"#,
        r#"{"worlds":{"a":"x","\u0061":null,"":""}}"#,
        r#"{"worlds":{"z":false,"z":"last"}}"#,
        r#"{"worlds":{"ok":"p"},"worlds":4}"#,
        r#"{"worlds":{"x":{"k":1},"y":[1,2],"a":"p"}}"#,
        "{\r\n\"worlds\": x}",
        "{\r\"worlds\": x}",
        "{\n\r\"worlds\": x}",
        "{\r\n\"worlds\":{\"arena\":\"p\"}}\r",
        r#"{"worlds":null,"worlds":{"a":"p"}}"#,
        "[0 1]",
        "{true:0}",
        "truX",
        "[null,",
        "[[1]",
        r#""\uDC00""#,
        r#""\uD800\u0020""#,
        r#""\uD800x""#,
        r#""\u123"#,
        "[1,]",
        "{",
        "[1",
        "{\n \"worlds\": }",
        "true xyz",
        "",
    ] {
        fs::write(app.join("app.json"), s).unwrap();
        let r = target::build_target_world_archive(app, "aarch64-apple-darwin", app);
        record("manifest", json!([s]), &r, |x| {
            x.as_ref()
                .map_or_else(Vec::new, |(_, w)| frame(w.iter().flat_map(|(k, v)| [k, v])))
        });
    }
}
mod generated;
