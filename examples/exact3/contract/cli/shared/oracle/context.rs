use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::{fs, io};

#[derive(Default)]
struct CompileCx {
    contract_overlays: BTreeMap<PathBuf, Arc<str>>,
    design_overlay: Option<(PathBuf, Arc<str>)>,
    verification_entry: Option<PathBuf>,
}

include!("context_methods.rs");

fn value(found: Option<String>) -> u32 {
    found.map_or(u32::MAX, |v| v.parse().unwrap())
}

fn main() {
    let dir = std::env::current_dir()
        .unwrap()
        .join(format!("cx-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let raw = dir.join("alias.contract");
    let path = dir.join("original.contract");
    let moved = dir.join("other.contract");
    fs::write(&path, "").unwrap();
    fs::write(&moved, "").unwrap();
    std::os::unix::fs::symlink(&path, &raw).unwrap();
    let mut cx = CompileCx::empty();
    let mut trace = vec![value(cx.contract_text(&raw))];
    cx.set_contract_overlay(&raw, "11");
    trace.push(value(cx.held_contract_text(&path)));
    trace.push(value(cx.held_contract_text(&raw)));
    cx.set_contract_overlay(&path, "12");
    trace.push(value(cx.contract_text(&raw)));
    fs::remove_file(&raw).unwrap();
    std::os::unix::fs::symlink(&moved, &raw).unwrap();
    trace.push(value(cx.contract_text(&raw)));
    cx.set_contract_overlay(&raw, "13");
    trace.push(value(cx.contract_text(&raw)));
    trace.push(value(cx.contract_text(&path)));
    cx.verification_entry = Some(raw.clone());
    trace.push(cx.is_verification_edit(&path) as u32);
    trace.push(cx.is_verification_edit(&raw) as u32);
    cx.design_overlay = Some((design_key(&raw), Arc::from("21")));
    trace.push(cx.has_design_overlay(&path) as u32);
    trace.push(value(cx.design_text(&raw)));
    cx.advance_design_text(&moved, "22");
    trace.push(value(cx.design_text(&raw)));
    trace.push(value(cx.design_text(&path)));
    fs::remove_dir_all(&dir).unwrap();
    for (i, id) in trace.iter().enumerate() {
        println!("const CLI_CX_{i}: u32={id}");
    }
}
