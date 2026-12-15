use cl_mixed as k;
use exact_core_link as r;
use std::{fs, path::Path};
fn main() {
    let root = std::env::var("RUST_TREE").unwrap();
    let root = Path::new(&root);
    let mut n = 0;
    let mut checks = 0;
    for s in fs::read_to_string(root.join("engine/core-link/tests/colour_roles_admission.rs"))
        .unwrap()
        .lines()
        .filter_map(|s| s.trim().strip_prefix('"')?.strip_suffix(".contract\","))
    {
        let p = &contract::compile_path(&root.join(format!("{s}.contract"))).unwrap();
        macro_rules! compare { ($($f:ident),*)=>{$(assert_eq!(r::$f(p),k::$f(p),"{} {}",s,stringify!($f));checks+=1;)*}; }
        compare!(
            plan_uses_hrefs,
            plan_uses_images,
            plan_uses_native_tab_bar,
            plan_uses_native_views,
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
        n += 1;
    }
    assert_eq!((checks, n), (540, 15));
    println!("{checks} results match for {n} apps");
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
        assert_eq!(r::emit_collection(&p), k::emit_collection(&p), "{f}");
    }
    assert_eq!(collections, 8);
    println!("{collections} collections match");
}
