// Standalone publisher. The two builds link this same caller to stock
// exact-static-web and to the isolated overlay, respectively.
use exact_static_web::{build, Build};
use std::{fs, path::PathBuf};
fn main() {
    let base = PathBuf::from(std::env::args_os().nth(1).unwrap());
    let app = base.join("app");
    for development in [false, true] {
        let out = base.join(if development { "dev" } else { "release" });
        let result = build(&Build {
            app: app.clone(),
            out: out.clone(),
            development,
            fragment: None,
        });
        assert!(
            out.exists() && fs::read_dir(&out).unwrap().next().is_some(),
            "{:?}",
            result.findings
        );
    }
}
