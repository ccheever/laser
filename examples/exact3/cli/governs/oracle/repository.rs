// Additional observations on the real export. Keep going past failing assertions
// in the stock suite by asking the API for each answer independently.
use exact_governs::{answer, checks::Workspace, copied, record::Record, tree};
use std::path::Path;
// The public types keep the stock auto traits: this program does not build
// against an adapter whose Record is not Sync (AUDIT.md finding 4).
fn need_sync<T: Send + Sync>() {}
fn need_send<T: Send>() {}
/// A panic's text where Rust panics (an index past the caller's documents).
fn caught<T: std::fmt::Debug>(f: impl FnOnce() -> T) -> String {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(v) => format!("{v:?}"),
        Err(e) => format!("panic {:?}", e.downcast_ref::<String>().map(String::as_str).or(e.downcast_ref::<&str>().copied())),
    }
}
fn main() {
    need_sync::<Record>();
    need_sync::<answer::Answer>();
    need_send::<Workspace>();
    probes();
    let root = Path::new(".");
    let record = Record::read(root).unwrap();
    let workspace = Workspace::read(root).unwrap();
    for doc in &record.documents {
        println!("document {doc:?}");
        for property in &doc.properties {
            if let Some(check) = &property.check {
                println!("property {check:?} {:?}", workspace.resolve(check));
            }
        }
    }
    for p in &record.problems {
        println!("problem {p:?}");
    }
    println!("copies {:?}", copied::read_copies(root));
    let suite = include_str!(concat!(
        env!("RUST_TREE"),
        "/cli/governs/tests/record.rs"
    ));
    for command in suite
        .split('"')
        .filter(|s| s.starts_with("cargo ") || s.starts_with("bun "))
    {
        println!("command {command:?} {:?}", workspace.resolve(command));
    }
    let out = std::process::Command::new("git")
        .args(["ls-files", "-z"])
        .output()
        .unwrap();
    assert!(out.status.success());
    for name in std::str::from_utf8(&out.stdout)
        .unwrap()
        .split_terminator('\0')
    {
        println!("path {name:?} {:?}", answer::governing(&record, name));
    }
}

/// The public interface on inputs the sweep above never gives it (AUDIT.md
/// findings 4, 5 and 7). Each line is compared between stock and adapter.
fn probes() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    std::panic::set_hook(Box::new(|_| {}));
    let root = Path::new(".");
    // Finding 4: an I/O error keeps its kind; queries read the caller's
    // current documents, whatever was parsed.
    for dir in ["cli", "no-such-directory"] {
        let e = Record::read(Path::new(dir)).err();
        println!("probe read {dir} {:?} {:?}", e.as_ref().map(|e| e.kind()), e.map(|e| e.to_string()));
    }
    let path = "cli/governs/src/lib.rs";
    let files = vec![path.to_string()];
    let mut record = Record::read(root).unwrap();
    let first = record.documents.first().map(|d| d.number.clone()).unwrap_or_default();
    println!("probe get {first} {:?}", record.get(&first).map(|d| &d.file));
    if let Some(d) = record.documents.iter_mut().find(|d| d.governs.iter().any(|p| p.contains(path))) {
        d.title = "changed by the caller".into();
        d.stated = "Accepted".into();
    }
    println!("probe governing changed {:?}", answer::governing(&record, path));
    println!("probe decisions changed {}", caught(|| answer::decisions(root, &record, &files)));
    let kept = record.documents.len();
    record.documents.truncate(kept / 2);
    println!("probe governing truncated {:?}", answer::governing(&record, path));
    println!("probe get truncated {}", caught(|| record.get(&first).map(|d| d.file.clone())));
    println!("probe decisions truncated {}", caught(|| answer::decisions(root, &record, &files)));
    println!("probe answer truncated {}", caught(|| answer::answer(root, &record, path)));
    record.documents.clear();
    println!("probe governing cleared {:?}", answer::governing(&record, path));
    println!("probe answer cleared {}", caught(|| answer::answer(root, &record, path)));
    // Finding 5: manifest paths spelled every way Rust's Path reads them.
    let workspace = Workspace::read(root).unwrap();
    for name in ["exact-governs", "exact-cli", "no-such-package", ""] {
        println!("probe package {name:?} {:?}", workspace.package(name));
    }
    for spelling in ["cli/governs/Cargo.toml", "./cli/governs/Cargo.toml", "cli//governs/./Cargo.toml", "cli/governs/", "cli/governs", "./no/Cargo.toml", "no/./x/../Cargo.toml", ".", "/"] {
        let command = format!("cargo test --manifest-path {spelling} -p exact-governs a_filter_selects_as_the_harness_does");
        println!("probe manifest {command:?} {:?}", workspace.resolve_piece(&command));
    }
    // Finding 7: paths that are not UTF-8.
    let odd = OsStr::from_bytes(b"cli/\xff/x");
    println!("probe find_root {:?}", tree::find_root(&root.join(odd)));
    println!("probe relative {:?}", tree::relative(root, &root.join(odd), "y"));
    println!("probe relative up {:?}", tree::relative(root, &root.join(odd), ".."));
    println!("probe relative root {:?}", tree::relative(Path::new(OsStr::from_bytes(b"/\xfe")), Path::new(OsStr::from_bytes(b"/\xfe/a")), "b"));
}
