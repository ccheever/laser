use laser_core::Json;
use std::{
    path::PathBuf,
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
};

struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let path = std::env::temp_dir().join(format!(
                "laser-cli-review-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match std::fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => (),
                Err(e) => panic!("{e}"),
            }
        }
    }
    fn file(&self, name: &str, text: &str) -> PathBuf {
        let path = self.0.join(name);
        std::fs::write(&path, text).unwrap();
        path
    }
    fn laser(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_laser"))
            .current_dir(&self.0)
            .args(args)
            .output()
            .unwrap()
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn records(output: &Output) -> Vec<Json> {
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(|line| Json::parse(line).unwrap())
        .collect()
}
fn query(output: &Output) -> Json {
    records(output)
        .into_iter()
        .find(|r| text(r, "kind") == "query")
        .unwrap_or_else(|| panic!("{output:?}"))
}
fn text<'a>(r: &'a Json, key: &str) -> &'a str {
    r.get(key).and_then(Json::as_str).unwrap_or("")
}

#[test]
fn function_type_queries_preserve_modes_and_optional_authority() {
    let dir = Temp::new();
    for bound in ["", " uses {}", " uses clock, net"] {
        dir.file(
            "api.lsr",
            &format!("object type Cell = {{ n: i53 }}\nfn inspect(own callback: fn(read Cell, inout Cell, own bytes, Cell) -> i53 ! {{}}{bound}) {{}}\n"),
        );
        let output = dir.laser(&["query", "type", "api.lsr:2:26"]);
        assert!(output.status.success(), "{output:?}");
        assert_eq!(
            text(&query(&output), "type"),
            format!("fn(read Cell, inout Cell, own bytes, Cell) -> i53 ! {{}}{bound}")
        );
    }
}
