use super::*;
use serde_json::json;

#[test]
fn harvest_link() {
    let dir = tempfile::tempdir().unwrap();
    let mut cases = Vec::new();
    for n in 0..8 {
        let (sim, native, account) = (n & 4 != 0, n & 2 != 0, n & 1 != 0);
        let mut args = Vec::new();
        let call = entitle_simulator_native_views(
            &mut args,
            &dir.path().join("Hello.app"),
            "org.exact.native",
            sim,
            native,
            account,
        );
        if cfg!(target_os = "macos") {
            call.unwrap();
        }
        cases.push(json!(["entitle", sim, native, account, !args.is_empty()]));
    }
    for (out, sdk) in [("target path", "/iPhone.sdk"), ("", ""), ("/a=b/🐦/", ".")] {
        let mut args = vec![];
        source_paths(&mut args, Path::new(out), sdk);
        let key = root().display().to_string();
        let normal = |args: Vec<String>| args.join("\0").replace(&key, "/checkout");
        cases.push(json!(["source", out, sdk, normal(args)]));
        let mut args = vec![];
        paths::link_paths(&mut args);
        cases.push(json!(["link", normal(args)]));
    }
    let path = dir.path().join("SDKSettings.json");
    let mut settings: Vec<String> = [
        "[",
        "[]",
        "[ ]",
        "3.125",
        "1e15",
        "1e16",
        "1e17",
        r#"{"Version":3.1}"#,
        r#"{"Version":1e5}"#,
        r#"{"Version":1e20}"#,
        r#"{"Version":1e-30}"#,
        r#"{"Version":-0}"#,
        r#"{"Version":-0.0}"#,
        r#"{"Version":-1.75}"#,
        r#"{"Version":1e-5}"#,
        r#"{"Version":1e-6}"#,
        r#"{"Version":1e-7}"#,
        r#"{"Version":18446744073709551616}"#,
        r#"{"Version":}"#,
        r#"{"Version":"#,
        "[null]",
        "false",
        "42",
        r#"{"Version":{}}"#,
        r#"{"Version":[]}"#,
        r#"{"Version":null}"#,
        r#"{"Version":true}"#,
        r#"{"Version":-1}"#,
        r#"{"b":[,]}"#,
        r#"{"a":}"#,
        r#"{"a" 7}"#,
        r#"{"Version":{"#,
        r#"{"other":{"nested":}}"#,
        "{",
        "{}",
        r#"{"Version":"27.x"}"#,
        r#"{"Version":27}"#,
        r#"{"Version":"27.1","Version":"27.2"}"#,
        r#"{"Vers\u0069on":"27.1","a":[{}]}"#,
        r#"{"Version":"2\u0037.1"}"#,
        r#"["27.1"]"#,
        r#"["27.1",0]"#,
        r#"{"Version":"27.1"}x"#,
        r#"{"b":false,"Version":"27.1","a":{"x":[3.2,null]}}"#,
    ]
    .into_iter()
    .map(String::from)
    .collect();
    for version in [
        "26.5",
        "27.0.2",
        "27.1",
        "27.10.1",
        "28",
        "0",
        "27",
        "+27.+1.x",
        "27.",
        ".1",
        "27..",
        "",
        "-1",
        "4294967295",
        "4294967296",
        "27.4294967296",
        "27.1.bad",
        "27.01",
        "27.0",
        "26.4294967295",
        " 28",
    ] {
        settings.push(json!({"Version":version}).to_string());
    }
    let mut seed = 42u32;
    for _ in 0..30 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        settings.push(json!({"Version":format!("{}.{}.{}",24+seed%7,(seed>>12)%3,seed),"Ignored":[true,seed]}).to_string());
    }
    for data in settings {
        fs::write(&path, &data).unwrap();
        let answer = match paths::fold_sdk_source(dir.path().to_str().unwrap()) {
            Ok(p) => p.strip_prefix(root()).unwrap().display().to_string(),
            Err(Failure::Environment(e)) => e
                .strip_prefix(&format!("{}: ", path.display()))
                .unwrap()
                .to_owned(),
            Err(e) => panic!("{e:?}"),
        };
        cases.push(json!(["fold", data, answer]));
    }
    let data = dir.path().join("data");
    fs::create_dir(&data).unwrap();
    for bodies in [
        ["1", "2", "3", "4", "5"],
        ["", "a\n", "🍏", "\0\u{1f}\t", "\\\""],
    ] {
        for (file, body) in [
            "page-1.json",
            "page-2.json",
            "page-3.json",
            "page-4.json",
            "search.json",
        ]
        .iter()
        .zip(bodies)
        {
            fs::write(data.join(file), body).unwrap();
        }
        cases.push(json!([
            "fixtures",
            bodies,
            paths::list_fixtures(dir.path()).unwrap()
        ]));
    }
    for (sim, platform) in [(true, "simulator"), (false, "device")] {
        let home = PathBuf::from(std::env::var_os("EXACT_HOURLY_PRODUCTS").unwrap())
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .to_owned();
        let private = home.join(format!("prebuilt-apple-{platform}"));
        fs::create_dir_all(&private).unwrap();
        fs::write(private.join("stamp"), "private").unwrap();
        for (directory, piece) in [
            ("rust", "session"),
            ("/absolute", "shown"),
            ("", ""),
            ("d/", "inputs"),
            ("a b", "x/y"),
        ] {
            let p = paths::catalogue_archive(sim, directory, piece).unwrap();
            cases.push(json!([
                "archive",
                sim,
                directory,
                piece,
                p.display()
                    .to_string()
                    .replace(private.to_str().unwrap(), "/store")
            ]));
        }
    }
    let short = |src: Vec<PathBuf>| {
        src.into_iter()
            .map(|p| p.strip_prefix(root()).unwrap().display().to_string())
            .collect::<Vec<_>>()
            .join("\0")
    };
    for (i, hook) in [
        SLIDER_HOOKS.to_owned(),
        REFRESH_HOOKS.to_owned(),
        switch_hooks(false),
        switch_hooks(true),
    ]
    .into_iter()
    .enumerate()
    {
        cases.push(json!(["hook", i, hook]));
    }
    let captured = CapturedInputs {
        clock: false,
        shown: false,
    };
    cases.push(json!(["prefix", false, captured.prefix()]));
    cases.push(json!(["prefix", true, captured.image_prefix()]));
    for (filter, tier2) in [
        ("none", false),
        ("blur(0px)", true),
        ("blur(2px)", false),
        ("blur(2px)", true),
    ] {
        let plan = contract::compile(&format!(
            "component App:\n  view:\n    text \"Meal\" filter=\"{filter}\"\n"
        ))
        .unwrap();
        for all in [false, true] {
            let mut out = String::new();
            let mut src = Vec::new();
            swift_hooks::SwiftHooks {
                tier2_text: tier2,
                ..Default::default()
            }
            .select_foreground_blur(&plan, all, &mut out, &mut src);
            let used = exact_core_link::plan_uses_foreground_blur(&plan);
            cases.push(json!([
                "blur",
                all,
                used,
                tier2,
                format!("{}\0{}", short(src), out)
            ]));
        }
    }
    let plan = contract::compile("component App:\n  view:\n    text \"Meal\"\n").unwrap();
    for i in 0..8 {
        let mut src = vec![];
        text_sources(&mut src, i & 1 != 0, i & 2 != 0, &plan, i & 4 != 0);
        cases.push(json!([
            "text",
            i & 1 != 0,
            i & 2 != 0,
            i & 4 != 0,
            short(src)
        ]));
    }
    let mut manifest = contract::Manifest::read(dir.path()).unwrap();
    for version in [
        None,
        Some("16.0"),
        Some("17.1.2"),
        Some("15.9"),
        Some("17.0-simulator"),
        Some(""),
        Some("17.0.0.1"),
        Some("16"),
        Some("16.0.0"),
        Some("16.0.1"),
    ] {
        if let Some(v) = version {
            manifest.json["host"] = json!({"ios":{"minimumOS":v}});
        }
        for sim in [true, false] {
            for has in [true, false] {
                if !has && version.is_some() {
                    continue;
                }
                let answer = deployment_target(sim, has.then_some(&manifest))
                    .map(|(a, b)| format!("{a}\0{b}"))
                    .unwrap_or_else(|e| e.to_string());
                cases.push(json!([
                    "deployment",
                    sim,
                    version.is_some(),
                    version.unwrap_or_default(),
                    answer
                ]));
            }
        }
    }
    for (props, resident) in [
        ("", false),
        ("controls=false", false),
        ("controls=true", false),
        ("controls=shown", false),
        ("", true),
    ] {
        let plan=contract::compile(&format!("component App\n  state shown = false\n  view\n    video \"demo.mp4\" {props} width=160 height=90\n")).unwrap();
        for canvas in [true, false] {
            let mut src = vec![];
            let mut own = core_product::Selected::of(&BuildAction::Link);
            let selected = select_opt_in_hosts(
                &plan,
                dir.path(),
                canvas,
                resident,
                false,
                &mut src,
                &mut own,
            );
            let controls = plan.bindings.iter().any(|b| {
                b.kind == exact_plan::BindingKind::Prop
                    && b.id == exact_schema::PropId::Controls as u16
                    && exact_core_plan::literal_value(&plan, &b)
                        != Some(exact_plan::Value::Bool(false))
            });
            let answer = selected
                .map(|_| short(src))
                .unwrap_or_else(|e| e.to_string());
            let mut external = vec![];
            if !canvas {
                swift_hooks::window_hooks::attach_effect_hosts(
                    &plan,
                    canvas,
                    resident,
                    false,
                    false,
                    &mut external,
                );
                super::super::motion::select(&plan, canvas, resident, false, &mut external)
                    .unwrap();
            }
            cases.push(json!([
                "video",
                canvas,
                resident,
                controls,
                short(external),
                answer
            ]));
        }
    }
    let raw = include_str!("guard_selection_tests.rs");
    let source = raw
        .split_once("const SOURCE: &str = r#\"")
        .unwrap()
        .1
        .split_once("\"#;")
        .unwrap()
        .0;
    for (name, body) in [
        (
            "unguarded-selection",
            source.replacen(" navigationBack=\"back\"", "", 1),
        ),
        ("guarded-selection", source.to_owned()),
        (
            "apple-navigation",
            fs::read_to_string(root().join("apps/apple-navigation/app.contract")).unwrap(),
        ),
    ] {
        let plan = contract::compile(&body).unwrap();
        let flags = captured_inputs::DialogEntries::for_plan(
            &plan,
            false,
            false,
            name == "apple-navigation",
        )
        .map_or((false, false), |d| (d.commands, d.guards));
        cases.push(json!(["guard", name, flags.0, flags.1]));
    }
    fs::write(
        std::env::var("LINK_VECTORS").unwrap(),
        serde_json::to_vec_pretty(&cases).unwrap(),
    )
    .unwrap();
}
