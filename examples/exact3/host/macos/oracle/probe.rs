// Additional Rust comparisons for ABI calls that stock libtest does not
// distinguish from Default. Compile separately. Never count these as
// upstream cases or include their traces in cases.tsv.
#![allow(dead_code, unused_imports)]
use exact_macos::{build, select, package, MacosBuildOptions, MacosAppConfig, MacosAdmissionRefusal};
use exact_apple_tool::{strings, selection};
use exact_plan::Plan;
use exact_schema::{NodeType, PropId};
use std::{collections::BTreeSet, fs, path::{Path, PathBuf}, process::{Command, Stdio}, time::{Duration, Instant}};
use sha2::{Sha256, Digest};
use serde::Deserialize;
include!("private.rs");
include!("stock_helpers.rs");
include!("probe_stock.rs");
mod adapter {
    pub mod k { include!("probe_abi.rs"); }
    pub fn discarded(name:&str)->bool {
        let discard=std::env::var("MAC_K_DISCARD").as_deref()==Ok(name);
        if discard {eprintln!("bypassed {name}");}
        discard
    }
    pub fn skipped(name: &str) -> bool {
        let skip = std::env::var("MAC_K_SKIP").as_deref() == Ok(name);
        if skip { eprintln!("bypassed {name}"); }
        skip
    }
    include!("order_check.rs");
    pub fn render(f: impl Fn(&mut [u8]) -> Result<u64, k::LaserError>) -> String {
        let mut bytes = vec![0; f(&mut []).unwrap() as usize];
        assert_eq!(f(&mut bytes).unwrap(), bytes.len() as u64);
        String::from_utf8(bytes).unwrap()
    }
    include!("literal.rs");
    include!("queries.rs");
    include!("order.rs");
    include!("artifact.rs");
}
use adapter::{k, render};
mod candidate {
    use super::*;
    include!("features.rs");
    include!("work.rs");
    pub(super) fn work(path:&Path) -> Result<PathBuf,String> {compiler_work_dir(path)}
    include!("reserve.rs");
    pub(super) fn add(to: &str, rows: &mut Vec<u8>) -> Result<(), &'static str> {
        reserve(to, rows)
    }
    pub(super) fn features(plan: &Plan) -> [bool; 8] {
        let (columns, flags) = node_features(plan);
        [flags & 1 != 0, flags & 2 != 0, flags & 4 != 0, flags & 8 != 0,
         flags & 16 != 0, flags & 32 != 0, flags & 64 != 0,
         plan_uses_prop(&columns, PropId::AccessibilitySelected)]
    }
}

// The missing directory stops stock at canonicalization even for a valid
// request. No test can reach compilation, signing or publication.
#[test]
fn artifact_options() {
    let temp=tempfile::tempdir().unwrap();
    let missing=temp.path().join("absent");
    let mut count=0;
    let long=" ".repeat(1<<20)+"-";
    for bits in 0..32u32 {
        let flag=|i:u32|bits & (1<<i)!=0;
        for identity in [None,Some(""),Some("\u{a0}-\u{2003}"),Some("--"),Some("Developer"),Some(long.as_str())] {
            for profile in [None,Some(""),Some("\u{3000}"),Some("-"),Some(" profile ")] {
                let opts=MacosBuildOptions{release:flag(0),unsigned:flag(1),
                    signing_identity:identity.map(str::to_owned),..Default::default()};
                let artifacts=package::ReleaseOptions{dmg:flag(2),notary_profile:profile,
                    host_pack:flag(3).then_some(missing.as_path()),export_host_pack:flag(4)};
                let expected=match build::build_artifacts(&missing,&opts,&artifacts) {
                    Err(build::BuildError::Tool(e)) if e.starts_with("resolve ")=>Ok(()),
                    Err(build::BuildError::Tool(e))=>Err(e),
                    _=>panic!("stock passed missing directory"),
                };
                assert_eq!(adapter::artifact_gate(&opts,&artifacts),expected,"flags {bits}");
                count+=1;
            }
        }
    }
    assert_eq!(count,960);
    println!("macOS preflight cases {count}");
}

