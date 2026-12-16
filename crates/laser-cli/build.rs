// @ref LLP 0043#compiler-identity-during-the-port — record the compiler
// checkout at build time, independent of the application being compiled.
use std::{env, path::Path, process::Command};

fn revision() -> Option<String> {
    let manifest = env::var_os("CARGO_MANIFEST_DIR")?;
    let root = Path::new(&manifest)
        .parent()?
        .parent()?
        .canonicalize()
        .ok()?;
    // Archive builds have no revision. Recheck if metadata later appears.
    if !root.join(".git").exists() {
        println!(
            "cargo:rerun-if-changed={}",
            root.join(".git/HEAD").display()
        );
        return None;
    }
    let git = |args: &[&str]| {
        let out = Command::new("git")
            .current_dir(&root)
            .args(args)
            .output()
            .ok()?;
        let text = String::from_utf8(out.stdout).ok()?;
        out.status.success().then(|| text.trim().to_owned())
    };
    if Path::new(&git(&["rev-parse", "--show-toplevel"])?)
        .canonicalize()
        .ok()?
        != root
    {
        return None;
    }
    // A linked worktree owns HEAD but shares its branch with the common
    // Git directory. A packed branch can acquire a loose ref on commit.
    let branch = git(&["symbolic-ref", "-q", "HEAD"]);
    for name in ["HEAD", "packed-refs", "reftable/tables.list"]
        .into_iter()
        .chain(branch.as_deref())
    {
        let path = git(&["rev-parse", "--git-path", name])?;
        let file = root.join(path);
        if file.is_file() {
            println!("cargo:rerun-if-changed={}", file.display());
        } else if Some(name) == branch.as_deref() {
            let parent = file.ancestors().find(|p| p.is_dir())?;
            println!("cargo:rerun-if-changed={}", parent.display());
        }
    }
    let head = git(&["rev-parse", "--verify", "HEAD"])?;
    (matches!(head.len(), 40 | 64) && head.bytes().all(|b| b.is_ascii_hexdigit())).then_some(head)
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let head = revision().unwrap_or_else(|| {
        println!("cargo:rerun-if-env-changed=PATH");
        "unknown".into()
    });
    println!("cargo:rustc-env=LASER_BUILD_REVISION={head}");
}
