// Exercise the original fixture even if the surrounding browser runner is absent.
#[allow(dead_code)]
#[path = "../tests/support/feed.rs"]
mod feed;
#[path = "../tests/support/repeated.rs"]
mod repeated;
use std::{env, fs, process::Command};
fn main() {
    let temp = tempfile::tempdir().unwrap();
    let app = repeated::app(temp.path());
    let out = temp.path().join("repeated-site");
    let control = temp.path().join("stock");
    let result = exact_static_web::build(&exact_static_web::Build {
        app: app.clone(), out: out.clone(), development: false, fragment: None,
    });
    assert_eq!(result.exit_code, 0, "{:?}", result.findings);
    let frames = repeated::trace(&app);
    assert_eq!(frames.len(), 5);
    let child=Command::new(env::var_os("EXACT_VIEWPORT_CONTROL").unwrap())
        .arg(&app).arg(&control).status().unwrap();
    assert!(child.success());
    let mut bytes = Vec::new();
    for name in ["index.html","404.html"] {
        let got = fs::read(out.join(name)).unwrap();
        assert_eq!(got,fs::read(control.join(name)).unwrap());
        bytes.push(got.len());
    }
    println!("{}",serde_json::json!({"frames":frames,"bytes":bytes}));
}