#[test]
fn answers() {
    let options=MacosBuildOptions{release:true,signing_identity:Some("Developer".into()),..Default::default()};
    let release=package::ReleaseOptions{notary_profile:Some("profile"),..Default::default()};
    assert_eq!(k::mac_artifact_word(0,b"Developer").unwrap(),2);
    let mut bytes=[0;96];
    assert_eq!(k::mac_artifact_check(&[0,0,0,0,5,6,0],true,false,false,false,true,2,2,&mut bytes).unwrap(),1);
    assert_eq!(adapter::artifact_gate(&options,&release).is_ok(),cfg!(target_os="macos"));
    let mut config=MacosAppConfig::defaults_for("sample");
    config.workspace=Some(exact_macos::WorkspaceConfig {
        panes:vec!["single".to_owned()],dividers:vec![],rows:"rows".into(),
        document_field:"body".into(),document_title:"title".into(),unsaved_indicator:None,
    });
    assert_eq!(config.validate().unwrap_err(),
               render(|dst|k::mac_workspace_error(7,&[],&[],&[],dst)));
    let dir = Path::new(env!("PROBE_MACOS"));
    let temp=tempfile::tempdir().unwrap();
    for i in 0..32 {
        let out=temp.path().join(format!("case-{i}"));
        if i%2==0 {fs::write(&out, b"file").unwrap();}
        assert_eq!(compiler_work_dir(&out), candidate::work(&out));
        let mut hash=[0;75];
        let mut dst=[0;64];
        let min=i.to_string();
        let header=format!("v\0r\0{min}\0arm\0pixels");
        assert_eq!(k::mac_cache_header(b"v",b"r",min.as_bytes(),b"arm",b"pixels",&mut hash,&mut dst).unwrap(),1);
        assert_eq!(k::mac_cache_part(4,&[],&mut hash,&mut dst).unwrap(),2);
        assert_eq!(sha256_hex(header.as_bytes()).as_bytes(),dst);
    }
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
    let mut message=[0;128];
    let code=k::mac_provider_job(false,false,false,true,false,&[],&[],&mut [],&mut message).unwrap();
    assert_eq!(code&255,5);
    assert_eq!(refusal.as_bytes(),&message[..(code>>8) as usize]);
    let copy = contract::compile("component App:\n  action copy:\n    copyText(\"Hi\")\n  view:\n    button \"Copy\" press=copy\n").unwrap();
    assert_eq!(check_clipboard(&copy, temp.path(), true).is_err(),
        k::mac_clipboard(exact_core_plan::clipboard_writer_required(&copy), true).unwrap() == 1);
    for status in ["Invalid","In Progress","Accepted"] {
        for id in [""," ","ticket","α \0"] {
            let response=serde_json::to_vec(&serde_json::json!({"id":id,"status":status})).unwrap();
            let expected=accepted(&response);
            let actual=if k::mac_accepted(id.as_bytes(),status.as_bytes()).unwrap(){Ok(())}
                else{Err(render(|out|k::mac_package_error(1,b"",status.as_bytes(),id.as_bytes(),0,out)))};
            assert_eq!(expected,actual);
        }
    }
    let mut child = Command::new("true");
    assert_eq!(run_disk_image(&mut child, temp.path(), Duration::from_secs(10)).is_ok(),
        k::mac_disk_job(1, 10, 10).unwrap() == 1);

    let mut stock = BTreeMap::new();
    let mut records = Vec::new();
    for value in ["Resources/plan.bin", "Resources/a", "Resources/a", "Resources/a/b"] {
        assert_eq!(reserve(value, &mut stock), candidate::add(value, &mut records));
    }
    adapter::check_order();

    let tests = dir.join("tests");
    let tabs = fs::read_to_string(tests.join("tabs/selection.rs")).unwrap();
    let tab_source = tabs.split_once("let tabs = r#\"").unwrap().1.split_once("\"#;").unwrap().0;
    let links = fs::read_to_string(tests.join("menus/links/app.contract")).unwrap();
    let radios = tab_source.replace("tablist","radiogroup").replace("role=\"tab\"", "role=\"radio\"")
        .replace("aria-selected","aria-checked");
    let custom = radios.replace("role=\"radio\"", "role=\"radio\" appearance=\"none\"");
    for text in [tab_source, &radios, &custom, &links, "component App:\n  view:\n    textarea aria-label=\"Notes\"\n"] {
        let p = contract::compile(text).unwrap();
        let expected = [plan_uses_segments(&p, "tablist", "tab", PropId::AccessibilitySelected),
            plan_uses_segments(&p, "radiogroup", "radio", PropId::AccessibilityChecked),
            plan_uses_window_links(&p), uses_shared_editor(&p), plan_uses_form_controls(&p),
            plan_uses_menu_placement(&p, "dock"), plan_uses_menu_placement(&p, "status"),
            plan_uses_prop(&p, PropId::AccessibilitySelected)];
        assert_eq!(expected, candidate::features(&p));
    }
    let worker = fs::read_to_string(tests.join("worker.rs")).unwrap();
    let case = worker.split_once("fn only_virtualized_local_lists_select_the_worker_without_a_store()").unwrap().1;
    let source = case.split_once("let source = r#\"").unwrap().1.split_once("\"#;").unwrap().0;
    let plan = contract::compile(source).unwrap();
    let mut selected = select::select_for_plan(&plan, &config, true);
    assert_eq!(selected.worker_engine, k::mac_worker(config.worker_engine, true, true, false, true, false).unwrap());
    assert_eq!(selected.worker_font_weights, adapter::worker_font_weights(&plan));
    for bits in 0u32..8192 {
        let flag=|j:u32| bits & (1<<j)!=0;
        let captured=flag(0).then_some(exact_apple_tool::build::CapturedInputs{clock:flag(1),shown:true});
        let expected=stock_archive_piece(captured,flag(2),flag(3),flag(4),flag(5),flag(6),flag(7));
        let catalogue=exact_apple_tool::build::scene_catalogue(flag(8),flag(9),flag(10),flag(11),flag(12));
        let actual=render(|out| k::mac_archive_names(flag(0),flag(1),flag(2),flag(3),flag(4),flag(5),flag(6),
            flag(7),flag(8),flag(9),flag(10),flag(11),flag(12),out));
        assert_eq!(actual,format!("{expected}\0{catalogue}"),"{bits}");
    }
    for bits in 0u32..4096 {
        let flag=|j:u32| bits & (1<<j)!=0;
        let a=&mut selected.archive_plan;
        [a.development,a.host_requires_std,a.images,a.worlds,a.tier2,a.gestures,a.ibex_carrier,
            a.app_modules,a.clipboard_writer]=std::array::from_fn(|i|flag(i as u32));
        a.mac_store=flag(9).then(||"store.rs".into());
        a.catalogue=if flag(10) {"rust-native"} else {"rust"}.into();
        a.piece=if flag(11) {"shown"} else {"session"}.into();
        let flags:[u8;10]=std::array::from_fn(|i|u8::from(flag(i as u32)));
        assert_eq!(a.uses_no_std(),k::mac_no_std(&flags,a.catalogue.as_bytes(),a.piece.as_bytes()).unwrap(),"{bits}");
    }
    for piece in ["inputs", "session"] {
        selected.archive_plan.piece = piece.into();
        assert_eq!(stock_piece(&selected), k::mac_input_piece(piece.as_bytes()).unwrap());
    }
}
