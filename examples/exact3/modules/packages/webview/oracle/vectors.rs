use exact_pkg_webview::artifact_jail::*;
fn lit(s: &str) -> String {
    let mut buf = String::from("b\"");
    for b in s.bytes() {
        if (32..127).contains(&b) && b != 34 && b != 92 {
            buf.push(b as char)
        } else {
            buf.push_str(&format!("\\x{b:02x}"))
        }
    }
    buf.push('"');
    buf
}
fn check(test: String) {
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    println!("pub fn test_wv_{n}() -> bool:\n\tfacets fuel\n\t{}", test);
}
fn ios() {
    use ArtifactJailError::*;
    let mut jail = IosWkWebViewJail::hardened();
    for crash in [false, true] {
        if crash {
            jail.on_web_content_process_terminated()
        }
        check(format!(
            "return wv_ios(op: 3, quarantined: {crash}, main_frame: false, url: b\"\")==1"
        ));
        let mut urls = vec![
            "about:blank",
            "https://evil.example/steal",
            "myapp://internal",
            "https://evil.example/pixel.png",
            "data:image/svg+xml;base64,PHN2Zz4=",
            "data:image/png;base64,iVBORw0K",
            "DATA:IMAGE/Jpeg;BASE64,",
            "data:image/webp;base64,",
            "data:image/gif;base64,",
            "data:image/gif;base64",
            "about:blank?",
            "",
        ];
        let mut seed = 103u32;
        let mut random = vec![];
        for _ in 0..12 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let mut s = "data:image/png;base64,".as_bytes().to_vec();
            s[seed as usize % 22] ^= 32;
            random.push(String::from_utf8(s).unwrap());
        }
        urls.extend(random.iter().map(String::as_str));
        for (op, main, url) in urls
            .into_iter()
            .flat_map(|u| [(0, false, u), (1, false, u)])
            .chain([(2, false, ""), (2, true, "")])
        {
            let r = match op {
                0 => jail.decide_policy_for_navigation(url),
                1 => jail.allow_subresource(url),
                _ => jail.verify_script_message(main),
            };
            let tag = match r {
                Ok(()) => 0,
                Err(NavigationRefused(s)) if s == url => 4,
                Err(NetworkEgressBlocked(s)) if s == url => 5,
                Err(NonMainFrameRefused) => 6,
                Err(QuarantinedAfterCrash) => 14,
                _ => panic!(),
            };
            check(format!(
                "return wv_ios(op: {op}, quarantined: {crash}, main_frame: {main}, url: {})=={tag}",
                lit(url)
            ));
        }
    }
}
fn main() {
    core_cases();
    jail();
    ios();
    native_cases::run();
    projections();
    extra_cases();
    misuse();
    generated_inputs();
    handle_updates();
    native_cases::diagnostic();
    refusals();
    clamp_boundaries();
}
fn packed(rows: &[&str]) -> String {
    let mut data = vec![];
    for r in rows {
        data.extend(u32::try_from(r.len()).unwrap().to_le_bytes());
        data.extend(r.as_bytes());
    }
    bytes(&data)
}
fn bytes(s: &[u8]) -> String {
    let mut b = String::from("b\"");
    for c in s {
        b.push_str(&format!("\\x{c:02x}"));
    }
    b.push('"');
    b
}
fn eq_buf(fun: String, want: &str) {
    check(format!("var dst: FixedArray[u8, {}]=fixed_new()\n\tlet n={fun}\n\treturn n=={} and dst.as_slice().eq_at(0,{})",want.len().max(1),want.len(),lit(want)));
}
fn jail() {
    use ArtifactJailError::*;
    let app = "https://app.example";
    let sand = "https://sandbox.example";
    let mut jail = WebIframeJailConfig::hardened(app, sand).unwrap();
    let ios = IosWkWebViewJail::hardened();
    let ctl = ArtifactSessionController::new(1000., ["ok".to_owned()]);
    for (i, s) in [
        &ios.injected_meta_csp,
        &ios.content_rule_list_json,
        &jail.sandbox_attr,
        &jail.referrer_policy,
        &ctl.attribution_label,
    ]
    .into_iter()
    .enumerate()
    {
        eq_buf(
            format!("wv_defaults(which: {i}, edit dst: dst.as_mut_slice())"),
            s,
        );
    }
    let iframe = |j: &WebIframeJailConfig| {
        let t = match j.validate() {
            Ok(_) => 0,
            Err(InvalidSandboxOrigin) => 1,
            Err(SameOriginRefused) => 2,
            Err(ForbiddenSandboxToken(s)) if s == j.sandbox_attr => 3,
            Err(ForbiddenSandboxToken(s)) if s == "referrerpolicy/allow" => 17,
            Err(NetworkEgressBlocked(s)) if s == "weak csp" => 5,
            _ => panic!(),
        };
        check(format!("return wv_iframe(parent: {}, sandbox: {}, attr: {}, referrer: {}, allow: {}, csp: {})=={t}",lit(&j.parent_origin),lit(&j.sandbox_origin),lit(&j.sandbox_attr),lit(&j.referrer_policy),lit(&j.allow_attr),lit(&j.csp)));
    };
    for raw in [
        sand,
        app,
        "blob:https://sandbox.app.example/1",
        "https://sandbox.app.example",
        "https://app.example:443",
        "https://APP.example",
        "https://u@sandbox.example",
        "https://sandbox.example/path",
        "http://sandbox",
        "https://host:65535",
        "https://host:65536",
        "https://host:+1",
        "https://host:",
        "https://host:3:1",
        "https://host//",
        "https://[]",
        "https://[::1]",
        "https://[::1]:4",
        "https://[a]x",
        "https://[a",
        "https://x\\x",
        "https://x?",
        "https://x#",
        "https://",
        "https://:7",
        "https://a b",
        "\u{2009}HTTPS://APP.example:00443/\u{a0}",
    ] {
        jail.sandbox_origin = raw.into();
        iframe(&jail)
    }
    jail.sandbox_origin = "https://APP.example".into();
    for p in ["https://app.example/", "http://app.example:443", "broken"] {
        jail.parent_origin = p.into();
        iframe(&jail)
    }
    jail = WebIframeJailConfig::hardened(app, sand).unwrap();
    for state in [true, false] {
        check(format!(
            "return wv_source({state})=={}",
            if jail.verify_post_message(state).is_ok() {
                0
            } else {
                7
            }
        ));
    }
    for attr in [
        "allow-scripts allow-same-origin",
        " \tallow-scripts\u{2000}",
        "",
    ] {
        jail.sandbox_attr = attr.into();
        iframe(&jail)
    }
    jail.sandbox_attr = "allow-scripts".into();
    jail.allow_attr = "x".into();
    iframe(&jail);
    jail.allow_attr.clear();
    jail.referrer_policy.clear();
    iframe(&jail);
    jail.referrer_policy = "no-referrer".into();
    for c in [format!("{ARTIFACT_SANDBOX_CSP}; img-src data:image/SVG+XML"),"default-src *; connect-src 'none'; frame-src 'none'; object-src 'none'; base-uri 'none'; form-action 'none'".into(),format!("{ARTIFACT_SANDBOX_CSP}; default-src *"),format!("frame-src *;{ARTIFACT_SANDBOX_CSP}"),ARTIFACT_SANDBOX_CSP.to_ascii_uppercase().replace(' ',"\u{2003}"),String::new()]{
        jail.csp=c;iframe(&jail)
    }
    for key in [
        "default-src",
        "connect-src",
        "frame-src",
        "object-src",
        "base-uri",
        "form-action",
    ] {
        jail.csp = ARTIFACT_SANDBOX_CSP.replace(key, "other");
        iframe(&jail)
    }
    for nonce in ["", "nonce-9a8b", "a_b", "x.", "A-Z", "é"] {
        let test = match AndroidWebViewJail::hardened(nonce) {
            Ok(j) => format!(
                "r=={} and dst.as_slice().eq_at(0,{})",
                ((j.synthetic_origin.len() as u64) << 32) + j.document_url.len() as u64,
                lit(&j.document_url)
            ),
            Err(InvalidSandboxOrigin) => "r==-1".into(),
            _ => panic!(),
        };
        check(format!("var dst: FixedArray[u8, 80]=fixed_new()\n\tlet r=wv_android(nonce: {}, edit dst: dst.as_mut_slice())\n\treturn {test}",lit(nonce)));
    }
    let mut a = AndroidWebViewJail::hardened("nonce-9a8b").unwrap();
    let flags = |v: &[bool]| {
        v.iter()
            .enumerate()
            .fold(0u32, |n, (i, b)| n | ((*b as u32) << i))
    };
    let f = flags(&[
        ios.non_persistent_data_store,
        ios.base_url_is_nil,
        ios.js_can_open_windows,
        ios.allows_link_preview,
        ios.inline_media_enabled,
        ios.quarantined,
    ]);
    let g = flags(&[
        a.renderer_priority_bound,
        a.allow_file_access,
        a.allow_content_access,
        a.dom_storage_enabled,
        a.database_enabled,
        a.geolocation_enabled,
        a.support_multiple_windows,
        a.quarantined,
    ]);
    check(format!("var dst: FixedArray[u8, 1]=fixed_new()\n\treturn wv_defaults(which: 5, edit dst: dst.as_mut_slice())=={f} and wv_defaults(which: 6, edit dst: dst.as_mut_slice())=={g}"));
    for i in 0..11 {
        let mut j = a.clone();
        match i {
            0 => j.renderer_priority_bound = false,
            1 => j.allow_file_access = true,
            2 => j.allow_content_access = true,
            3 => j.dom_storage_enabled = true,
            4 => j.database_enabled = true,
            5 => j.geolocation_enabled = true,
            6 => j.support_multiple_windows = true,
            7 => j.javascript_interface_count = 1,
            8 => j.web_message_allowed_origins.clear(),
            9 => j.web_message_allowed_origins.push("x".into()),
            _ => (),
        }
        let tag = match j.validate_settings() {
            Ok(_) => 0,
            Err(AndroidUnsafeApiEnabled(s)) => {
                20 + [
                    "renderer_priority_bound",
                    "allowFileAccess",
                    "allowContentAccess",
                    "domStorageEnabled",
                    "databaseEnabled",
                    "geolocationEnabled",
                    "supportMultipleWindows",
                    "@JavascriptInterface",
                ]
                .iter()
                .position(|x| *x == s)
                .unwrap()
            }
            Err(InvalidSandboxOrigin) => 1,
            _ => panic!(),
        };
        let f = flags(&[
            j.renderer_priority_bound,
            j.allow_file_access,
            j.allow_content_access,
            j.dom_storage_enabled,
            j.database_enabled,
            j.geolocation_enabled,
            j.support_multiple_windows,
        ]);
        check(format!(
            "return wv_settings(flags: {f}, count: {}, origin: {}, allowed: {})=={tag}",
            j.javascript_interface_count,
            lit(&j.synthetic_origin),
            packed(
                &j.web_message_allowed_origins
                    .iter()
                    .map(String::as_str)
                    .collect::<Vec<_>>()
            )
        ));
    }
    for crash in [false, true] {
        if crash {
            a.on_render_process_gone();
            check(format!(
                "return wv_intercept(op: 3, crash: false, expected: b\"\", url: b\"\")=={}",
                a.quarantined as u32
            ));
        }
        for url in [
            &a.document_url[..],
            &a.synthetic_origin[..],
            "file:///etc/passwd",
            "content://contacts/1",
            "about:blank",
            "https://evil.example",
            "https://evil.example/x",
        ] {
            let msg = match a.verify_web_message_origin(url) {
                Ok(_) => 0,
                Err(SpoofedMessageSource) => 7,
                Err(QuarantinedAfterCrash) => 14,
                _ => panic!(),
            };
            for (op, s, t) in [
                (0, &a.document_url, a.should_intercept_request(url)),
                (
                    1,
                    &a.document_url,
                    a.should_override_url_loading(url) as u16,
                ),
                (2, &a.synthetic_origin, msg),
            ] {
                check(format!(
                    "return wv_intercept(op: {op}, crash: {crash}, expected: {}, url: {})=={t}",
                    lit(s),
                    lit(url)
                ));
            }
        }
    }
    bridge();
}
fn bridge() {
    use ArtifactJailError::*;
    let mut c = ArtifactSessionController::new(1000., ["export_result".into()]);
    for (n, v) in [
        ("--forma-accent", "#2563eb"),
        ("--forma-bg", "url(https://evil.example/x)"),
        ("--other-var", "#fff"),
        ("--forma-!", "x"),
        (&format!("--forma-{}", "x".repeat(56)), "v"),
        (&format!("--forma-{}", "x".repeat(57)), "v"),
        ("--forma-_", &"v".repeat(128)),
        ("--forma-_", &"v".repeat(129)),
    ]
    .into_iter()
    .chain(
        [
            r"u\72 l(https://evil.example/x)",
            "image-set(url(x) 1x)",
            "1px</style><script>alert(1)</script>",
            "red /* comment */",
            "x*/",
            "x/*",
            "x;",
            "x{",
            "x}",
            "@IMPORT",
            "IMAGE-set(",
            "cross-FADE(",
            "expression(",
            "UrL(",
            "\x7f",
            "",
            ">",
            "\t",
            "var(--ink)",
        ]
        .into_iter()
        .map(|v| ("--forma-x", v)),
    ) {
        let tag = match c.inject_forma_css_var(n, v) {
            Ok(_) => 0,
            Err(UnsafeFormaCssVar(s)) if s == format!("{n}: {v}") => 12,
            _ => panic!(),
        };
        check(format!(
            "return wv_css(name: {}, value: {})=={tag}",
            lit(n),
            lit(v)
        ));
    }
    let mut seq = String::from("var s: FixedArray[u64, 6]=fixed_new()\n\t");
    for (op, detent, h) in [
        (0, 0, 10.),
        (0, 0, 1000.),
        (1, 1, 0.),
        (3, 0, 0.),
        (4, 0, 0.),
    ] {
        let code = match op {
            0 => {
                c = ArtifactSessionController::new(h, ["export_result".into()]);
                0
            }
            1 => {
                c.open_detent_sheet("sim-1", SheetDetent::Medium);
                0
            }
            3 => c.live_in_row_webviews(),
            _ => {
                assert_eq!(
                    c.attempt_mount_in_chat_row(),
                    Err(InlineRowWebViewForbidden)
                );
                15
            }
        };
        seq+=&format!("if wv_sheet(op: {op}, detent: {detent}, height: {h:.1}, edit state: s.as_mut_slice())!={code} or s[0]!={} or s[1]!={} or s[2]!={}: return false\n\t",c.viewport_height_px.to_bits(),c.clamped_height_px.to_bits(),c.active_detent.map_or(0,|d|d as u32+1));
    }
    for (h, t) in [
        (5000., 1000),
        (300., 1020),
        (300., 1150),
        (5., 1100),
        (1., 1249),
        (1., 1250),
        (0., 1350),
        (-1., 1450),
        (f32::INFINITY, 1550),
        (f32::NAN, 1650),
    ] {
        let tag = if c.handle_resize_request(h, t).is_ok() {
            0
        } else {
            13
        };
        seq+=&format!("if wv_resize(height: f32_from_bits({}), now: {t}, edit state: s.as_mut_slice())!={tag} or s[1]!={} or s[4]!={}: return false\n\t",h.to_bits(),c.clamped_height_px.to_bits(),c.last_resize_ms.unwrap());
    }
    c.dismiss_sheet();
    seq+="if wv_sheet(op: 2, detent: 0, height: 0.0, edit state: s.as_mut_slice())!=0 or s[2]!=0: return false\n\ts[5]=10\n\treturn wv_sheet(op: 1, detent: 2, height: 0.0, edit state: s.as_mut_slice())==0 and s[2]==2 and s[5]==0 and s[3]==0";
    check(seq);
    for (gesture, n, act) in [
        (false, 2, "export_result"),
        (true, 4097, "export_result"),
        (true, 8, "export_result"),
        (true, 4096, "export_result"),
        (true, 1, "other"),
    ]
    .into_iter()
    .chain(std::iter::repeat_n((true, 2, "export_result"), 10))
    {
        let count = c.events_in_window;
        let payload = match n {
            2 => "{}".into(),
            8 => "{\"ok\":1}".into(),
            _ => "a".repeat(n),
        };
        let tag = match c.receive_widget_event(act, &payload, gesture) {
            Ok(_) => (c.events_in_window as u64) << 32,
            Err(MissingUserGesture) => 8,
            Err(PayloadTooLarge) => 9,
            Err(RateLimited) => 10,
            Err(DisallowedAction(_)) => 11,
            _ => panic!(),
        };
        check(format!("return wv_event(actions: {}, action: {}, bytes: {n}, gesture: {gesture}, count: {count})=={tag}",packed(&["export_result"]),lit(act)));
    }
}

