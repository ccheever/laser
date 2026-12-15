// Additional observations on the real export. Keep going past failing assertions
// in the stock suite by asking the API for each answer independently.
use exact_governs::{answer, checks::Workspace, copied, record::Record};
use std::path::Path;
fn main() {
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
        env!("LANE_ROOT"),
        "/rust/cli/governs/tests/record.rs"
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
