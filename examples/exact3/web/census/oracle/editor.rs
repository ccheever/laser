// Additional probe only. The original package targets are enumerated separately.
use exact_static_web::{check_session,check_source};
use std::io::Write;

#[test]
fn compare_editor() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let entry = root.join("apps/web-fixture/feed/app.contract");
    let saved = std::fs::read_to_string(&entry).unwrap();
    let mut session = contract::CompileSession::new();
    let mut out = std::fs::File::create(std::env::var_os("EDITOR_OBSERVATIONS").unwrap()).unwrap();
    for (i,&source) in [
        saved.as_str(),
        "component App:\n  view:\n    text \"edited\"\n",
        "component App:\n  view:\n    text missing\n",
        "component App:\n  view:\n    text \"unterminated",
        "",
        saved.as_str(),
    ].iter().enumerate() {
        session.set_contract_overlay(&entry,source);
        let original = check_source(&entry,source);
        let reused = check_session(&entry,&mut session);
        for (kind,diagnostics) in [("fresh",original),("reused",reused)] {
            writeln!(out,"{i}\t{kind}\t{diagnostics:?}").unwrap();
        }
    }
}
