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
}
