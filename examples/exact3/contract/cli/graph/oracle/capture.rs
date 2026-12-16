use std::{io::Write, path::Path};
fn capture_input(text: &str, manifest: Option<String>) {
    let mut output = std::fs::OpenOptions::new()
        .append(true)
        .open(std::env::var_os("GRAPH_CAPTURE").unwrap())
        .unwrap();
    let row = (
        std::thread::current().name().unwrap().to_owned(),
        text,
        manifest,
        contract::plan_digest(text.as_bytes()),
    );
    writeln!(output, "{}", serde_json::to_string(&row).unwrap()).unwrap();
}

fn capture_app(path: &Path) {
    capture_input(
        &std::fs::read_to_string(path.join("app.contract")).unwrap(),
        Some(std::fs::read_to_string(path.join("app.json")).unwrap()),
    );
}

fn capture_compile(text: &str) -> Result<exact_plan::Plan, contract::CompileError> {
    capture_input(text, None);
    contract::compile(text)
}
