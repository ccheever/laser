use cl_mixed as k;
use exact_core_link as r;
use std::{fs, path::Path};
fn main() {
    let root = std::env::var("RUST_TREE").unwrap();
    let root = Path::new(&root);
    let mut n = 0;
    let mut checks = 0;
    let skip = std::env::args().any(|a| a == "--skip");
    let mut hits = std::collections::BTreeMap::new();
    let count = || cl_abi::CALLS.load(std::sync::atomic::Ordering::Relaxed);
    macro_rules! pair {
        ($name:expr,$stock:expr,$mixed:expr) => {{
            let want = $stock;
            let before = count();
            let got = if skip { $stock } else { $mixed };
            assert_eq!(want, got, "{}", $name);
            *hits.entry($name).or_insert(0usize) += count() - before;
            checks += 1;
        }};
    }
    for s in fs::read_to_string(root.join("engine/core-link/tests/colour_roles_admission.rs"))
        .unwrap()
        .lines()
        .filter_map(|s| s.trim().strip_prefix('"')?.strip_suffix(".contract\","))
    {
        let p = &contract::compile_path(&root.join(format!("{s}.contract"))).unwrap();
        macro_rules! compare { ($($f:ident),*)=>{$(pair!(stringify!($f),r::$f(p),k::$f(p));)*}; }
        compare!(
            plan_uses_hrefs,
            plan_uses_images,
            plan_uses_native_tab_bar,
            plan_uses_native_views,
            plan_uses_material,
            plan_uses_scroll_edge,
            plan_uses_android_transforms,
            plan_uses_video,
            plan_uses_vectors,
            plan_uses_paragraphs,
            plan_uses_color_scheme,
            plan_uses_accent_color,
            plan_uses_dialogs,
            plan_uses_element_scroll,
            plan_uses_field_commands,
            plan_uses_window_commands,
            plan_uses_host_commands,
            plan_uses_set_scheme,
            plan_uses_open_window,
            plan_uses_refresh,
            plan_uses_standalone_translate,
            plan_uses_custom_fonts,
            plan_uses_font_typography,
            plan_uses_android_typography,
            plan_uses_select,
            serialize_custom_font_stacks,
            plan_needs_tier2_text,
            plan_tier2_text_promotions,
            plan_uses_press_feedback,
            plan_uses_animations,
            plan_uses_translate,
            plan_uses_gradient,
            plan_uses_box_shadow,
            layout_link,
            emit,
            emit_images,
            emit_images_tier2,
            emit_tier2,
            emit_terminal,
            emit_terminal_module
        );
        macro_rules! native { ($($f:ident),*)=>{$(pair!(stringify!($f),r::$f(p,true,false,true,false),k::$f(p,true,false,true,false));)*}; }
        native!(
            emit_native,
            emit_appkit,
            emit_appkit_development,
            emit_uikit,
            emit_uikit_development
        );
        pair!(
            "emit_native_with_colours",
            r::emit_native_with_colours(p, true, true, false, true, true),
            k::emit_native_with_colours(p, true, true, false, true, true)
        );
        pair!(
            "emit_module_development",
            r::emit_module_development(p, false, true),
            k::emit_module_development(p, false, true)
        );
        let skip_nodes = std::collections::BTreeSet::from([0, 1]);
        pair!(
            "promotions_skipping",
            r::tier2::promotions_skipping(p, Some(&skip_nodes)),
            k::tier2::promotions_skipping(p, Some(&skip_nodes))
        );
        pair!(
            "animation_bindings",
            r::animation_bindings(p).collect::<Vec<_>>(),
            k::animation_bindings(p).collect::<Vec<_>>()
        );
        pair!(
            "press_feedback_bindings",
            r::press_feedback_bindings(p).collect::<Vec<_>>(),
            k::press_feedback_bindings(p).collect::<Vec<_>>()
        );
        pair!(
            "refresh_sites",
            r::refresh_sites(p).collect::<Vec<_>>(),
            k::refresh_sites(p).collect::<Vec<_>>()
        );
        for accounts in [true, false] {
            use exact_core_plan::StyleColumn::Web;
            let view = |d: exact_core_plan::Links, base: exact_core_plan::Links| {
                (
                    d.property_mask,
                    d.theme.is_some(),
                    std::ptr::eq(d.data.unwrap(), base.data.unwrap()),
                )
            };
            pair!(
                "development",
                view(r::development(p, Web, accounts), r::dynamic(Web)),
                view(k::development(p, Web, accounts), k::dynamic(Web))
            );
        }
        n += 1;
    }
    assert!(n > 0);
    let plan=contract::compile("component App:\n  action copy:\n    copyText(\"hi\")\n  view:\n    button \"Copy\" press=copy\n").unwrap();
    let value = serde_json::json!({"grants":["clipboard.write"]});
    for p in [&plan, &exact_plan::Plan::default()] {
        pair!(
            "clipboard_writer",
            r::clipboard_writer(p, &value),
            k::clipboard_writer(p, &value)
        );
        for file in ["app.json", "absent.json", "corrupt.plan", "."] {
            let path = Path::new(file);
            pair!(
                "app_clipboard_writer",
                r::app_clipboard_writer(p, path),
                k::app_clipboard_writer(p, path)
            );
        }
    }
    let mut collections = 0;
    for f in [
        "engine/core-link/tests/fixtures/served_two_key.contract",
        "session/tests/fixtures/served-products/app.contract",
        "engine/origin/tests/fixtures/mapped_served.contract",
        "engine/origin/tests/fixtures/paged_served.contract",
        "apple/tool/tests/origin/default-order/app.contract",
        "engine/origin/tests/fixtures/notebook_projected.contract",
        "apps/notebook/app.contract",
        "collection/served.contract",
    ] {
        let path = if f.starts_with("collection/") {
            Path::new(f).to_path_buf()
        } else {
            root.join(f)
        };
        let p = contract::compile_path_collection_mapped(&path)
            .unwrap()
            .plan;
        collections += 1;
        pair!(
            "emit_collection",
            r::emit_collection(&p),
            k::emit_collection(&p)
        );
    }
    assert!(collections > 0);
    let missing: Vec<_> = hits
        .iter()
        .filter(|(_, v)| **v == 0)
        .map(|(k, _)| *k)
        .collect();
    println!(
        "checks={checks} apps={n} collections={collections} entries={} missing={}",
        hits.len(),
        missing.len()
    );
    if !missing.is_empty() {
        println!("K calls missing {missing:?}");
        std::process::exit(42)
    }
}
