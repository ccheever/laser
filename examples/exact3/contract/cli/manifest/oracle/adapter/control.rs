// Built in a second test binary. Change what is lent to K while retaining
// the original input for the reference branch of each method.
fn cli_mf_probe(op: u32, input: &serde_json::Value) -> serde_json::Value {
    use serde_json::json;
    match (std::env::var("MF_PROBE").unwrap().as_str(), op) {
        ("linked_locals", 20) => json!({"link":[]}),
        ("event_streams", 26) => json!({"event_streams":false}),
        ("load_tables", 31) => json!({"files":{"en.json":"{}"}}),
        ("web_account_of", 28) => json!({"call":"probe"}),
        ("missing_imported_account", 29) => json!({"children":[[["exactAccount",0,1]]]}),
        ("check_build", 30) => json!({"auth":false}),
        ("check", 32) => json!({"app":{"id":"a.b.c","name":"A"},"name":"A"}),
        ("widgets", 1) => json!({"widgets":false}),
        ("live_activities", 2) => json!({"live_activities":false}),
        ("watch", 3) => json!({"watch":false}),
        ("auth", 4) => json!({"auth":false}),
        ("web_auth", 5) => json!({"auth":{"web":false}}),
        ("web_account_refusal", 6) => json!({"auth":{"kind":"oauth2-pkce"}}),
        ("rust_mode", 7) => json!({"rust":true}),
        ("placement", 9) => json!({"typescript":{"placement":"worker"}}),
        ("host", 10) => json!({"host":{"windows":{"probe":true}}}),
        ("version", 11) => json!({"app":{"version":"two"}}),
        ("build_number", 12) => json!({"app":{"buildNumber":"one"}}),
        ("painter", 13) => json!({"host":{"windows":{"painter":"cpu"}}}),
        ("windows_window", 14) => json!({"host":{"windows":{"window":{"width":0}}}}),
        ("keys", 15) => json!({"deploy":{"signing":{"keys":false}}}),
        ("channel", 16) => json!({"deploy":{"channel":"probe"}}),
        ("appdrop_origin", 17) => {
            json!({"deploy":{"signing":{"keys":{"k":"/dF36/m50wjVH0iDogmQB4FTDF6bx+qwAyD0seHMV70="}}}})
        }
        ("activate", 18) => json!({"deploy":{"activate":"probe"}}),
        ("store", 19) => json!({"deploy":{"store":{"web":"probe"}}}),
        ("json", 25) => json!({"title":"probe","parameters":[]}),
        _ => input.clone(),
    }
}

#[test]
fn cli_manifest_response_dependency() {
    let name = std::env::var("MF_PROBE").unwrap();
    let m = Manifest {
        json: serde_json::json!({"rust":false,"app":{"version":"one","buildNumber":"two"}}),
        ..Default::default()
    };
    let dir = std::env::temp_dir().join("manifest_probe_absent");
    assert!(!dir.exists());
    let consumed = match name.as_str() {
        "linked_locals" => Manifest {
            json: serde_json::json!({"link":["local/a"]}),
            ..Default::default()
        }
        .linked_locals()
        .next()
        .is_none(),
        "event_streams" => m.event_streams(None).is_err(),
        "load_tables" => crate::strings::load_with_manifest(&dir, &m)
            .unwrap()
            .is_some(),
        "check" => {
            let mut rows = Vec::new();
            schema::check(
                &serde_json::Value::Null,
                &mut crate::preflight::Issues::new(&dir, &mut rows),
            );
            rows.is_empty()
        }
        "widgets" => m.widgets().is_err(),
        "live_activities" => m.live_activities().is_err(),
        "watch" => m.watch().is_err(),
        "auth" => m.auth().is_err(),
        "web_auth" => web_auth(&m.json).is_err(),
        "web_account_refusal" => Manifest::web_account_refusal(&m.json).is_some(),
        "rust_mode" => m.rust_mode("ios", false) == Ok("wasm"),
        "placement" => m.placement("typescript", "web") == Ok("worker"),
        "host" => m.host("windows").contains_key("probe"),
        "version" => m.version() == Some("two"),
        "build_number" => m.build_number("ios") == Some("one"),
        "painter" => m.painter("windows") == Ok(Some("cpu")),
        "windows_window" => m.windows_window().is_err(),
        "keys" => m.keys().is_err(),
        "channel" => m.channel().unwrap().0 == "probe",
        "appdrop_origin" => m.appdrop_origin().is_ok(),
        "activate" => m.activate() == "probe",
        "store" => m.store("web") == "probe",
        "json" => {
            Configuration {
                title: String::new(),
                description: None,
                parameters: Vec::new(),
            }
            .json()["title"]
                == "probe"
        }
        "secret_grant" => {
            AuthManifest {
                issuer: String::new(),
                authorization_endpoint: String::new(),
                token_endpoint: String::new(),
                client_id: String::new(),
                scopes: Vec::new(),
                callback: String::new(),
                secret: "source".into(),
            }
            .secret_grant()
                == "secret.keep probe"
        }
        "auth_required_construct" => crate::CompileError {
            pass: "app",
            id: "app-auth-required".into(),
            message: "why for x".into(),
            file: None,
            span: Default::default(),
            related: Box::new([]),
        }
        .auth_required_construct()
        .is_none(),
        "generated_matches" => Manifest::generated_matches(None, None),
        "read_manifest" => {
            read_manifest(None, Path::new("."), Path::new(".")).unwrap_err()
                == "Read or repair the manifest: probe"
        }
        "generated_stale" => Manifest::generated_stale(&dir),
        "inspect_captured" => {
            Manifest::inspect_captured(
                &dir,
                Some(CapturedManifest {
                    bytes: None,
                    generated: false,
                }),
            )
            .1 == dir.join(".shells/app.json")
        }
        "read_with_source_in" => {
            Manifest::read_with_source_in(&dir, None).is_err_and(|e| e == "test: probe")
        }
        "authored_diagnostics" => {
            let folder = std::env::temp_dir().join(format!("mf-authored-{}", std::process::id()));
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(folder.join("app.json"), "{").unwrap();
            let policy = crate::WorkspacePolicy::new(&folder, 1024, 4096).unwrap();
            let empty = Manifest::authored_diagnostics(&policy).is_empty();
            std::fs::remove_dir_all(&folder).unwrap();
            empty
        }
        "pattern_regex" => schema::cli_probe_pattern(),
        "web_account_of" => {
            let plan = crate::compile("component App\n  view\n    text \"x\"\n").unwrap();
            Manifest::web_account_of(&plan, None, &dir).is_some()
        }
        "missing_imported_account" => {
            let file = contract_syntax::parse("component App\n  view\n    text \"x\"\n").unwrap();
            auth::missing_imported_account(&dir, &file).is_some()
        }
        "check_build" => {
            let src = "component App\n  view\n    text \"x\"\n";
            let root = std::env::temp_dir();
            let input = root.join("app.contract");
            let plan = crate::compile(src).unwrap();
            let (file, sources) = crate::sources::load(&input, src, &root).unwrap();
            auth::check_build(&input, &root, &file, &plan, None, &sources).is_err()
        }
        "inspect_in" => Manifest::inspect_in(&dir, None).1 == dir.join(".shells/app.json"),
        "inspect_bytes" => {
            Manifest::inspect_bytes(&dir, dir.join("app.json"), Ok(None))
                .0
                .id
                == "com.exact.probe"
        }
        _ => panic!("unregistered entry {name}"),
    };
    assert!(consumed, "K response discarded by {name}");
}
