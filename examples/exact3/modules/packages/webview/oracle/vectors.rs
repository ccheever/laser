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
    jail();
    ios();
}
fn packed(rows: &[&str]) -> String {
    let mut data = vec![];
    for r in rows {
        data.extend((r.len() as u32).to_le_bytes());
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
