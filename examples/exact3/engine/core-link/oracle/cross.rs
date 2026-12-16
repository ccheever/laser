mod plain_font;
#[allow(dead_code)]
mod projection;
use cl_mixed as k;
use exact_core_link as r;
use std::{fs, path::Path};
fn main() {
    let root = std::env::var("RUST_TREE").unwrap();
    let root = Path::new(&root);
    let mut n = 0;
    let mut checks = 0;
    let skip = std::env::args().any(|a| a == "--skip");
    let discard = std::env::args().any(|a| a == "--discard");
    let discard_svg = std::env::args().any(|a| a == "--discard-svg");
    let discard_tab = std::env::args().any(|a| a == "--discard-tab");
    let mut tabs = 0;
    let mut tab = false;
    let mut early = 0;
    let mut challenges = 0;
    let mut tier_checks = 0;
    let mut branches = [[0; 2]; 2];
    let mut hits = std::collections::BTreeMap::new();
    // Each discarded entry has its own outcome. Share the unmodified
    // observations across controls so other entries keep their real results.
    let mut consumed = std::collections::BTreeMap::new();
    macro_rules! pair {
        ($name:expr,$stock:expr,$mixed:expr) => {{
            let abi = reply($name);
            let want = $stock;
            let got = if skip { $stock } else { $mixed };
            assert_eq!(want, got, "{}", $name);
            let hit = hits.entry($name).or_insert(true);
            if skip {
                *hit = false;
            } else {
                cl_abi::arm(abi);
                let changed = $mixed;
                let matched = cl_abi::finish();
                *consumed.entry($name).or_insert(true) &= matched && changed != want;
                let drop_reply = discard || (discard_tab && tab && $name == "development");
                let observed = if drop_reply { $stock } else { changed };
                if !matched || observed == want {
                    if !drop_reply {
                        eprintln!("unused {} app={} matched={matched}", $name, n);
                    }
                    *hit = false;
                }
                challenges += 1;
            }
            checks += 1;
        }};
    }
    use exact_core_layout::math::MathOp;
    use exact_kernel_style::{
        style::ViewportUnit, Dimension as D, StyleId, StyleProps, StyleValue,
    };
    let empty = &exact_plan::Plan::default();
    let mut cuts = 0;
    for len in [1, 40, 200] {
        let p = plain_font::plan(len);
        pair!(
            "serialize_custom_font_stacks",
            r::serialize_custom_font_stacks(&p),
            k::serialize_custom_font_stacks(&p)
        );
        if !skip {
            let q = projection::font_rows(&p);
            let want = r::serialize_custom_font_stacks(&p).unwrap();
            assert_eq!(want.len(), 32 + len);
            let mut dst = vec![0; want.len()];
            for cut in 0..want.len() {
                assert_eq!(
                    cl_abi::ffi::cl_serialize_custom_font_stacks(&q.a, &q.text, &mut dst[..cut])
                        .unwrap(),
                    u32::MAX,
                    "family={len} loan={cut}"
                );
                cuts += 1;
            }
            assert_eq!(
                cl_abi::ffi::cl_serialize_custom_font_stacks(&q.a, &q.text, &mut dst).unwrap()
                    as usize,
                want.len()
            );
            assert_eq!(dst, want);
        }
    }
    println!("font_cuts={cuts}");
    pair!(
        "border_roles",
        probes::border_test(&[0]),
        k::border_test(&[0])
    );
    pair!(
        "easing",
        probes::ease_test(5, [0; 4]),
        k::ease_test(5, [0; 4])
    );
    pair!(
        "padding_step",
        probes::padding_test(6, &[2, 1, 0, 0, 0, 40], false),
        k::padding_test(6, &[2, 1, 0, 0, 0, 40], false)
    );
    pair!(
        "fetch_link",
        probes::fetch_test(false, true, true, &[2, 10, 2]),
        k::fetch_test(false, true, true, &[2, 10, 2])
    );
    let mut patch = StyleProps::default();
    patch
        .set_dynamic(StyleId::Width, &StyleValue::Percent(12.5))
        .unwrap();
    pair!(
        "box_lower",
        probes::probe_lower(1, StyleId::Width, &patch, "12.5%"),
        k::probe_lower(1, StyleId::Width, &patch, "12.5%")
    );
    for v in [f32::MAX, f32::INFINITY, f32::MIN, f32::NEG_INFINITY] {
        patch.relative.put(
            StyleId::Width,
            Some((exact_kernel_style::style::relative::Unit::Em, v)),
        );
        pair!(
            "box_lower",
            probes::probe_lower(1, StyleId::Width, &patch, ""),
            k::probe_lower(1, StyleId::Width, &patch, "")
        );
    }
    for id in [1, 64, u16::MAX] {
        pair!(
            "box_supports",
            probes::box_supports(id),
            k::box_supports(id)
        );
    }
    pair!(
        "grid_start",
        probes::configured(empty),
        k::configured(empty)
    );
    let grid =
        contract::compile("component App\n  view\n    view grid-template-columns=\"1fr 1fr\"\n")
            .unwrap();
    assert!(probes::installed(&grid).unwrap_err().contains("Fr("));
    pair!(
        "grid_install",
        probes::installed(&grid),
        k::installed(&grid)
    );
    pair!(
        "tracks",
        probes::tracks("1fr").map(|v| v.len()),
        k::tracks("1fr").map(|v| v.len())
    );
    pair!(
        "grid_placement",
        probes::placement("1 / 2"),
        k::placement("1 / 2")
    );
    pair!("returns", probes::returns(&[40], 0), k::returns(&[40], 0));
    pair!("blur", probes::blur(&[Some(3.)]), k::blur(&[Some(3.)]));
    pair!(
        "format_op",
        probes::format_op(MathOp::Auto),
        k::format_op(MathOp::Auto)
    );
    pair!("reads_env", probes::reads_env(&[]), k::reads_env(&[]));
    pair!("combine", probes::combine(0, 1, 0).0, k::combine(0, 1, 0).0);
    pair!(
        "body_links",
        probes::bodies(empty, false, false),
        k::bodies(empty, false, false)
    );
    pair!("clip", probes::clip(empty), k::clip(empty));
    for (name, d) in [
        ("dimension_store", D::Points(15.)),
        ("lower_dimension", D::Points(15.)),
        ("eval_font_ops", D::Points(15.)),
        ("axis", D::Viewport(ViewportUnit::ALL[0], 50.)),
    ] {
        let i = probes::intern_dimension(d.clone());
        let j = k::intern_dimension(d);
        pair!(
            name,
            probes::resolve_font(i).map(|r| r.points),
            k::resolve_font(j).map(|r| r.points)
        );
    }
    for s in fs::read_to_string(root.join("engine/core-link/tests/colour_roles_admission.rs"))
        .unwrap()
        .lines()
        .filter_map(|s| s.trim().strip_prefix('"')?.strip_suffix(".contract\","))
        .chain(["<tabs>"])
    {
        let p = &if s == "<tabs>" {
            contract::compile("routes nav\n  tab home \"/\"\n  tab cart \"/cart\"\n  notfound\ncomponent App\n  view\n    main\n      text top(nav).url\n").unwrap()
        } else {
            contract::compile_path(&root.join(format!("{s}.contract"))).unwrap()
        };
        tab = p.routes.iter().any(|route| route.tab);
        if s == "<tabs>" {
            assert!(tab);
        }
        tabs += usize::from(tab);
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
            emit_terminal
        );
        if probes::early_roles(p) {
            // Stock admission can return before the partial border reduction.
            if !skip {
                cl_abi::arm("border_roles");
                assert_eq!(r::plan_uses_colour_roles(p), k::plan_uses_colour_roles(p));
                assert!(!cl_abi::finish(), "unexpected border reduction on {s}");
            }
            early += 1;
        } else {
            pair!(
                "plan_uses_colour_roles",
                r::plan_uses_colour_roles(p),
                k::plan_uses_colour_roles(p)
            );
        }
        if r::emit_terminal_module(p).is_err() {
            // Rejection happens after the profile but before writing a module.
            pair!(
                "terminal_refusal",
                r::emit_terminal_module(p),
                k::emit_terminal_module(p)
            );
        } else {
            pair!(
                "emit_terminal_module",
                r::emit_terminal_module(p),
                k::emit_terminal_module(p)
            );
        }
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
        use std::collections::BTreeSet;
        let svg = p
            .nodes
            .iter()
            .any(|node| node.node_type == exact_kernel_style::generated::NodeType::Svg as u8);
        // A single ignored reply fails its entry permanently, even after an
        // earlier success or when later plans take a different branch.
        macro_rules! tier_pair {
            ($name:literal, $stock:expr, $mixed:expr) => {{
                let want = $stock;
                let got = if skip { $stock } else { $mixed };
                assert_eq!(want, got, "{} {s}", $name);
                let hit = hits.entry($name).or_insert(true);
                if skip {
                    *hit = false;
                } else {
                    cl_abi::arm($name);
                    let changed = $mixed;
                    let matched = cl_abi::finish();
                    *consumed.entry($name).or_insert(true) &= matched && changed != want;
                    let drop_reply =
                        discard || (discard_svg && svg && $name == "plan_tier2_text_promotions");
                    let observed = if drop_reply { $stock } else { changed };
                    *hit &= matched && observed != want;
                    tier_checks += 1;
                }
                checks += 1;
                want
            }};
        }
        tier_pair!(
            "plan_needs_tier2_text",
            r::plan_needs_tier2_text(p),
            k::plan_needs_tier2_text(p)
        );
        let sites = tier_pair!(
            "plan_tier2_text_promotions",
            r::plan_tier2_text_promotions(p),
            k::plan_tier2_text_promotions(p)
        );
        if !sites.is_empty() {
            pair!(
                "dictionary",
                r::plan_tier2_text_promotions(p),
                k::plan_tier2_text_promotions(p)
            );
        }
        branches[svg as usize][usize::from(!sites.is_empty())] += 1;
        let all = (0..p.nodes.len() as u32).collect::<BTreeSet<_>>();
        for excluded in [
            None,
            Some(&BTreeSet::new()),
            Some(&BTreeSet::from([0, 1])),
            Some(&all),
        ] {
            let answered = tier_pair!(
                "promotions_skipping",
                r::tier2::promotions_skipping(p, excluded),
                k::tier2::promotions_skipping(p, excluded)
            );
            if excluded.is_none() {
                assert_eq!(answered, sites);
            }
            if excluded == Some(&all) {
                assert!(answered.is_empty());
            }
        }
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
        pair!("data", r::emit(p), k::emit(p));
        pair!("masks", r::emit(p), k::emit(p));
        n += 1;
    }
    tab = false;
    assert!(n > 0 && tabs > 0);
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
    assert!(branches[0][0] > 0 && branches[1][1] > 0);
    assert_eq!(tier_checks, if skip { 0 } else { 6 * n });
    println!(
        "tier_challenges={tier_checks} svg_plans={} plain_plans={}",
        branches[1].iter().sum::<i32>(),
        branches[0].iter().sum::<i32>()
    );
    assert_eq!(challenges + tier_checks, if skip { 0 } else { checks });
    println!(
        "early_roles={early} tab_plans={tabs} reply_challenges={}",
        challenges + tier_checks
    );
    let missing: Vec<_> = hits.iter().filter(|(_, v)| !**v).map(|(k, _)| *k).collect();
    println!(
        "checks={checks} apps={n} collections={collections} entries={} missing={}",
        hits.len(),
        missing.len()
    );
    if discard {
        assert_eq!(hits.len(), consumed.len());
        let mut refused = 0;
        for &target in hits.keys() {
            let unused: Vec<_> = consumed
                .iter()
                .filter_map(|(&name, &used)| {
                    let observed = if name == target { hits[name] } else { used };
                    (!observed).then_some(name)
                })
                .collect();
            assert_eq!(unused, [target]);
            refused += 1;
        }
        println!("individual_refusals={refused}");
    }
    if !missing.is_empty() {
        println!("K calls missing {missing:?}");
        std::process::exit(42)
    }
}
fn reply(name: &str) -> &str {
    match name {
        "plan_uses_hrefs"
        | "plan_uses_dialogs"
        | "plan_uses_element_scroll"
        | "plan_uses_field_commands"
        | "plan_uses_window_commands"
        | "plan_uses_host_commands"
        | "plan_uses_set_scheme"
        | "plan_uses_open_window"
        | "clip" => "queries",
        "plan_uses_native_tab_bar" | "plan_uses_standalone_translate" => "nodes",
        "plan_uses_colour_roles" => "border_roles",
        "grid_start" | "grid_install" => "grid_step",
        "plan_uses_material" | "plan_uses_scroll_edge" => "surface",
        "plan_uses_android_transforms" => "android_transforms",
        "plan_uses_refresh" | "refresh_sites" => "refresh",
        "plan_uses_press_feedback" | "press_feedback_bindings" => "press",
        "plan_uses_animations"
        | "animation_bindings"
        | "plan_uses_translate"
        | "plan_uses_gradient"
        | "plan_uses_box_shadow" => "decode_layers",
        "clipboard_writer" => "value_grant",
        "app_clipboard_writer" => "app_manifest",
        "terminal_refusal" | "emit" | "emit_images" | "emit_images_tier2" | "emit_tier2"
        | "emit_terminal" => "emit_profile",
        "emit_terminal_module" => "terminal_module",
        "emit_collection" => "emit_collection",
        name if name.starts_with("emit_") => "target",
        other => other,
    }
}
