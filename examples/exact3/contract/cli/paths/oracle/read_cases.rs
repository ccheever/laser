// Compare the vendored K Directory and the original Rust Directory
// against the same files. Compare ErrorKind, public text, values and cumulative byte charge.
#![allow(dead_code)]
use std::os::unix::fs::symlink;
use std::{fs, io, path::Path, sync::Arc};
mod cli_fs;
mod policy_reference;
#[path = "abi/read.rs"]
mod read;
mod sources;
#[path = "abi/walk.rs"]
mod walk;
#[path = "abi/workspace_policy.rs"]
mod workspace;
mod workspace_adapter;
extern crate self as cli_k;
use policy_reference as reference;
use read::{cli_policy_limits, cli_workspace_read};
use walk::cli_walk_contract_dir;
use workspace::{cli_policy_path, cli_workspace_policy_scrub_message};
use workspace_adapter as adapter;

fn observed<T>(result: io::Result<T>) -> Result<T, (io::ErrorKind, String)> {
    result.map_err(|e| (e.kind(), e.to_string()))
}
fn main() {
    if let Some(entry) = std::env::args().nth(1) {
        if entry == "control" {
            for name in include_str!("entries.txt").lines() {
                probe(name);
            }
        } else {
            probe(&entry);
        }
        return;
    }
    let root = Path::new("workspace");
    if root.exists() {
        fs::remove_dir_all(root).unwrap();
    }
    fs::create_dir_all(root.join("a/b/c")).unwrap();
    let root = root.canonicalize().unwrap();
    for skip in [".git", "target", "node_modules"] {
        fs::create_dir(root.join(skip)).unwrap();
        fs::write(root.join(skip).join("hidden.contract"), "").unwrap();
    }
    for file in [
        "f",
        "main.contract",
        ".contract",
        "a.contract",
        "a/é.contract",
        "a/b/c/z.contract",
        "a/b/c/a.contract",
        "a/b/c/ignore.txt",
        "a/🙂.contract",
        "a/b/x.contract",
    ] {
        fs::write(root.join(file), "hello").unwrap();
    }
    fs::write(root.join("bad"), b"\xffx").unwrap();
    fs::write(root.join("empty"), b"").unwrap();
    symlink("f", root.join("link")).unwrap();
    symlink("a/b", root.join("dirlink")).unwrap();
    let mut cases = 0;
    for dir in [
        root.clone(),
        root.join("absent"),
        root.join("f"),
        root.join("dirlink"),
    ] {
        assert_eq!(
            observed(contract::WorkspacePolicy::new(&dir, 4, 9).map(|p| p.root().to_owned())),
            observed(adapter::WorkspacePolicy::new(&dir, 4, 9).map(|p| p.root().to_owned()))
        );
        cases += 1;
    }
    for (cap, budget) in [(0, 0), (4, 9), (5, 5), (6, 12), (usize::MAX, usize::MAX)] {
        let p = reference::WorkspacePolicy::new(&root, cap, budget).unwrap();
        let k = adapter::WorkspacePolicy::new(&root, cap, budget).unwrap();
        assert_eq!(p.root(), k.root());
        assert_eq!(p.max_file_bytes(), k.max_file_bytes());
        assert_eq!(p.max_total_read_bytes(), k.max_total_read_bytes());
        for sub in [
            None,
            Some(""),
            Some("."),
            Some("a"),
            Some("a/b"),
            Some(".."),
            Some("dirlink"),
            Some("absent"),
        ] {
            for depth in [0, 1, 2, 3, usize::MAX] {
                for entries in [0, 1, 4, 10, usize::MAX] {
                    for count in [0, 1, 3, 9, usize::MAX] {
                        assert_eq!(
                            observed(p.list_contract_files(sub, count, depth, entries)),
                            observed(k.list_contract_files(sub, count, depth, entries)),
                            "list {sub:?} {count} {depth} {entries}"
                        );
                        cases += 1;
                    }
                }
            }
        }
        for item in [
            "",
            ".",
            "..",
            "f",
            "bad",
            "link",
            "a",
            "a/b",
            "a/b/c/z.contract",
            "dirlink/x.contract",
            "f/x",
            "a/../x",
            "a\\b",
            "virtual/file",
            "a//./é.contract",
            "empty",
            "/outside",
            "missing",
            "a/b/c/.",
            "\0",
        ] {
            let full = root.join(item);
            let name = full.to_str().unwrap();
            for raw in [item, name] {
                assert_eq!(
                    observed(p.resolve_relative_path(raw)),
                    observed(k.resolve_relative_path(raw)),
                    "resolve {raw:?}"
                );
                assert_eq!(p.normalize_path_str(raw), k.normalize_path_str(raw));
                assert_eq!(p.scrub_message(raw), k.scrub_message(raw));
                for requested in [0, 4, 5, 7, usize::MAX] {
                    assert_eq!(
                        observed(p.read_relative_file(raw, requested)),
                        observed(k.read_relative_file(raw, requested)),
                        "relative {raw:?} {requested}"
                    );
                    cases += 1;
                }
            }
            for active in [true, false] {
                let mut a = active.then(|| reference::ActivePolicy::from_policy(&p));
                let mut b = active.then(|| adapter::ActivePolicy::from_policy(&k));
                macro_rules! charge {
                    () => {{
                        assert_eq!(
                            a.as_ref().map(|x| x.total_read_bytes),
                            b.as_ref().map(|x| x.total_read_bytes),
                            "charge {item:?}"
                        );
                        cases += 1;
                    }};
                }
                for pinned in [false, true] {
                    assert_eq!(
                        observed(reference::read_bounded_under(
                            a.as_mut(),
                            &root,
                            &full,
                            pinned
                        )),
                        observed(adapter::read_bounded_under(
                            b.as_mut(),
                            &root,
                            &full,
                            pinned
                        )),
                        "under {full:?} {pinned} {active}"
                    );
                    charge!();
                }
                macro_rules! read_static {
                    ($m:ident,$v:expr,$max:expr) => {{
                        use $m::StaticDataReadError::*;
                        $m::read_static_data_bytes($v, &root, &full, $max).map_err(|e| match e {
                            OutsidePolicyRoot => "outside".to_owned(),
                            TooLarge { limit } => format!("limit {limit}"),
                            Io(e) => format!("io {:?} {e}", e.kind()),
                        })
                    }};
                }
                for max in [0, 2, 5, usize::MAX] {
                    assert_eq!(
                        read_static!(reference, a.as_mut(), max),
                        read_static!(adapter, b.as_mut(), max),
                        "static {item:?} {active}"
                    );
                    charge!();
                }
                assert_eq!(
                    observed(reference::read_app_bytes(a.as_mut(), &root, &full)),
                    observed(adapter::read_app_bytes(b.as_mut(), &root, &full)),
                    "app {item:?}"
                );
                charge!();
                assert_eq!(
                    reference::read_for_diagnostics(a.as_mut(), &full),
                    adapter::read_for_diagnostics(b.as_mut(), &full)
                );
                charge!();
                for data in [
                    None,
                    Some(Arc::<str>::from("")),
                    Some("é".into()),
                    Some("long long capture".into()),
                ] {
                    assert_eq!(
                        reference::diagnostic_source(a.as_mut(), &full, data.as_ref()),
                        adapter::diagnostic_source(b.as_mut(), &full, data.as_ref())
                    );
                    charge!();
                }
            }
        }
    }
    fs::remove_dir_all(root).unwrap();
    println!("workspace comparisons {cases}");
}