use exact_module_door::SessionGrants;
use exact_module_schema::Target;
use exact_pkg_webview::*;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
fn core_cases() {
    use exact_module_doubles::{L1Reducer, ReducerEffect, ReducerInput, ReducerState, StepEnv};
    let s = serde_json::to_string(&schema()).unwrap();
    eq_buf("wv_schema(edit dst: dst.as_mut_slice())".into(), &s);
    let init = WebViewReducer.initial_state();
    for (d, v) in [(true, &init.durable), (false, &init.session)] {
        eq_buf(
            format!("wv_initial(durable: {d}, edit dst: dst.as_mut_slice())"),
            &v.to_string(),
        );
    }
    for (web, op, durable, id) in [
        (true, "listPartitions", json!({"partitions":[]}), None),
        (false, "listPartitions", json!({"partitions":[]}), None),
        (
            false,
            "listPartitions",
            json!({"partitions":[1,{"a":[",",2]},"b"]}),
            None,
        ),
        (false, "listPartitions", json!({"partitions":"z"}), None),
        (
            false,
            "deletePartition",
            json!({"partitions":[]}),
            Some(json!("checkout-auth")),
        ),
        (
            false,
            "deletePartition",
            json!({"a":[],"partitions":["x","y",1,"x",null],"z":1}),
            Some(json!("x")),
        ),
        (
            false,
            "deletePartition",
            json!({"partitions":["a\"b",""]}),
            Some(json!("a\"b")),
        ),
        (
            false,
            "deletePartition",
            json!({"partitions":["",1]}),
            Some(json!(2)),
        ),
        (false, "deletePartition", json!({"partitions":["",1]}), None),
        (false, "deletePartition", json!({}), None),
        (false, "deletePartition", json!({"partitions":1}), None),
        (false, "no", json!({}), None),
        (true, "", json!({}), None),
    ] {
        let args: BTreeMap<String, _> = id.into_iter().map(|v| ("partitionId".into(), v)).collect();
        let input = if op.is_empty() {
            ReducerInput::Timer { wake_id: 42 }
        } else {
            ReducerInput::Call {
                request_id: 42,
                operation: op.into(),
                args: args.clone(),
            }
        };
        let (next, effects) = WebViewReducer.step(
            &ReducerState {
                session: json!({}),
                durable: durable.clone(),
            },
            &input,
            &StepEnv {
                target: if web { Target::Web } else { Target::Ios },
                now_ms: 0,
                grants: BTreeSet::new(),
                binding: exact_module_door::Binding::Double,
                provider: "default".into(),
            },
        );
        let (tag, want) = match effects.as_slice() {
            [] => (0u64, String::new()),
            [ReducerEffect::Reply {
                request_id: 42,
                result: Ok(v),
            }] if v.is_null() => (2, next.durable.to_string()),
            [ReducerEffect::Reply {
                request_id: 42,
                result: Ok(v),
            }] => (1, v.to_string()),
            [ReducerEffect::Reply {
                request_id: 42,
                result: Err(s),
            }] => (3, s.clone()),
            _ => panic!(),
        };
        check(format!("var b: FixedArray[u8, 256]=fixed_new()\n\tlet n=wv_reduce(call: {}, web: {web}, operation: {}, args: {}, durable: {}, edit dst: b.as_mut_slice())\n\treturn n=={} and b.as_slice().eq_at(0,{})",!op.is_empty(),lit(op),lit(&json!(args).to_string()),lit(&durable.to_string()),(tag<<32)+want.len() as u64,lit(&want)));
    }
    let root = std::env::temp_dir().join(format!("wv-oracle-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let store = PartitionStore::new(&root);
    for (caller, app, key, grant) in [
        ("app.alpha", "app.alpha", "profile-main", 3),
        ("app.beta", "app.alpha", "vault", 3),
        ("app.alpha", "app.alpha", "vault", 1),
        ("app.alpha", "app.alpha", "vault", 0),
        ("app.shop", "app.shop", "checkout-auth", 3),
        ("app.shop", "app.shop", "keep-me", 3),
        ("com.example.app", "com.example.app", "main", 3),
        (".", ".", ".", 3),
        ("", "", "a", 3),
        ("a", "a", "", 3),
        ("a", "a", "a/0", 3),
        ("a", "a", "a..b", 3),
        ("a", "a", "a-é", 3),
        ("a", "a", &"a".repeat(128), 3),
        ("a", "a", &"a".repeat(129), 3),
        ("app.alpha", "app.alpha", "<ephemeral>", 3),
    ]
    .into_iter()
    .chain([".", "..", ".hidden", "trail."].map(|s| ("com.example.app", "com.example.app", s, 3)))
    {
        let mut g = SessionGrants::default();
        if grant & 1 != 0 {
            g.allow_capability(GRANT_ATTACH);
        }
        if grant & 2 != 0 {
            g.allow_capability(GRANT_ADMIN);
        }
        let k = PartitionKey {
            app_id: app.into(),
            partition_id: key.into(),
        };
        let ep = key == "<ephemeral>";
        let partition = if ep {
            PartitionKind::Ephemeral {
                session_id: 7,
                ephemeral_id: 1,
            }
        } else {
            PartitionKind::Persistent(k.clone())
        };
        for op in 0..4 {
            if ep && op < 2 {
                continue;
            }
            let result = match op {
                0 => store
                    .ensure_persistent_for_attach(caller, &g, &k)
                    .map(|_| ()),
                1 => store.list_partitions(caller, &g, app).map(|_| ()),
                2 => store.clear_partition_data(caller, &g, &partition),
                _ => store.delete_partition(caller, &g, &partition),
            };
            use WebViewError::*;
            let t = match result {
                Ok(_) => {
                    if op == 0 {
                        11
                    } else {
                        12
                    }
                }
                Err(EphemeralAdminRefused) => 1,
                Err(CrossAppPartitionRefused { .. }) => 2,
                Err(GrantDenied(GRANT_ATTACH)) => 3,
                Err(GrantDenied(GRANT_ADMIN)) => 4,
                Err(InvalidIdentifier(s)) => {
                    if s.starts_with("invalid app_id") {
                        5
                    } else {
                        6
                    }
                }
                _ => panic!(),
            };
            let path = if op == 1 {
                app.to_owned()
            } else {
                format!("{app}/{key}")
            };
            let contents = if t >= 11 {
                format!(" and dst.as_slice().eq_at(0,{})", lit(&path))
            } else {
                String::new()
            };
            check(format!("var dst: FixedArray[u8, 260]=fixed_new()\n\tlet r=wv_store(op: {op}, ephemeral: {ep}, caller: {}, app: {}, key: {}, grants: {}, edit path: dst.as_mut_slice())\n\treturn r=={t}{contents}",lit(caller),lit(app),lit(key),packed(&g.capabilities.iter().map(String::as_str).collect::<Vec<_>>())));
        }
    }
    let mut g = SessionGrants::default();
    g.allow_capability(GRANT_ATTACH);
    g.allow_capability(GRANT_ADMIN);
    let mut previous = vec![];
    for key in ["z", "a", "aa", "a-b", "a_b"] {
        let k = PartitionKey {
            app_id: "order".into(),
            partition_id: key.into(),
        };
        store.ensure_persistent_for_attach("order", &g, &k).unwrap();
        let ordered = store.list_partitions("order", &g, "order").unwrap();
        let pack = |v: &Vec<String>| packed(&v.iter().map(String::as_str).collect::<Vec<_>>());
        check(format!("var b: FixedArray[u8, 64]=fixed_new()\n\tlet n=wv_names(rows: {}, name: {}, unique: false, lower: false, edit dst: b.as_mut_slice())\n\treturn n=={} and b.as_slice().eq_at(0,{})",pack(&previous),lit(key),ordered.iter().map(|s|s.len()+4).sum::<usize>(),pack(&ordered)));
        previous = ordered;
    }
    sessions(&store, &g);
    std::fs::remove_dir_all(root).unwrap();
}

fn sessions(store: &PartitionStore, g: &SessionGrants) {
    let app = "app.alpha";
    let mut s = WebViewSession::new(app, 1, 1);
    let h = s
        .attach_persistent(
            store,
            g,
            PartitionKey {
                app_id: app.into(),
                partition_id: "profile-main".into(),
            },
            "https://app.example",
        )
        .unwrap();
    s.post_isolated_message(h, "https://app.example", "sync", json!({"ok":true}))
        .unwrap();
    let m = &s.messages(h).unwrap()[0];
    let mut test=format!("var a: FixedArray[u8, 320]=fixed_new()
	var b: FixedArray[u8, 320]=fixed_new()
	let n=wv_init(sid: 1, generation: 1, web: false, app: b\"app.alpha\", edit dst: a.as_mut_slice())
	let k=wv_mount(state: a.as_slice().take(n), ephemeral: false, key: b\"profile-main\", origin: b\"https://app.example\", policy: b\"\", url: b\"\", edit dst: b.as_mut_slice())
	if k<=0 or wv_info(state: b.as_slice(), field: 3)!={}: return false
	let p=wv_session(state: b.as_slice(), sid: {}, generation: {}, id: {})
	if p!=n or b.read_u32_le(p+12)!=100: return false
	let size=wv_update(state: b.as_slice().take(as_u32(k)), sid: 1, generation: 1, id: 1, op: 2, value: 0, origin: b\"https://app.example\", data: b\"sync\", payload: b\"{{\\x22ok\\x22:true}}\", edit dst: a.as_mut_slice())
	if size<=k or not a.as_slice().eq_at(as_u32(k),{}): return false\n\t",s.live_count(),h.session_id,h.generation,h.view_id,packed(&[&m.origin,&m.channel,&m.payload.to_string()]));
    let (e, part) = s.create_ephemeral("x").unwrap();
    let PartitionKind::Ephemeral { ephemeral_id, .. } = part else {
        panic!()
    };
    test+=&format!("let next=wv_mount(state: a.as_slice().take(as_u32(size)), ephemeral: true, key: b\"\", origin: b\"x\", policy: b\"\", url: b\"\", edit dst: b.as_mut_slice())
	if next<=size or wv_info(state: b.as_slice(), field: 4)!={ephemeral_id} or wv_session(state: b.as_slice(), sid: 1, generation: 1, id: {})!=as_u32(size): return false\n\t",e.view_id);
    for (sid, generation, id) in [(1, 2, 1), (2, 1, 1), (1, 1, 0), (1, 1, 3)] {
        assert_eq!(
            s.partition_of(WebViewHandle {
                session_id: sid,
                generation,
                view_id: id
            }),
            None
        );
        test+=&format!("if wv_session(state: b.as_slice(), sid: {sid}, generation: {generation}, id: {id})!=0: return false\n\t");
    }
    s.destroy();
    test+=&format!("let end=wv_destroy(edit state: b.as_mut_slice())\n\treturn end==n and wv_info(state: b.as_slice(), field: 3)=={} and wv_mount(state: b.as_slice().take(end), ephemeral: true, key: b\"\", origin: b\"x\", policy: b\"\", url: b\"\", edit dst: a.as_mut_slice())==-2",s.live_count());
    check(test);
    for (sid, generation, app, origin) in [
        (7, 2, "app.alpha", "https://trusted.example"),
        (8, 1, "app.alpha", "https://trusted.example"),
        (1, 1, "com.example.app", "https://a.example"),
    ] {
        let mut session = WebViewSession::new(app, sid, generation);
        let (h, _) = session.create_ephemeral(origin).unwrap();
        let expected = if sid == 1 {
            "https://a.example"
        } else {
            "https://attacker.example"
        };
        let new = if sid == 1 {
            "https://b.example"
        } else {
            origin
        };
        session.set_current_origin(h, new).unwrap();
        let Err(WebViewError::MessageOriginRefused { actual, .. }) =
            session.post_isolated_message(h, expected, "ch", json!({}))
        else {
            panic!()
        };
        check(format!("var a: FixedArray[u8, 256]=fixed_new()
	var b: FixedArray[u8, 256]=fixed_new()
	let n=wv_init(sid: {sid}, generation: {generation}, web: false, app: {}, edit dst: a.as_mut_slice())
	let k=wv_mount(state: a.as_slice().take(n), ephemeral: true, key: b\"\", origin: {}, policy: b\"\", url: b\"\", edit dst: b.as_mut_slice())
	let m=wv_update(state: b.as_slice().take(as_u32(k)), sid: {sid}, generation: {generation}, id: 1, op: 0, value: 0, origin: {}, data: b\"\", payload: b\"\", edit dst: a.as_mut_slice())
	let r=wv_update(state: a.as_slice().take(as_u32(m)), sid: {sid}, generation: {generation}, id: 1, op: 2, value: 0, origin: {}, data: b\"ch\", payload: b\"{{}}\", edit dst: b.as_mut_slice())
	return r<=-6 and a.as_slice().eq_at(as_u32(-6-r)+4,{})",lit(app),lit(origin),lit(new),lit(expected),lit(&actual)));
    }
}
mod native_cases;

fn projections() {
    use ArtifactJailError::*;
    let mut c = ArtifactSessionController::new(-100., ["a".into(), "a".into()]);
    check(format!("var s: FixedArray[u64, 6]=fixed_new()\n\tlet tag=wv_sheet(op: 0, detent: 0, height: -100.0, edit state: s.as_mut_slice())\n\treturn tag==0 and s[0]=={} and s[1]=={}",c.viewport_height_px.to_bits(),c.clamped_height_px.to_bits()));
    for (op, id) in [(1, "sim-1"), (2, ""), (0, "")] {
        match op {
            1 => c.open_detent_sheet(id, SheetDetent::Medium),
            2 => c.open_detent_sheet(id, SheetDetent::Large),
            _ => c.dismiss_sheet(),
        }
        let ids = c
            .active_sheet_artifact_id
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>();
        check(format!("var dst: FixedArray[u8, 20]=fixed_new()\n\tlet n=wv_sheet_id(detent: {op}, id: {}, edit dst: dst.as_mut_slice())\n\treturn n=={} and dst.as_slice().eq_at(0,{})",lit(id),fields_len(&ids),packed(&ids)));
    }
    for (name, value) in [
        ("--forma-", "red"),
        ("--forma-z", "blue"),
        ("--forma-a", "x"),
        ("--forma-a", "y"),
        ("--forma-", "black"),
        ("--forma-", "url(x)"),
        ("bad", "v"),
    ] {
        let old = packed(
            &c.forma_vars
                .iter()
                .flat_map(|(k, v)| [k.as_str(), v.as_str()])
                .collect::<Vec<_>>(),
        );
        let (n, want) = match c.inject_forma_css_var(name, value) {
            Ok(()) => {
                let rows = c
                    .forma_vars
                    .iter()
                    .flat_map(|(k, v)| [k.as_str(), v.as_str()])
                    .collect::<Vec<_>>();
                (fields_len(&rows) as i64, packed(&rows))
            }
            Err(UnsafeFormaCssVar(s)) => (-1 - s.len() as i64, lit(&s)),
            _ => panic!(),
        };
        check(format!("var dst: FixedArray[u8, 128]=fixed_new()\n\tlet n=wv_style(rows: {old}, name: {}, value: {}, edit dst: dst.as_mut_slice())\n\treturn n=={n} and dst.as_slice().eq_at(0,{want})",lit(name),lit(value)));
    }
    let store = PartitionStore::new(std::env::temp_dir());
    let mut g = SessionGrants::default();
    g.allow_capability(GRANT_ATTACH);
    for (app, value) in [
        (false, ".bad"),
        (false, "bad\n\"\0."),
        (false, "a\u{200b}"),
        (true, "."),
        (true, ""),
    ] {
        let key = PartitionKey {
            app_id: if app { value } else { "ok" }.into(),
            partition_id: value.into(),
        };
        let Err(WebViewError::InvalidIdentifier(msg)) =
            store.ensure_persistent_for_attach(&key.app_id, &g, &key)
        else {
            panic!()
        };
        eq_buf(
            format!(
                "wv_invalid(app: {app}, value: {}, edit dst: dst.as_mut_slice())",
                lit(value)
            ),
            &msg,
        );
    }
    for (i, detail, err) in [
        (1, GRANT_ADMIN, WebViewError::GrantDenied(GRANT_ADMIN)),
        (
            2,
            "bad \"key\"",
            WebViewError::InvalidIdentifier("bad \"key\"".into()),
        ),
        (3, "I/O error", WebViewError::Io("I/O error".into())),
    ] {
        eq_buf(
            format!(
                "wv_admin_error(code: {i}, detail: {}, edit dst: dst.as_mut_slice())",
                lit(detail)
            ),
            &format!("{err:?}"),
        );
    }
}
fn fields_len(items: &[&str]) -> usize {
    items.iter().map(|v| 4 + v.len()).sum()
}

fn extra_cases() {
    let raw = "https://@a";
    let Err(WebViewError::NavigationBlocked(error)) =
        native::NavigationPolicy::origins(["https://a"]).validate_url(raw)
    else {
        panic!()
    };
    check(format!("var dst: FixedArray[u8, 128]=fixed_new()\n\tlet n=wv_navigate(https: true, origins: {}, raw: {}, edit dst: dst.as_mut_slice())\n\treturn n=={} and dst.as_slice().eq_at(0,{})",packed(&["https://a"]),lit(raw),-1-error.len() as i64,lit(&error)));
    // Rust keeps its language-specific source assertions. Replay the
    // original adapter files and seeded edits as byte searches in K.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let read = |p: &str| std::fs::read_to_string(root.join(p)).unwrap();
    let kt = read(ANDROID_EMBED_SOURCES[0]);
    let helpers = read(ANDROID_EMBED_SOURCES[1]);
    let part = read(ANDROID_PARTITIONED_SOURCES[0]);
    let ios = read(IOS_EMBED_SOURCES[0]);
    let swift = read(IOS_EMBED_SOURCES[1]);
    let index = read(IOS_PARTITIONED_SOURCES[0]);
    let web = read("web/webview.mjs");
    let probe = |src: &str, needle: &str| {
        let offset = src.find(needle).map_or(-1, |p| p as i64);
        check(format!(
            "return base_find(s: {}, needle: {}, start: 0)=={offset}",
            lit(src),
            lit(needle)
        ));
    };
    probe(&kt, "newEphemeralProfileName()");
    probe(
        &kt.replace(
            "newEphemeralProfileName()",
            "\"$EPHEMERAL_PROFILE_PREFIX$appId.$sessionId.$generation.$viewId\"",
        ),
        "newEphemeralProfileName()",
    );
    probe(
        &kt.replace(
            "finishEphemeralTeardown(",
            "for (name in ephemeral) { store.deleteProfile(name) } //",
        ),
        "finishEphemeralTeardown(",
    );
    probe(
        &kt.replace("clearProfileBrowsingData(profile, done)", "done()"),
        "clearProfileBrowsingData(profile, done)",
    );
    let random = "\"$EPHEMERAL_PROFILE_PREFIX${UUID.randomUUID()}\"";
    probe(&helpers, random);
    probe(
        &helpers.replace("${UUID.randomUUID()}", "$sessionId.$viewId"),
        random,
    );
    probe(
        &helpers.replace(random, &format!("{random} + sessionId")),
        "+ sessionId",
    );
    let load = "            val profile: Profile = store.getProfile(name) ?: return@withContext\n";
    let exists = "            if (name !in store.allProfileNames) return@withContext\n";
    let delete="            if (deleteProfile) {\n                // \x60getProfile\x60 loads the profile, and WebView refuses to delete a loaded one.\n                deleteReleasedPartition(partitionId) { store.deleteProfile(name) }\n                return@withContext\n            }\n";
    let cleared = "                clearProfileBrowsingData(profile) {\n";
    let reordered=part.replace(delete,"").replace(cleared,"                clearProfileBrowsingData(profile) {\n                    if (deleteProfile) deleteReleasedPartition(partitionId) { store.deleteProfile(name) }\n");
    for s in [
        &part,
        &reordered,
        &part.replace(load, "").replace(exists, load),
    ] {
        let call = "deleteReleasedPartition(partitionId) { store.deleteProfile(name) }";
        let first = s.find(call).unwrap() < s.find("store.getProfile(name)").unwrap();
        check(format!("let s={}\n\treturn (base_find(s: s, needle: {}, start: 0)<base_find(s: s, needle: b\"store.getProfile(name)\", start: 0))=={first}",lit(s),lit(call)));
    }
    let record = "partitionIndex.record(partitionId)";
    probe(&ios, record);
    probe(&ios.replace(record, ""), record);
    probe(&index, "return index.list().map");
    probe(
        &index.replace(
            "return index.list().map",
            "return (defaults.stringArray(forKey: indexKey) ?? []).map",
        ),
        "stringArray(",
    );
    let filter =
        "      .filter { (try? exactPartitionUUID(appId: appId, partitionId: $0)) != nil }\n";
    probe(&swift, filter);
    probe(&swift.replace(filter, ""), filter);
    probe(&web, WEB_PARTITIONED_REFUSAL);
}

fn misuse() {
    use exact_module_doubles::{L1Reducer, ReducerInput, ReducerState, StepEnv};
    use std::panic::{catch_unwind, AssertUnwindSafe};
    for cap in [20.0f32, f32::NAN] {
        let mut c = ArtifactSessionController::new(100., Vec::<String>::new());
        c.viewport_height_px = cap;
        assert!(catch_unwind(AssertUnwindSafe(|| c.handle_resize_request(50., 0))).is_err());
        check(format!("var s: FixedArray[u64, 6]=fixed_new()\n\ts[0]={}\n\treturn wv_resize(height: 50.0, now: 0, edit state: s.as_mut_slice())==254 and s[3]==0",cap.to_bits()));
    }
    let env = StepEnv {
        target: Target::Ios,
        now_ms: 0,
        grants: BTreeSet::new(),
        binding: exact_module_door::Binding::Double,
        provider: "default".into(),
    };
    let input = ReducerInput::Call {
        request_id: 15,
        operation: "deletePartition".into(),
        args: BTreeMap::new(),
    };
    for durable in [
        json!(true),
        json!([]),
        json!(null),
        json!({"z":1}),
        json!({"a":1,"z":2}),
        json!({"partitions":["",",","]",{"a":"b,c"}]}),
    ] {
        let state = ReducerState {
            session: json!({}),
            durable: durable.clone(),
        };
        let step = catch_unwind(|| WebViewReducer.step(&state, &input, &env));
        let expect = match step {
            Err(_) => "r==-3".to_owned(),
            Ok((s, _)) => {
                let v = s.durable.to_string();
                format!(
                    "r=={} and b.as_slice().eq_at(0,{})",
                    (2u64 << 32) + v.len() as u64,
                    lit(&v)
                )
            }
        };
        check(format!("var b: FixedArray[u8, 128]=fixed_new()\n\tlet r=wv_reduce(call: true, web: false, operation: b\"deletePartition\", args: b\"{{}}\", durable: {}, edit dst: b.as_mut_slice())\n\treturn {expect}",lit(&durable.to_string())));
    }
}

fn generated_inputs() {
    use exact_module_schema::codegen::{generate_kotlin, generate_swift6, generate_typescript_dts};
    let s = exact_pkg_webview::schema();
    let probe = |source: &str, needle: &str| {
        let at = source.find(needle).unwrap();
        check(format!(
            "return base_find(s: {}, needle: {}, start: 0)=={at}",
            lit(source),
            lit(needle)
        ));
    };
    for (slice, name) in [
        ("embed", "ExactWebviewEmbedSlice"),
        ("partitioned", "ExactWebviewPartitionedSlice"),
    ] {
        let swift = generate_swift6(&s, slice, "ExactModules").unwrap();
        let kotlin = generate_kotlin(&s, slice).unwrap();
        probe(&swift.content, name);
        probe(&kotlin.content, name);
    }
    probe(&generate_typescript_dts(&s).content, "declare module");
}

// Rust only exposes success and handle errors for these fields. The
// private K checks separately inspect stored zoom and permission bits.
fn handle_updates() {
    use DelegatedPermission::*;
    let mut s = WebViewSession::new("a", 11, 22);
    let (live, _) = s.create_ephemeral("x").unwrap();
    for h in [
        live,
        WebViewHandle {
            view_id: u64::MAX,
            ..live
        },
    ] {
        for (op, value) in [
            (3, 0),
            (3, 25),
            (3, 500),
            (3, u32::MAX),
            (4, 0),
            (4, 1),
            (4, 2),
            (4, 3),
        ] {
            let result = if op == 3 {
                s.set_zoom(h, value)
            } else {
                let p = [Camera, Microphone, Geolocation, ProtectedMediaId];
                s.delegate_permission(h, p[usize::try_from(value).unwrap()])
            };
            let expected = match result {
                Ok(()) => 74,
                Err(WebViewError::UnknownHandle(bad)) if bad == h => -5,
                other => panic!("{other:?}"),
            };
            check(format!(
                r#"var a: FixedArray[u8, 80]=fixed_new()
	var b: FixedArray[u8, 80]=fixed_new()
	let n=wv_init(sid: 11,generation: 22,web: false,app: b"a",edit dst: a.as_mut_slice())
	let r=wv_mount(state: a.as_slice().take(n),ephemeral: true,key: b"",origin: b"x",policy: b"",url: b"",edit dst: b.as_mut_slice())
	return r==74 and wv_update(state: b.as_slice().take(74),sid: 11,generation: 22,id: {},op: {op},value: {value},origin: b"",data: b"",payload: b"",edit dst: a.as_mut_slice())=={expected}"#,
                h.view_id
            ));
        }
    }
}

// Put several invalid inputs in the same request. Derive which reason
// wins from Rust, independently of the private ABI capacity tests.
fn refusals() {
    use WebViewError::*;
    let store = PartitionStore::new(std::env::temp_dir());
    let none = SessionGrants::default();
    let bad = PartitionKey {
        app_id: ".".into(),
        partition_id: "..".into(),
    };
    let persistent = PartitionKind::Persistent(bad.clone());
    let ephemeral = PartitionKind::Ephemeral {
        session_id: 1,
        ephemeral_id: 2,
    };
    for (caller, part) in [
        ("other", &ephemeral),
        ("other", &persistent),
        (".", &persistent),
    ] {
        let ep = matches!(part, PartitionKind::Ephemeral { .. });
        for op in 0..4 {
            if ep && op < 2 {
                continue;
            }
            let error = match op {
                0 => store
                    .ensure_persistent_for_attach(caller, &none, &bad)
                    .unwrap_err(),
                1 => store.list_partitions(caller, &none, ".").unwrap_err(),
                2 => store.clear_partition_data(caller, &none, part).unwrap_err(),
                _ => store.delete_partition(caller, &none, part).unwrap_err(),
            };
            let code = match error {
                EphemeralAdminRefused => 1,
                CrossAppPartitionRefused {
                    caller_app,
                    target_app,
                } if caller_app == caller && target_app == "." => 2,
                GrantDenied(GRANT_ATTACH) => 3,
                GrantDenied(GRANT_ADMIN) => 4,
                e => panic!("{e:?}"),
            };
            check(format!(
                r#"var b: FixedArray[u8, 1]=fixed_new()
	return wv_store(op: {op},ephemeral: {ep},caller: {},app: b".",key: b"..",grants: b"",edit path: b.as_mut_slice())=={code}"#,
                lit(caller)
            ));
        }
    }
    let mut c = ArtifactSessionController::new(500., vec!["yes".into()]);
    c.events_in_window = u32::MAX;
    for (gesture, len, name) in [
        (false, 4097, "no"),
        (true, 4097, "no"),
        (true, 4096, "no"),
        (true, 4096, "yes"),
    ] {
        use ArtifactJailError::*;
        let tag = match c
            .receive_widget_event(name, &"a".repeat(len), gesture)
            .unwrap_err()
        {
            MissingUserGesture => 8,
            PayloadTooLarge => 9,
            DisallowedAction(a) if a == name => 11,
            RateLimited => 10,
            e => panic!("{e:?}"),
        };
        assert_eq!(c.events_in_window, u32::MAX);
        check(format!("return wv_event(actions: {}, action: {}, bytes: {len}, gesture: {gesture}, count: {})=={tag}",packed(&["yes"]),lit(name),c.events_in_window));
    }
    let mut j = WebIframeJailConfig::hardened("https://a", "https://b").unwrap();
    j.referrer_policy.clear();
    j.sandbox_attr.clear();
    j.csp.clear();
    for sandbox in ["invalid", "https://a", "https://b", "https://c"] {
        j.sandbox_origin = sandbox.to_owned();
        if sandbox == "https://c" {
            j.sandbox_attr = "allow-scripts".into();
        }
        use ArtifactJailError::*;
        let code = match j.validate().unwrap_err() {
            InvalidSandboxOrigin => 1,
            SameOriginRefused => 2,
            ForbiddenSandboxToken(x) if x.is_empty() => 3,
            ForbiddenSandboxToken(x) if x == "referrerpolicy/allow" => 17,
            e => panic!("{e:?}"),
        };
        check(format!(
            r#"return wv_iframe(parent: b"https://a",sandbox: {},attr: {},referrer: b"",allow: b"",csp: b"")=={code}"#,
            lit(sandbox),
            lit(&j.sandbox_attr)
        ));
    }
}

fn clamp_boundaries() {
    fn equal(slot: u8, f: f32) -> String {
        if f.is_nan() {
            format!("(s[{slot}]&2147483647)>2139095040")
        } else {
            format!("s[{slot}]=={}", f.to_bits())
        }
    }
    let min = 100.0_f32;
    for view in [
        min.next_down(),
        min,
        min.next_up(),
        -48.,
        -0.,
        0.,
        f32::from_bits(0x7fc01234),
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::from_bits(1),
        f32::MAX,
    ] {
        let c = ArtifactSessionController::new(view, Vec::new());
        check(format!(
            "var s: FixedArray[u64, 6]=fixed_new()\n\tlet r=wv_sheet(op: 0,detent: 0,height: f32_from_bits({}),edit state: s.as_mut_slice())\n\treturn r==0 and {} and {}",
            view.to_bits(), equal(0,c.viewport_height_px), equal(1,c.clamped_height_px)
        ));
    }
    let floor = 48.0_f32;
    let view = 200.0_f32;
    let cap = view * MAX_VIEWPORT_HEIGHT_FRACTION;
    for request in [
        floor.next_down(),
        floor,
        floor.next_up(),
        cap.next_down(),
        cap,
        cap.next_up(),
    ] {
        let mut c = ArtifactSessionController::new(view, Vec::new());
        let result = c.handle_resize_request(request, 0).unwrap();
        check(format!(
            "var s: FixedArray[u64, 6]=fixed_new()\n\ts[0]={}\n\tlet r=wv_resize(height: f32_from_bits({}),now: 0,edit state: s.as_mut_slice())\n\treturn r==0 and {} and s[3]==1",
            view.to_bits(), request.to_bits(), equal(1,result)
        ));
    }
}
