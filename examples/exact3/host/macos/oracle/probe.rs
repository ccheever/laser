// Additional Rust comparisons for ABI calls that stock libtest does not
// distinguish from Default. Compile separately. Never count these as
// upstream cases or include their traces in cases.tsv.
#![allow(dead_code, unused_imports)]
use exact_macos::{build, select, MacosAppConfig, MacosAdmissionRefusal};
use exact_apple_tool::{strings, selection};
use exact_plan::Plan;
use exact_schema::{NodeType, PropId};
use std::{collections::BTreeSet, fs, path::{Path, PathBuf}, process::{Command, Stdio}, time::{Duration, Instant}};
use sha2::{Sha256, Digest};
include!("private.rs");
include!("stock_helpers.rs");
include!("probe_stock.rs");
mod adapter {
    pub mod k { include!("probe_abi.rs"); }
    pub fn skipped(name: &str) -> bool {
        let skip = std::env::var("MAC_K_SKIP").as_deref() == Ok(name);
        if skip { eprintln!("bypassed {name}"); }
        skip
    }
    pub fn note(_: &str) {}
    pub fn render(f: impl Fn(&mut [u8]) -> Result<u64, k::LaserError>) -> String {
        let mut bytes = vec![0; f(&mut []).unwrap() as usize];
        assert_eq!(f(&mut bytes).unwrap(), bytes.len() as u64);
        String::from_utf8(bytes).unwrap()
    }
    include!("literal.rs");
    include!("queries.rs");
    include!("order.rs");
}
use adapter::{k, render};
mod candidate {
    use super::*;
    include!("features.rs");
    include!("reserve.rs");
    pub(super) fn add(to: &str, rows: &mut Vec<u8>) -> Result<(), &'static str> {
        reserve(to, rows)
    }
    pub(super) fn features(plan: &Plan) -> [bool; 4] {
        [plan_uses_segments(plan, "tablist", "tab", PropId::AccessibilitySelected),
         plan_uses_window_links(plan), uses_shared_editor(plan),
         plan_uses_prop(plan, PropId::AccessibilitySelected)]
    }
}

#[test]
fn answers() {
    let dir = Path::new(env!("PROBE_MACOS"));
    let config = MacosAppConfig::defaults_for("a.b + c");
    let mut buf = [0; 80];
    let n = k::mac_executable(config.name.as_bytes(), &mut buf).unwrap() as usize;
    assert_eq!(config.executable_name().as_bytes(), &buf[..n]);
    assert_eq!(config.bundle_id, render(|out| k::mac_bundle_id(b"a.b + c", out)));
    let mut invalid = MacosAppConfig::defaults_for("example");
    invalid.name.clear();
    assert_eq!(invalid.validate().is_ok(), k::mac_identity(b"", invalid.bundle_id.as_bytes()).unwrap() == 0);
    let mut bad = MacosAppConfig::defaults_for("example");
    bad.window.width = 0.0;
    let w = &bad.window;
    assert_eq!(bad.validate().is_ok(), k::mac_window(w.width.to_bits(), w.height.to_bits(),
        w.min_width.to_bits(), w.min_height.to_bits()).unwrap() == 0);
    assert_eq!(select::macos_target_triple(), adapter::macos_target_triple());
    let pixels = fs::read_to_string(dir.join("../../apple/image-pipeline/ImagePixels.swift")).unwrap();
    assert_eq!(pixels, render(k::mac_image_pixels));

    let plain = contract::compile("component App:\n  view:\n    text \"Hi\"\n").unwrap();
    assert_eq!(exact_core_plan::has_app_sources(&plain), adapter::has_app_sources(&plain));
    let web = contract::compile("component App:\n  view:\n    iframe \"a.htm\" sandbox=\"\" width=480\n").unwrap();
    let types: Vec<_> = web.nodes.iter().map(|row| row.node_type).collect();
    assert_eq!(reader::selected(&web), k::mac_web_find(&types, NodeType::WebView as u8, 0).unwrap() != 0);
    let temp = tempfile::tempdir().unwrap();
    let mut store = MacosAppConfig::defaults_for("Store");
    store.store = true;
    let refusal = calls::compile(&plain, temp.path(), &store, false, false).unwrap_err();
    assert_eq!(refusal.starts_with("host.macos.store requires store.rs"),
        k::mac_providers(false, false, false, true, false, &[], &[], &mut []).unwrap() == 5);
    let copy = contract::compile("component App:\n  action copy:\n    copyText(\"Hi\")\n  view:\n    button \"Copy\" press=copy\n").unwrap();
    assert_eq!(check_clipboard(&copy, temp.path(), true).is_err(),
        k::mac_clipboard(exact_core_plan::clipboard_writer_required(&copy), true).unwrap() == 1);
    let mut child = Command::new("true");
    assert_eq!(run_disk_image(&mut child, temp.path(), Duration::from_secs(10)).is_ok(),
        k::mac_disk_job(1, 10, 10).unwrap() == 1);

    let mut stock = BTreeMap::new();
    let mut records = Vec::new();
    for value in ["Resources/plan.bin", "Resources/a", "Resources/a", "Resources/a/b"] {
        assert_eq!(reserve(value, &mut stock), candidate::add(value, &mut records));
    }
    let paths: Vec<_> = ["z.swift", "a.swift", "Ä.swift", "a.swift"].iter().map(PathBuf::from).collect();
    // First merge compares z.swift and a.swift. A bypass leaves slot
    // zero selected, which disagrees with the stock PathBuf order.
    let mut pair = paths[..2].to_vec();
    pair.sort();
    let mut cursors = [1, 0, 0, 1, 0];
    k::mac_launch_order(2, b"z.swift", b"a.swift", &mut cursors).unwrap();
    assert_eq!(pair[0], paths[cursors[4] as usize]);
    let mut sorted = paths.clone();
    sorted.sort();
    assert_eq!(sorted, adapter::ordered(paths));

    let tests = dir.join("tests");
    let tabs = fs::read_to_string(tests.join("tabs/selection.rs")).unwrap();
    let tab_source = tabs.split_once("let tabs = r#\"").unwrap().1.split_once("\"#;").unwrap().0;
    let links = fs::read_to_string(tests.join("menus/links/app.contract")).unwrap();
    for text in [tab_source, &links, "component App:\n  view:\n    textarea aria-label=\"Notes\"\n"] {
        let p = contract::compile(text).unwrap();
        let expected = [plan_uses_segments(&p, "tablist", "tab", PropId::AccessibilitySelected),
            plan_uses_window_links(&p), uses_shared_editor(&p), plan_uses_prop(&p, PropId::AccessibilitySelected)];
        assert_eq!(expected, candidate::features(&p));
    }
    let worker = fs::read_to_string(tests.join("worker.rs")).unwrap();
    let case = worker.split_once("fn only_virtualized_local_lists_select_the_worker_without_a_store()").unwrap().1;
    let source = case.split_once("let source = r#\"").unwrap().1.split_once("\"#;").unwrap().0;
    let plan = contract::compile(source).unwrap();
    let mut selected = select::select_for_plan(&plan, &config, true);
    assert_eq!(selected.worker_engine, k::mac_worker(config.worker_engine, true, true, false, true, false).unwrap());
    assert_eq!(selected.worker_font_weights, adapter::worker_font_weights(&plan));
    for piece in ["inputs", "session"] {
        selected.archive_plan.piece = piece.into();
        assert_eq!(stock_piece(&selected), k::mac_input_piece(piece.as_bytes()).unwrap());
    }
}
