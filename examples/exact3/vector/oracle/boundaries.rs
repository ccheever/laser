include!("output.rs");
use serde_json::Value;
use std::{collections::BTreeMap, path::Path};
fn num(a: &mut Vec<u8>, n: usize) {
    a.extend(u32::try_from(n).unwrap().to_le_bytes())
}
fn string(a: &mut Vec<u8>, s: &str) {
    num(a, s.len());
    a.extend(s.as_bytes())
}
fn items(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or_default()
}
fn text(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
fn graph(meta: &Value, root: Option<&str>, ok: bool) {
    let packages = items(&meta["packages"]);
    let mut names = BTreeMap::new();
    let mut deps = BTreeMap::new();
    let mut members = std::collections::BTreeSet::new();
    for p in packages {
        names.insert(text(&p["id"]), text(&p["name"]));
    }
    for node in items(&meta["resolve"]["nodes"]) {
        deps.insert(text(&node["id"]), items(&node["deps"]));
    }
    for m in items(&meta["workspace_members"]) {
        members.insert(text(m));
    }
    let ids: BTreeMap<_, _> = names.keys().enumerate().map(|(i, &key)| (key, i)).collect();
    let mut a = vec![];
    num(&mut a, names.len());
    num(
        &mut a,
        match root {
            Some(name) => ids[names.iter().find(|(_, v)| **v == name).unwrap().0],
            None => names.len(),
        },
    );
    for (id, name) in names {
        string(&mut a, name);
        a.push(members.contains(id) as u8);
        let d = deps.get(id).copied().unwrap_or_default();
        num(&mut a, d.len());
        for edge in d {
            num(&mut a, ids[text(&edge["pkg"])]);
            a.push(
                items(&edge["dep_kinds"])
                    .iter()
                    .any(|k| k["kind"].is_null()) as u8,
            );
        }
    }
    emit("graph", &a, &[ok as u8]);
}
fn edges(meta: &Value, mode: u8, gpu: &str, ok: bool) {
    let mut a = vec![mode];
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_str()
        .unwrap();
    let field = |a: &mut Vec<u8>, s: &str| string(a, &s.replace(root, "/workspace"));
    field(&mut a, gpu);
    for p in items(&meta["packages"]) {
        for d in items(&p["dependencies"]) {
            field(&mut a, text(&p["name"]));
            field(&mut a, text(&d["name"]));
            field(&mut a, text(&d["path"]));
            a.push(d["kind"].is_null() as u8)
        }
    }
    emit("edges", &a, &[ok as u8]);
}
fn game(rc: &Value) {
    let d = items(&rc["dependencies"]);
    edges(
        &serde_json::json!({"packages":[rc]}),
        2,
        "",
        !d.iter().any(|e| e["name"] == "naga" && e["kind"].is_null()),
    );
}
fn file(root: &Path, path: &str, kind: &str) -> bool {
    let p = root.join(path);
    let v = if kind == "exists" {
        p.exists()
    } else {
        p.is_file()
    };
    let mut a = vec![v as u8];
    a.extend(path.as_bytes());
    emit("retirement", &a, &[1]);
    v
}
mod convergence {
    include!(concat!(env!("TMPDIR"), "/vector/convergence.rs"));
    fn check_gpu_leaf(m: &serde_json::Value, p: &str) -> Result<(), String> {
        let r = oracle_gpu_leaf(m, p);
        crate::edges(m, 0, p, r.is_ok());
        r
    }
    fn check_root_isolation(m: &serde_json::Value) -> Result<(), String> {
        let r = oracle_root_isolation(m);
        crate::edges(m, 1, "", r.is_ok());
        r
    }
    fn check_root_painter_allowlist(m: &serde_json::Value) -> Result<(), String> {
        let r = oracle_root_painter_allowlist(m);
        crate::graph(m, None, r.is_ok());
        r
    }
    pub fn run() {
        llp_1221_workspace_boundaries_and_retirements_hold();
        seeded_boundary_violations_are_refused()
    }
}
mod kernel {
    include!(concat!(env!("TMPDIR"), "/vector/kernel.rs"));
    fn check_no_forbidden(names: &BTreeSet<String>) -> Result<(), String> {
        let mut a = vec![];
        for name in names {
            crate::string(&mut a, name)
        }
        let r = oracle_forbidden(names);
        crate::emit("forbidden", &a, &[r.is_ok() as u8]);
        r
    }
    pub fn run() {
        exact_vector_and_svg_parse_link_zero_kernel_or_layout();
        seeded_exact_kernel_dependency_is_refused()
    }
}
fn main() {
    convergence::run();
    kernel::run();
}