mod policy_fault;
fn skip(name: &str) -> bool {
    std::env::args().nth(1).as_deref() == Some(name)
}
fn probe(entry: &str) {
    use policy_fault as f;
    use policy_reference as r;
    let root = Path::new("probe_root");
    fs::create_dir_all(root).unwrap();
    let root = root.canonicalize().unwrap();
    let path = root.join("probe.contract");
    fs::write(&path, "probe").unwrap();
    let a = r::WorkspacePolicy::new(&root, 11, 53).unwrap();
    let b = f::WorkspacePolicy::new(&root, 11, 53);
    let ok = if let Ok(b) = b {
        let captured = Some(Arc::<str>::from("captured"));
        let shown = path.to_str().unwrap();
        match entry {
            "new" => true,
            "skip_policy_call" | "replace_policy_answer" => {
                a.max_file_bytes() == b.max_file_bytes() && a.max_total_read_bytes() == b.max_total_read_bytes()
            }
            "root" => a.root() == b.root(),
            "max_file_bytes" => a.max_file_bytes() == b.max_file_bytes(),
            "max_total_read_bytes" => a.max_total_read_bytes() == b.max_total_read_bytes(),
            "from_policy" => {
                r::ActivePolicy::from_policy(&a).root == f::ActivePolicy::from_policy(&b).root
            }
            "resolve_relative_path" => {
                observed(a.resolve_relative_path(shown)) == observed(b.resolve_relative_path(shown))
            }
            "read_relative_file" => {
                observed(a.read_relative_file(shown, 6)) == observed(b.read_relative_file(shown, 6))
            }
            "list_contract_files" | "skip_walk_call" | "replace_walk_answer" => {
                observed(a.list_contract_files(None, 5, 1, 7))
                    == observed(b.list_contract_files(None, 5, 1, 7))
            }
            "normalize_path_str" => a.normalize_path_str(shown) == b.normalize_path_str(shown),
            "scrub_message" => a.scrub_message(shown) == b.scrub_message(shown),
            "read_static_data_bytes" => {
                r::read_static_data_bytes(None, &root, &path, 9).ok()
                    == f::read_static_data_bytes(None, &root, &path, 9).ok()
            }
            "read_app_bytes" => {
                observed(r::read_app_bytes(None, &root, &path))
                    == observed(f::read_app_bytes(None, &root, &path))
            }
            "read_bounded_under" => {
                observed(r::read_bounded_under(None, &root, &path, false))
                    == observed(f::read_bounded_under(None, &root, &path, false))
            }
            "read_for_diagnostics" => {
                r::read_for_diagnostics(None, &path) == f::read_for_diagnostics(None, &path)
            }
            "diagnostic_source" | "skip_diagnostic_call" | "replace_diagnostic_answer" => {
                r::diagnostic_source(None, &path, captured.as_ref())
                    == f::diagnostic_source(None, &path, captured.as_ref())
            }
            _ => panic!(),
        }
    } else {
        false
    };
    fs::remove_dir_all(root).unwrap();
    if !ok {
        println!("mismatch {entry}");
        std::process::exit(7)
    }
}
