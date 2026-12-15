use crate::{cases, lit, vector, wire};
use exact_apple_stamp::{host_manifest::*, plist::*, Flavor, SdkTarget, StepEvent};

fn data(group: &str, op: u32, input: impl AsRef<[u8]>, expected: impl AsRef<[u8]>) {
    vector(
        group,
        format!(
            "ast_bytes_match(op: {op}, data: {}, expected: {})",
            lit(input),
            lit(expected)
        ),
    );
}
pub fn harvest() {
    for s in [
        "device",
        "IPHONEOS",
        "iOS",
        "Simulator",
        "sim",
        "iPhoneSimulator",
        "",
        "unknown",
        "dévice",
        "ios ",
        "sIm",
    ] {
        let n = SdkTarget::parse(s).map_or(0, |sdk| sdk as u32 + 1);
        vector("lib", format!("ast_sdk({})=={n}", lit(s)));
    }
    for s in [
        "Web", "IOS", "mac", "NeUTRAL", "material", "Terminal", "ios ", "", "hello", "macos",
    ] {
        let n = parse_style_column(s).map_or(0, |v| match v {
            exact_core_plan::StyleColumn::Web => 1,
            exact_core_plan::StyleColumn::Ios => 2,
            exact_core_plan::StyleColumn::Mac => 3,
            exact_core_plan::StyleColumn::Neutral => 4,
            exact_core_plan::StyleColumn::Material => 5,
            exact_core_plan::StyleColumn::Terminal => 6,
        });
        vector("host_manifest", format!("ast_style({})=={n}", lit(s)));
    }
    for sdk in [SdkTarget::Device, SdkTarget::Simulator] {
        for (i, s) in [sdk.as_str(), sdk.part_name(), sdk.artifact_target()]
            .iter()
            .enumerate()
        {
            data("lib", 5 + sdk as u32 + 2 * i as u32, "", s);
        }
        let mut m = HostPackManifest::default_for(sdk);
        let mut fallback = m.hosts[0].clone();
        fallback.id = "fallback".into();
        for j in 0..4 {
            if j == 0 {
                m.hosts.push(m.hosts[0].clone());
            }
            if j == 1 {
                m.hosts.insert(0, fallback.clone());
            }
            if j == 2 {
                m.hosts.truncate(1);
            }
            if j == 3 {
                m.hosts.clear();
            }
            let index = m.select_template(sdk).map_or(-1, |h| {
                m.hosts.iter().position(|x| std::ptr::eq(x, h)).unwrap() as i64
            });
            let sim = sdk == SdkTarget::Simulator;
            vector(
                "host_manifest",
                format!(
                    "ast_select(ids: {},simulator: {sim})=={index}",
                    lit(wire::ids(&m.hosts))
                ),
            );
            for target in ["aarch64-apple-ios", "aarch64-apple-ios-sim", "unknown"] {
                m.target = target.into();
                let ok = m
                    .select_template(sdk)
                    .err()
                    .is_none_or(|e| e.code != "stamp.target-mismatch");
                vector(
                    "host_manifest",
                    format!("ast_target(target: {},simulator: {sim})=={ok}", lit(target)),
                );
            }
            m.target = sdk.artifact_target().into();
        }
    }
    for (i, s) in [
        Flavor::Development.as_str(),
        Flavor::Release.as_str(),
        StepEvent::start("a").event,
    ]
    .iter()
    .enumerate()
    {
        data("lib", 11 + i as u32, "", s);
    }
    for ev in [
        StepEvent::start("start"),
        StepEvent::done("end", "ok", u64::MAX),
    ] {
        let code = ev.phase as u32
            + 2 * (ev.status.is_some() as u32)
            + 4 * (ev.elapsed_ms.is_some() as u32);
        vector("lib", format!("ast_event({})=={code}", ev.status.is_some()));
    }
    for n in [0, 1, 2, 31, 55, 56, 63, 64, 65, 120, 127, 128, 129] {
        let bytes = (0..n).map(|n| (n * 193) as u8).collect::<Vec<_>>();
        data("host_manifest", 2, &bytes, sha256_hex(&bytes));
    }
    for s in [
        "",
        "_",
        "-",
        "..",
        "a.",
        ".a",
        "a..b",
        "singlelabel",
        "com.example.my-app",
        "com.example.bad id",
        "0.9._.Z",
        "a.b",
        "a...b",
        "-._",
        "com.é",
        "1a",
        "1",
        "1.2",
        "1.2.3",
        "1.2.3.4",
        "000.00.0",
        "1.2.",
        "0",
        "9",
        "a",
        "A & B <C> \"D\" 'E'",
        "Alder & Spindle",
        ".🚀",
        "\0",
        "&amp;",
        "&<>\"'",
    ] {
        vector(
            "plist",
            format!("ast_id({})=={}", lit(s), validate_bundle_id(s).is_ok()),
        );
        vector(
            "plist",
            format!(
                "ast_version({})=={}",
                lit(s),
                validate_apple_version("CFBundleVersion", s).is_ok()
            ),
        );
        data("plist", 0, s, xml_escape(s));
        data("plist", 1, s, sanitize_bundle_stem(s));
    }
    for b in 0u8..=127 {
        let s = format!("a.{}", b as char);
        vector(
            "plist",
            format!("ast_id({})=={}", lit(&s), validate_bundle_id(&s).is_ok()),
        );
    }
    for word in [
        "",
        "any",
        "natural",
        "portrait",
        "portrait-primary",
        "portrait-secondary",
        "landscape",
        "landscape-primary",
        "landscape-secondary",
        "other",
    ] {
        let mut m = contract::Manifest::default();
        m.json["orientation"] = word.into();
        let o = PlistOptions::minimal("a.b", "a").with_app_preferences(&m);
        let all = [
            "Portrait",
            "PortraitUpsideDown",
            "LandscapeLeft",
            "LandscapeRight",
        ];
        let mask = o.orientations.iter().fold(0, |mask, w| {
            mask | (1
                << all
                    .iter()
                    .position(|s| format!("UIInterfaceOrientation{s}") == *w)
                    .unwrap())
        });
        vector("plist", format!("ast_preferences({})=={mask}", lit(word)));
    }
    for (version, floor) in [
        ("16", "16.0.1"),
        ("16.0.1", "16"),
        ("17.0", "17.0"),
        ("1.2.3", "1.2.4"),
        ("4294967296", "1"),
        ("4294967295", "1"),
        ("1", "+2"),
        ("3", "a"),
        ("12", "12.0.0.4"),
        ("1.2.3.4", "1"),
    ] {
        let mut m = contract::Manifest::default();
        m.json = serde_json::json!({"host":{"ios":{"minimumOS":version}}});
        let _ = cases::minimum_os(&m, Some(floor));
    }
    let mut o = PlistOptions::minimal("x.y", "A<&");
    o.display_name = Some("é".into());
    o.device_family = vec![0, 1, 2, 10, 255];
    o.alternative_names = vec![
        AlternativeName {
            name: "X".into(),
            pronunciation: Some("Y&".into()),
        },
        AlternativeName {
            name: "<>".into(),
            pronunciation: None,
        },
    ];
    o.allows_arbitrary_loads = true;
    o.allows_local_networking = true;
    o.multiple_scenes = true;
    o.high_refresh = true;
    o.game_mode = true;
    o.status_bar_hidden = true;
    o.local_network_usage = Some("a&b".into());
    o.app_fonts = vec!["Foo.ttf".into(), "a<b.otf".into()];
    o.icon_files = vec!["Icon.png".into()];
    o.query_schemes = vec!["query".into()];
    o.authentication_schemes = vec!["auth".into()];
    o.category = Some("cat".into());
    o.user_interface_style = Some("Dark".into());
    o.sdk = Some(SdkMetadata::default_for(SdkTarget::Simulator));
    o.usage_descriptions.insert("Key&".into(), "Value".into());
    for i in 0..=5 {
        o.orientations = vec!["X".into(); i];
        cases::render_info_plist(&o);
    }
    for i in 0..8 {
        let mut o = EntitlementsOptions::default();
        if i & 1 != 0 {
            o.associated_domains = vec!["a<".into(), "b>".into()];
        }
        if i & 2 != 0 {
            o.keychain_access_groups = vec!["&".into()];
        }
        o.get_task_allow = i & 4 != 0;
        data(
            "info",
            3 + o.get_task_allow as u32,
            wire::ent(&o),
            render_entitlements_plist(&o),
        );
    }
}
