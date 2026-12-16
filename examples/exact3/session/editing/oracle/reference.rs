#![allow(unexpected_cfgs)]
#![allow(dead_code)]
use exact_session::{api,authored,edit::Edit};
use exact_session_host::lease::{Holder, Registry};
use serde_json::json;
use std::{fs, os::unix::fs::PermissionsExt};
#[cfg(adapted)]
mod overlay;
#[cfg(adapted)]
mod ses_bindings;
#[path = "../src/edit_stage.rs"]
mod stock;
#[cfg(adapted)]
use overlay as writer;
#[cfg(not(adapted))]
use stock as writer;
use writer::WriteError;

fn trace(case: &str, before: &str, after: &str) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("app.contract");
    let temp = path.with_added_extension("edit");
    let bytes = |p: &std::path::Path| fs::read(p).ok();
    match case {
        "missing" => (),
        "directory" => fs::create_dir(&path).unwrap(),
        "symlink" => std::os::unix::fs::symlink("missing", &path).unwrap(),
        "invalid" => {
            fs::write(&path, [0xff]).unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
        }
        _ => {
            fs::write(&path, before).unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
        }
    }
    let holder = Holder::current("writer", dir.path()).unwrap();
    let registry = Registry::machine().unwrap();
    let mut lease = None;
    if matches!(case, "held" | "reclaimed") {
        let resource = format!("edit:{}", path.canonicalize().unwrap().display());
        let mut other = holder.clone();
        other.session = "first-writer".into();
        if case == "reclaimed" {
            other.process.push_str("-old");
        }
        lease = Some(registry.claim(&resource, other, None).unwrap());
        fs::write(&temp, "first candidate").unwrap();
    }
    if case == "cannot_unlink" {
        fs::create_dir(&temp).unwrap();
    }
    let initial = bytes(&path);
    let initial_temp = bytes(&temp);
    let staged = writer::stage_text_for(&path, before, after, holder);
    let staged_bytes = bytes(&temp);
    let ready = staged.is_ok();
    let mut commit_bytes = None;
    let result = staged.and_then(|candidate| {
        if case == "drop" {
            drop(candidate);
            return Ok(());
        }
        match case {
            "moved" => fs::write(&path, "BEFORE").unwrap(),
            "vanished" => fs::remove_file(&path).unwrap(),
            "rename" => fs::remove_file(&temp).unwrap(),
            _ => (),
        }
        commit_bytes = bytes(&path);
        candidate.commit()
    });
    let (tag, error) = match result {
        Ok(()) => (0, String::new()),
        Err(WriteError::Moved(s)) => (1, s),
        Err(WriteError::Failed(s)) => (2, s),
    };
    let err = error
        .replace(
            dir.path().canonicalize().unwrap().to_str().unwrap(),
            "<app>",
        )
        .replace(dir.path().to_str().unwrap(), "<app>")
        .replace(&format!("pid {}", std::process::id()), "pid <pid>");
    let mode = fs::metadata(&path)
        .ok()
        .filter(|m| m.is_file())
        .map(|m| m.permissions().mode() & 0o777);
    println!(
        "{}",
        json!([
            "stage",
            case,
            before,
            after,
            initial,
            initial_temp,
            ready,
            staged_bytes,
            commit_bytes,
            tag,
            err,
            bytes(&path),
            bytes(&temp),
            mode,
            registry.list().unwrap().len()
        ])
    );
    drop(lease);
}

#[cfg(adapted)]
mod generate;
mod choice;
mod component;
mod compiler;
#[path = "../src/authored.rs"]
mod site_sources;
include!("site_digest.rs");
mod notice_cases;
mod ranges;
mod proofs;
mod publication;
fn main() {
    if std::env::args().nth(1).as_deref()==Some("timing"){return component::timing_probes();}
    #[cfg(adapted)]
    if std::env::args().nth(1).as_deref() == Some("generate") {
        return ranges::generated();
    }
    // Observe the implicit holder as well as the explicit-holder traces.
    {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("auto.contract");
        fs::write(&path, "old").unwrap();
        let stage = writer::stage_text(&path, "old", "new").unwrap();
        let registry = Registry::machine().unwrap();
        let lease = registry.list().unwrap().pop().unwrap();
        assert_eq!(
            lease.holder.session,
            format!("writer-{}", std::process::id())
        );
        assert_eq!(
            lease.resource,
            format!("edit:{}", path.canonicalize().unwrap().display())
        );
        assert_eq!(fs::read(path.with_added_extension("edit")).unwrap(), b"new");
        drop(stage);
        assert!(registry.list().unwrap().is_empty());
        assert!(!path.with_added_extension("edit").exists());
    }
    component::cases();
    choice::cases();
    compiler::cases();
    notice_cases::cases();
    ranges::cases();
    proofs::cases();
    publication::cases();
    let tests = include_str!("../src/edit_tests.rs");
    assert!(tests.contains("stage_text(&path, \"before\", \"second candidate\")"));
    for case in [
        "success",
        "drop",
        "held",
        "reclaimed",
        "missing",
        "directory",
        "symlink",
        "invalid",
        "moved",
        "vanished",
        "rename",
        "cannot_unlink",
    ] {
        trace(case, "before", "second candidate");
    }
    trace("success", "", "");
    trace("success", "a\0é", "猫\r\n");
}
