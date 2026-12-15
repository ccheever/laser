// Keep these cases in the collector test's original event stream.
use super::*;

pub(super) fn run() {
    for len in [998, 999, 1000, 1001] {
        for prefix in ["\u{ad}", "ﬁ"] {
            origin(&format!("https://{prefix}{}.test", "a".repeat(len)));
        }
    }
    origin("https://a\u{305}\u{300}.example");
    origin("https://\u{200c}.example");
    origin(&format!("https://{}-.א", "a".repeat(1000)));
    origin(&format!("https://{}a.א", "a".repeat(1000)));
    parse("net.fetch \u{1f}custom://example");
    // Independent audit. Keep the request, written grant and JSON surfaces separate.
    for url in [
        "https://\u{ad}xn--a",
        "https://\u{200b}xn--a",
        "https://x\u{ad}n--a.com",
        "https://\u{ad}xn--.com",
        "https://\u{ad}xn--ascii-.com",
        "https://\u{ad}xn--a.com",
        "https://\u{ad}xn--a/",
        "https://xn--9a\u{ad}",
        "https://xn--bcher-kva\u{fb01}.com",
        "https://xn--bcher-kvafi.com",
        "https://xn--zn7c.test",
        "https://xn--zn7c",
        "https://xn--0n7c.test",
        "https://xn--9a",
        "https://*. \u{ad}xn--a.com",
        "https://*.\u{ad}xn--a.com",
        "\u{1f}https://example.com",
        "https://example.com\u{1}",
        "https://example.com",
        "a:b://c",
        "1h://a?b",
        "x:y://*.example.com",
        "https://*.a.com/*",
        "https://\0",
        "x://@",
        "sc://@",
        "sc://@/",
        "sc://@?q",
        "sc://@#f",
        "sc://:@/",
        "sc://:@?q",
        "sc://:@#f",
        "x://a@",
        "x://:@",
        "x://@host:123",
    ] {
        origin(url);
        parse(&format!("net.fetch {url}"));
    }
    for (kind, url) in [
        ("origin", "https://\u{ad}xn--a.com"),
        ("origin", " https://example.com "),
        ("origin", "https://exa\tmple.com"),
        ("origin", "https://example.com\u{1}"),
        ("subdomains", "https://*.exa\tmple.com"),
        ("subdomains", ""),
        ("subdomains", "*://example.com"),
        ("origin", " cu\nstom://example "),
        ("origin", " https://a:4\t43 "),
        ("origin", "htt\nps://exa\rmple.com"),
        ("subdomains", " https://*.example.com "),
    ] {
        policy(
            &json!({"version":1,"app":[{"cap":"net.fetch","target":{"kind":kind,"origin":url}}]})
                .to_string(),
        );
    }
    for doc in [
        "{\"v\nrsion\"1}",
        r#"{"version":[1}"#,
        r#"{"app":[],]verstion":1}"#,
        r#"{"v":"#,
        r#"{"v":1,"#,
        r#"{"v":[1,}"#,
        r#"{"v":[1,]}"#,
        r#"{"v":[}"#,
        r#"{"v":[1"#,
        r#"{"v":[1, "#,
        r#"{"v":1,}"#,
        r#"{"v":["#,
        r#"{"v":1]"#,
    ] {
        policy(doc);
    }
    let audit = AppGrantPolicy::parse_json(r#"{"version":1,"app":[{"cap":"env.read","name":"X"}],"packages":{"p":{"grants":[{"cap":"env.read","name":"X"}],"allowImporters":["app","z"]}}}"#).unwrap();
    for edge in [("z", "p"), ("p", "z"), ("app", "p")] {
        for keys in [vec!["p"], vec!["p", "z"], vec![]] {
            let mut graph = ModuleGraphInput::default();
            for k in keys {
                graph.packages.insert(k.into(), "h1".into());
            }
            graph.edges.insert(edge.0.into(), [edge.1.into()].into());
            let _ = audit.resolve(&graph);
        }
    }
    for addr in [
        "171.255.255.255",
        "172.0.0.0",
        "172.15.255.255",
        "172.16.0.0",
        "172.31.255.255",
        "172.32.0.0",
    ] {
        host(addr, false);
    }
    let narrow = GrantSet::none().with(Grant::FetchLocalNetwork { loopback: false });
    for schemes in [vec!["https"], vec!["http"], vec!["http", "https"]] {
        let mut wider = GrantSet::none();
        for scheme in schemes {
            wider = wider.with(Grant::FetchScheme(scheme.into()));
        }
        sub(&wider, &narrow);
    }
    let restricted = GrantSet::none().with(Grant::FetchMethods {
        target: FetchTarget::Scheme("https".into()),
        methods: [crate::HttpMethod::Get].into(),
    });
    let site = crate::origin_of("https://example.com").unwrap();
    permit(
        &restricted,
        &Operation::Fetch {
            origin: site.clone(),
        },
    );
    permit(
        &restricted,
        &Operation::FetchMethod {
            origin: site,
            method: crate::HttpMethod::Get,
        },
    );
    let modules = GrantSet::none().with(Grant::NativeModule {
        module: "m".into(),
        ops: Some(["run".into()].into()),
    });
    for module in ["m", "n"] {
        permit(
            &modules,
            &Operation::NativeModule {
                module: module.into(),
                op: "run".into(),
            },
        );
    }
    let mut no_response = AppGrantPolicy::empty();
    no_response.limits.insert(
        "fs.write".into(),
        CarrierBudgetSpec {
            max_response_bytes: Some(1),
            ..Default::default()
        },
    );
    graph(&no_response, &ModuleGraphInput::default());
    let modules =
        AppGrantPolicy::parse_json(r#"{"version":1,"app":[{"cap":"native.module","module":"m"}]}"#)
            .unwrap();
    let names = modules.resolve(&ModuleGraphInput::default()).unwrap();
    for cap in ["exact:mod/m", "exact:mod/n"] {
        binding(&names, "app", cap);
    }
    let cycle = AppGrantPolicy::parse_json(r#"{"version":1,"app":[{"cap":"env.read","name":"X"}],"packages":{"a":{"grants":[{"cap":"env.read","name":"X"}]},"b":{"grants":[{"cap":"env.read","name":"X"}]}}}"#).unwrap();
    let mut cycle_graph = ModuleGraphInput::default();
    cycle_graph.packages = [
        ("a".into(), "aaa".into()),
        ("b".into(), "bbb".into()),
        ("c".into(), "".into()),
    ]
    .into();
    cycle_graph.edges = [
        ("a".into(), ["a".into()].into()),
        ("b".into(), ["c".into()].into()),
    ]
    .into();
    let _ = cycle.resolve(&cycle_graph);

    // The local-domain rule applies to typed subdomain targets too.
    for host in [
        "local",
        "local.",
        "printer.local",
        "printer.local.",
        "notlocal.",
        "local..",
        ".local.",
        "printer.local.test.",
        "printer..local.",
    ] {
        let target = Grant::FetchSubdomains(crate::Origin::new("https", host, 443));
        single(&Grant::FetchLocalNetwork { loopback: false }, &target);
    }
    for (i, policy) in r::Policy::ALL.into_iter().enumerate() {
        yes(
            "biometry",
            policy.word(),
            "",
            i as u32 + 1,
            policy.may_use_biometry(),
        );
    }
    package_changes();
}

// Empty sets are expressible by typed callers even though the JSON
// policy grammar disallows them. Send typed snapshots to gr_diff.
fn package_changes() {
    let mut graph = rp::ModuleGraphInput::default();
    graph.packages.insert("b".into(), "h".into());
    for (family, grant) in [
        (
            9,
            r::Grant::NativeModule {
                module: "m".into(),
                ops: Some(Default::default()),
            },
        ),
        (
            1,
            r::Grant::FetchMethods {
                target: r::FetchTarget::Scheme("https".into()),
                methods: Default::default(),
            },
        ),
    ] {
        let snapshot = |level: u32| {
            let mut p = rp::AppGrantPolicy::empty();
            let mut packages = json!({});
            if level > 0 {
                let mut config = rp::PackageGrantConfig::default();
                config.allow_importers.clear();
                if level == 2 {
                    config.grants = r::GrantSet::none().with(grant.clone());
                }
                p.packages.insert("b".into(), config);
                packages["b"] = json!({"grants":level-1, "allowImporters":[]});
            }
            let doc = json!({"version":1, "app":[], "count":0, "packages":packages});
            (doc.to_string(), p.resolve(&graph).unwrap())
        };
        for (before, after) in [(0, 2), (2, 0), (1, 2), (2, 1)] {
            let (left, old) = snapshot(before);
            let (right, new) = snapshot(after);
            let d = rp::diff_resolved(&old, &new);
            let mut expected = vec![d.requires_human_approval() as u8, d.is_empty() as u8];
            for (i, group) in [
                &d.added,
                &d.widened,
                &d.content_changed,
                &d.narrowed,
                &d.removed,
            ]
            .iter()
            .enumerate()
            {
                for row in group.iter() {
                    if expected.len() > 2 {
                        expected.push(255);
                    }
                    expected.push(b'0' + i as u8);
                    expected.push(254);
                    expected.extend(row.scope.as_bytes());
                    expected.push(254);
                    expected.extend(row.detail.as_bytes());
                }
            }
            emit(
                "package",
                left.as_bytes(),
                right.as_bytes(),
                family,
                &expected,
            );
        }
    }
}
