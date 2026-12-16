mod private;
use contract::Manifest;
use private::{grants, sources};
use serde_json::{Value, json};
use std::path::Path;

fn answer(op: u32, input: Value, platform: &str, lang: &str) -> Result<Value, String> {
    let m = Manifest {
        json: input,
        ..Default::default()
    };
    Ok(match op {
        1 => Value::Array(
            m.widgets()?
                .iter()
                .map(|w| {
                    json!([
                        w.kind,
                        w.title,
                        w.description,
                        w.families,
                        w.watch_families,
                        w.component,
                        w.props,
                        w.refresh,
                        w.requires_secrets,
                        w.preview,
                        w.configuration.as_ref().map(|c| c.json())
                    ])
                })
                .collect(),
        ),
        2 => Value::Array(
            m.live_activities()?
                .iter()
                .map(|a| {
                    json!([
                        a.kind,
                        a.title,
                        a.description,
                        a.component,
                        a.state,
                        a.preview,
                        a.push,
                        a.frequent
                    ])
                })
                .collect(),
        ),
        3 => m
            .watch()?
            .map_or(Value::Null, |w| json!([w.source, w.component])),
        4 => m.auth()?.map_or(Value::Null, |a| {
            json!([
                a.issuer,
                a.authorization_endpoint,
                a.token_endpoint,
                a.client_id,
                a.scopes,
                a.callback,
                a.secret
            ])
        }),
        5 => contract::web_auth(&m.json)?.map_or(Value::Null, |w| {
            json!([w.issuer, w.session, w.sign_in, w.sign_out])
        }),
        6 => match Manifest::web_account_refusal(&m.json) {
            None => Value::Null,
            Some((msg, fix)) => {
                return Err(format!(
                    "{}{msg}. {fix}",
                    if fix == contract::WEB_FIX {
                        '\x01'
                    } else {
                        '\x02'
                    }
                ));
            }
        },
        7 | 8 => json!(m.rust_mode(platform, op == 8)?),
        9 => json!(m.placement(lang, platform)?),
        10 => json!(m.host(platform)),
        11 => json!(m.version()),
        12 => json!(m.build_number(platform)),
        13 => json!(m.painter(platform)?),
        14 => json!(m.windows_window()?),
        15 => m.keys()?,
        16 => json!(m.channel()?),
        17 => json!(m.appdrop_origin()?),
        18 => json!(m.activate()),
        19 => json!(m.store(platform)),
        20 => json!(
            private::Manifest { json: m.json }
                .linked_locals()
                .collect::<Vec<_>>()
        ),
        26 => private::streams(private::Manifest { json: m.json })?,
        28..=30 => private::account(op, m.json),
        24 => strings_case(m.json)?,
        21 | 32 => {
            let root = std::env::temp_dir().join(format!("manifest-check-{}", std::process::id()));
            std::fs::create_dir_all(&root).unwrap();
            std::fs::write(root.join("app.json"), m.json.to_string()).unwrap();
            let found = Manifest::read_diagnostics(&root).err().unwrap_or_default();
            std::fs::remove_dir_all(&root).unwrap();
            Value::Array(
                found
                    .iter()
                    .map(|d| json!([d.code, d.pointer, d.name, d.remedy]))
                    .collect(),
            )
        }
        _ => unreachable!(),
    })
}

fn case(op: u32, input: Value) {
    args(op, input, "", "")
}
fn args(op: u32, input: Value, platform: &str, lang: &str) {
    if op == 24 && input["files"].is_object() {
        let result = strings_case(input.clone()).map_or_else(
            |e| {
                let rows = e
                    .lines()
                    .map(|line| {
                        let (path, rest) = line.split_once(":0:0 [").unwrap();
                        let (code, message) = rest.split_once("] ").unwrap();
                        json!([code, path.strip_prefix("strings/").unwrap(), message])
                    })
                    .collect::<Vec<_>>();
                format!("!{}", Value::Array(rows))
            },
            |v| v.to_string(),
        );
        println!("31::\t{input}\t{}", json!(result));
    }
    let encoded = input.to_string();
    let result =
        answer(op, input, platform, lang).map_or_else(|e| format!("!{e}"), |v| v.to_string());
    println!("{op}:{platform}:{lang}\t{encoded}\t{}", json!(result));
}

fn change(op: u32, input: &Value, path: &str, values: Vec<Value>) {
    for v in values {
        let mut modified = input.clone();
        let (p, k) = path.rsplit_once('/').unwrap();
        modified.pointer_mut(p).unwrap()[k] = v;
        case(op, modified);
    }
}

#[cfg(not(sweep))]
fn main() {
    captured();
    streams_cases();
    strings_cases();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let caltrain: Value =
        serde_json::from_slice(&std::fs::read(root.join("../../apps/caltrain/app.json")).unwrap())
            .unwrap();
    let watch = json!({"source":"watch.contract","component":"AppWatch"});
    let activity = json!({"kind":"Watch","component":"A","state":"S","preview":{}});
    let widget = json!({"kind":"Train","component":"A","props":"P","refresh":"load","families":["systemSmall","accessoryCorner"],"preview":{"a":[null,false,3,{"nested":"\\\""}]}});
    let choice = json!({"value":"in","title":"Inbound"});
    let param = json!({"name":"route1","title":"Route","type":"enum","values":[choice,{"value":"out","title":"Outbound"}]});
    let config = json!({"title":"Settings","parameters":[param]});
    let mut configured = json!({"widgets":[widget]});
    configured["widgets"][0]["configuration"] = config.clone();
    for op in 1..=3 {
        case(op, json!({}));
        case(
            op,
            json!({"widgets":caltrain["widgets"],"live_activities":caltrain["live_activities"],"watch":caltrain["watch"]}),
        );
    }
    // Own cases of watch.rs, including the precondition ordering.
    for value in [
        watch.clone(),
        json!({"source":"watch.contract","component":"AppWatch","families":[]}),
        json!({"source":"watch.contract"}),
        json!({"source":"../watch.contract","component":"AppWatch"}),
        json!({"source":"watch.txt","component":"AppWatch"}),
        json!(["watch.contract"]),
        Value::Null,
    ] {
        case(3, json!({"watch":value}));
    }
    case(3, json!({"watch":watch,"live_activities":[activity]}));
    for name in [
        ".contract",
        "é.contract",
        "1.contract",
        "-_.contract",
        "zZ09.contract",
        "abc.contracT",
        "foo/.contract",
        "z.contract.contract",
    ] {
        case(3, json!({"watch":{"source":name,"component":"A"}}));
    }
    case(3, json!({"watch":watch,"widgets":false}));
    case(3, json!({"watch":watch,"live_activities":false}));
    let mut reserved = widget.clone();
    case(
        3,
        json!({"watch":watch,"widgets":[widget],"live_activities":[{"kind":"TRACK","component":"A","state":"S","preview":{}}]}),
    );
    reserved["kind"] = json!("WATCH");
    case(3, json!({"watch":watch,"widgets":[reserved]}));
    case(
        2,
        json!({"widgets":[reserved],"live_activities":[activity]}),
    );
    case(2, json!({"widgets":false,"live_activities":[]}));
    case(2, json!({"widgets":false}));
    for (op, key, row) in [(1, "widgets", &widget), (2, "live_activities", &activity)] {
        let input = json!({key:[row]});
        case(op, input.clone());
        case(op, json!({key:false}));
        case(op, json!({key:[null]}));
        case(op, json!({key:[row,row]}));
        let mut second = row.clone();
        second["kind"] = json!("Second");
        case(op, json!({key:[row,second]}));
        second["kind"] = json!(row["kind"].as_str().unwrap().to_lowercase());
        case(op, json!({key:[row,second]}));
        for field in row.as_object().unwrap().keys() {
            let mut bad = row.clone();
            bad.as_object_mut().unwrap().remove(field);
            case(op, json!({key:[bad]}));
        }
        for field in ["title", "description"] {
            for label in [
                "",
                "\u{85}",
                " ",
                "\u{a0}",
                "\u{7f}",
                "😀",
                "a\u{2028}",
                "a\u{2029}",
                "a\u{202a}",
                "a\u{2027}",
                "x\n",
                "a\u{0}",
            ] {
                change(op, &input, &format!("/{key}/0/{field}"), vec![json!(label)]);
            }
        }
        for field in ["unknown", "kind", "component", "preview"] {
            change(
                op,
                &input,
                &format!("/{key}/0/{field}"),
                vec![json!([]), json!(null), json!("9A"), json!("A-a_1")],
            );
        }
        for field in if op == 1 {
            vec!["requiresSecrets"]
        } else {
            vec!["push", "frequent"]
        } {
            change(
                op,
                &input,
                &format!("/{key}/0/{field}"),
                vec![json!(true), json!(false), json!("true"), json!(null)],
            );
        }
    }
    for k in ["families", "watchFamilies"] {
        change(
            1,
            &configured,
            &format!("/widgets/0/{k}"),
            vec![
                json!(false),
                json!([]),
                json!(["bad"]),
                json!([1]),
                json!(["systemSmall"]),
                json!(["accessoryInline", "accessoryInline"]),
                json!([
                    "accessoryCorner",
                    "accessoryInline",
                    "accessoryRectangular",
                    "accessoryCircular"
                ]),
                json!([
                    "systemSmall",
                    "systemMedium",
                    "systemLarge",
                    "systemExtraLarge"
                ]),
            ],
        );
    }
    let path = "/widgets/0/configuration";
    let p = format!("{path}/parameters/0");
    let v = format!("{p}/values/0");
    case(1, configured.clone());
    change(
        1,
        &configured,
        path,
        vec![
            json!(false),
            json!({}),
            json!({"title":"X"}),
            json!({"title":"X","parameters":[]}),
        ],
    );
    change(
        1,
        &configured,
        &format!("{path}/parameters"),
        vec![json!([null]), json!([{}]), json!([param, param])],
    );
    change(
        1,
        &configured,
        &format!("{p}/values"),
        vec![
            json!([]),
            json!([{}]),
            json!([false]),
            json!([choice, choice]),
            json!([{"value":"in"}]),
        ],
    );
    change(
        1,
        &configured,
        &format!("{p}/default"),
        vec![json!("no"), json!("out"), json!(0)],
    );
    change(
        1,
        &configured,
        &format!("{p}/name"),
        [
            "a", "a0", "aA", "aZ", "a9", "az", "Z", "x_", "a.", "a:", "a[", "a@", "a`", "a{", "",
            "é",
        ]
        .map(|s| json!(s))
        .to_vec(),
    );
    for parent in [path, &p, &v] {
        for field in ["extra", "title", "description"] {
            change(
                1,
                &configured,
                &format!("{parent}/{field}"),
                vec![json!(""), json!("Hi")],
            );
        }
        let mut bad = configured.clone();
        bad.pointer_mut(parent)
            .unwrap()
            .as_object_mut()
            .unwrap()
            .remove("title");
        case(1, bad);
    }
    for n in [6, 7] {
        let mut large = configured.clone();
        large.pointer_mut(path).unwrap()["parameters"] = Value::Array(
            (0..n)
                .map(|i| {
                    let mut a = param.clone();
                    a["name"] = json!(format!("a{i}"));
                    a
                })
                .collect(),
        );
        case(1, large.clone());
        large["widgets"][0]["families"] = json!(["systemMedium"]);
        case(1, large);
    }
    let mut seed = 1037u32;
    for _ in 0..24 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut row = activity.clone();
        row["kind"] = json!(format!("{}x", char::from((seed % 128) as u8)));
        case(2, json!({"live_activities":[row]}));
    }
    let account: Value = serde_json::from_slice(
        &std::fs::read(root.join("../tests/fixtures/account/app.json")).unwrap(),
    )
    .unwrap();
    let mut web = account.clone();
    web["auth"]["web"] =
        json!({"kind":"cookie-session","signIn":"/in","signOut":"/out","session":"/s"});
    for op in 4..=6 {
        for v in [
            account.clone(),
            web.clone(),
            json!({}),
            json!({"auth":null}),
            json!({"auth":{}}),
            json!({"auth":{"scope":""}}),
            json!({"auth":{"scope":true}}),
            json!({"auth":{"web":{}}}),
        ] {
            case(op, v)
        }
        for path in [
            "",
            "/a/..",
            "/a/../",
            "/.",
            "/./a",
            "/a/./b",
            "/x?/.",
            "/x?%",
            "/x\\",
            "/x#",
            "/x\u{feff}",
            "//host",
            "/a//b",
            "/",
            "/x?//",
            "/%20",
            "http://host",
            "/世界",
            "/x\u{80}",
            "/\n",
        ] {
            change(op, &web, "/auth/web/session", vec![json!(path)]);
        }
        for field in ["kind", "session", "signIn", "signOut", "extra"] {
            change(
                op,
                &web,
                &format!("/auth/web/{field}"),
                vec![json!("bad"), json!(null)],
            );
        }
        change(
            op,
            &web,
            "/auth/web",
            vec![json!(1), json!(null), json!({"kind":"cookie-session"})],
        );
        for url in [
            "",
            "a",
            "http://",
            "https://",
            "https:///",
            "https://[::1]:8080/a",
            "http://[::1]",
            "http://127.0.0.1:",
            "http://127.1",
            "HTTP://LOCALHOST",
            "http://localhost:65535",
            "http://localhost:65536",
            "https://a@b",
            "https://x#",
            "https://x*",
            "https://a\"b",
            "https://a'b",
            "https://a\\b",
            "ftp://a",
            "https://münchen.de",
            "https://a.com?x=1",
            "https://.bad",
            "https://[bad]",
            "https://a:abc",
            "https://a\n",
        ] {
            change(op, &web, "/auth/issuer", vec![json!(url)]);
        }
    }
    for field in [
        "kind",
        "secret",
        "clientId",
        "callback",
        "issuer",
        "authorizationEndpoint",
        "tokenEndpoint",
        "scopes",
        "extra",
    ] {
        change(
            4,
            &account,
            &format!("/auth/{field}"),
            vec![json!(""), json!([]), json!(null), json!("invalid?")],
        );
    }
    for s in [
        "a.b:/x",
        "a.b://x",
        "a.b:/",
        "a:/x",
        "Z.b:/x",
        "1.b:/x",
        "a..b:/x",
        "a-.b:/x",
        "a.-b:/x",
        "a.b-:/x",
        "a.b_:x",
        "a.b:/x#",
        "com.EXAMPLE-1.app:/oauth?y",
        "a.b:/\n",
    ] {
        change(4, &account, "/auth/callback", vec![json!(s)]);
    }
    for s in [
        "a",
        " ",
        "\u{a0}",
        "x\u{feff}",
        "\u{2028}",
        "a\u{7f}",
        "😀",
        "exact.presence.",
        "exact.presence.a",
        "a b",
        "a.b",
        "..",
        "_",
    ] {
        change(4, &account, "/auth/secret", vec![json!(s)]);
        change(4, &account, "/auth/clientId", vec![json!(s)]);
        change(4, &account, "/auth/scopes", vec![json!(["ok", s])]);
    }
    change(
        4,
        &account,
        "/auth/secret",
        vec![json!("a".repeat(64)), json!("a".repeat(65))],
    );
    for p in [
        "web", "ios", "windows", "linux", "macos", "android", "other",
    ] {
        for op in [7, 8] {
            for mode in [
                json!("off"),
                json!("tiered"),
                json!("native"),
                json!(false),
                json!(true),
                json!("auto"),
                json!("wasm"),
                json!(""),
                json!(null),
                json!({"dev":"off","prod":true}),
                json!({"mode":"off","platforms":{"android":{"mode":"tiered","prod":"wasm"},"web":true}}),
            ] {
                args(op, json!({"rust":mode}), p, "");
            }
        }
        for kind in ["typescript", "rust", "other"] {
            args(
                9,
                json!({kind:{"placement":"worker","platforms":{"ios":{"placement":"main"}}}}),
                p,
                kind,
            );
        }
        for op in [10, 11, 12, 13, 19] {
            args(op, json!({}), p, "");
            args(
                op,
                json!({"host":{p:{"buildNumber":"123","painter":"ink"}},"app":{"version":"v1"},"deploy":{"store":{p:"store"}}}),
                p,
                "",
            );
        }
        for painter in [json!("cpu"), json!(true), json!(null), json!("gpu")] {
            args(13, json!({"host":{p:{"painter":painter}}}), p, "");
        }
    }
    for value in [
        json!({"placement":"worker","sources":{"core":"../core"}}),
        json!({"sources":["../core"]}),
        json!({"elsewhere":1}),
        json!({"aliases":{"@core":"../core"}}),
        json!({"platforms":[]}),
        json!({"placement":false}),
        json!({"platforms":{"unknown":true}}),
        json!({"platforms":{"ios":{"placement":"foo"}}}),
        json!({"platforms":{"web":{"other":true}}}),
        json!({"platforms":{"ios":true}}),
        json!(false),
    ] {
        for lang in ["typescript", "rust"] {
            args(9, json!({lang:value}), "ios", lang);
        }
    }
    for value in [
        json!({"module":{"package":"x-y_1"}}),
        json!({"module":{"package":"."}}),
        json!({"module":{}}),
        json!({"module":[]}),
        json!({"mode":"foo"}),
        json!({"placement":"bad"}),
        json!({"platforms":{"ios":{"module":{}}}}),
        json!({"platforms":false}),
        json!({"platforms":{"missing":{}}}),
        json!({"dev":{"prod":"off"}}),
        json!({"dev":{"placement":"worker"}}),
    ] {
        args(7, json!({"rust":value}), "windows", "");
    }
    args(
        12,
        json!({"host":{"web":{"buildNumber":1}},"app":{"buildNumber":"2"}}),
        "web",
        "",
    );
    for w in [
        json!({"width":1100,"height":760,"minWidth":360}),
        json!({"width":1100,"height":760,"minWidth":360,"minHeight":500,"keepRunning":true}),
        json!({"keepRunning":true}),
        json!({"width":0}),
        json!({"keepRunning":1}),
        json!(false),
        json!({"width":1.0,"height":1.25,"minWidth":16384,"keepRunning":false}),
    ] {
        case(14, json!({"host":{"windows":{"window":w}}}));
    }
    for key in ["width", "height", "minWidth", "minHeight"] {
        for value in [
            json!(false),
            json!(1),
            json!(16384.00001),
            json!(-1),
            json!(1.125),
        ] {
            case(14, json!({"host":{"windows":{"window":{key:value}}}}));
        }
    }
    case(14, json!({"host":{"windows":{}}}));
    let key = "/dF36/m50wjVH0iDogmQB4FTDF6bx+qwAyD0seHMV70=";
    for signing in [
        json!({"key":"shelf","keys":{"shelf":key}}),
        json!({}),
        json!({"keys":null}),
        json!({"keys":true}),
        json!({"keys":{"":key}}),
        json!({"keys":{"a":key,"b":key}}),
        json!({"key":"missing","keys":{"a":key}}),
        json!({"keys":{"a":key}}),
        json!({"keys":{"a":"bad"}}),
        json!({"keys":{"x\"\u{0}\n":1}}),
        json!({"keys":{"a":format!("{}B=", "A".repeat(42))}}),
    ] {
        for op in [15, 16, 17] {
            case(
                op,
                json!({"deploy":{"channels":{"dogfood":"appdrop"},"signing":signing}}),
            );
        }
    }
    for deploy in [
        json!({}),
        json!({"activate":"immediate"}),
        json!({"channel":"x","channels":{"x":"ok","y":"other"}}),
        json!({"channels":{"x":1,"prod":true}}),
    ] {
        case(16, json!({"deploy":deploy,"app":{"origin":"example"}}));
        case(18, json!({"deploy":deploy}));
    }
    case(16, json!({}));

    schema_cases();
    case(
        21,
        json!({"grants":[{"nested":[{"k":1}]},{"nested":[{"k":2}]}]}),
    );
    for doc in [
        json!({"app":{"id":"a.b.c","name":"A"},"name":"A"}),
        json!(null),
        json!({"id":"a","apps":{"Name":false}}),
    ] {
        case(32, doc);
    }
    account_cases(&account, &web);
    for v in [
        json!({"background_color":"#1Af","verify":{"accept":[{"node":"a*b"},{"node":"*"}]}}),
        json!({"link":[1.25,2.5],"hatches":null,"packages":false,"host":{"web":{"csp":true}}}),
        json!({"env":["a","A",{"key":"foo"}],"launch_handler":{"client_mode":false}}),
    ] {
        case(21, v);
    }
    case(
        21,
        json!({"name":"A","app":{"id":"a.b.c","name":"A"},"watch":watch}),
    );
    for v in [
        caltrain.clone(),
        web.clone(),
        account.clone(),
        json!({}),
        json!(true),
        Value::Null,
        json!({"app":{"ID":"","Name":false},"widget":{},"a~/b":2,"rust":{"platforms":{"tv":false}}}),
        json!({"widgets":[widget.clone(),widget.clone()],"watch":watch,"live_activities":[activity]}),
    ] {
        case(21, v);
    }
    change(
        21,
        &account,
        "/auth/issuer",
        vec![
            json!("https://a:abc"),
            json!("http://example.com"),
            json!("https://"),
            json!("http://localhost:333"),
        ],
    );
    change(
        21,
        &account,
        "/auth/secret",
        vec![
            json!("_"),
            json!("bad..key"),
            json!("token."),
            json!(""),
            json!("a/b"),
        ],
    );
    change(
        21,
        &account,
        "/auth/scopes",
        vec![json!(["one", "one"]), json!([]), json!(["a b"])],
    );
    for key in [
        "name",
        "app",
        "version",
        "strings",
        "toolchain",
        "watch",
        "widgets",
        "live_activities",
        "auth",
        "host",
        "typescript",
        "rust",
        "deploy",
        "links",
        "permissions",
        "fonts",
    ] {
        for v in [
            json!({"n":1}),
            json!(false),
            json!(""),
            json!([{}]),
            Value::Null,
        ] {
            case(21, json!({key:v}));
        }
    }
}

fn schema_cases() {
    let manifest = serde_json::json!({
        "name": "Account",
        "app": { "id": "test.account", "name": "Account" },
        "auth": {
            "kind": "oauth2-pkce",
            "issuer": "http://example.com",
            "authorizationEndpoint": "https://example.com/authorize",
            "tokenEndpoint": "https://example.com/token",
            "clientId": "client",
            "scopes": ["openid"],
            "callback": "com.example.app:/oauth",
            "secret": "auth.access_token",
            "extra": true
        }
    });

    case(21, manifest);
    let receipt = |sequence: i64, signed_at: Value| {
        serde_json::json!({
            "sequence": sequence,
            "head_sha256": "b".repeat(64),
            "signed_at": signed_at,
        })
    };
    let manifest = |release: Value, verified: Value, migrated: Value| {
        serde_json::json!({
            "name": "Hello",
            "app": { "id": "com.exact.hello", "name": "Hello" },
            "toolchain": format!("sha256:{}", "a".repeat(64)),
            "toolchainRelease": release,
            "toolchainVerifiedRelease": verified,
            "toolchainTrustMigrated": migrated,
        })
    };

    case(
        21,
        manifest(
            receipt(1, 1765000000.into()),
            receipt(2, 1765003600.into()),
            true.into(),
        ),
    );
    let mut earlier = receipt(1, Value::Null);
    earlier.as_object_mut().unwrap().remove("signed_at");
    case(21, manifest(earlier, receipt(2, 0.into()), false.into()));
    case(
        21,
        manifest(
            receipt(1, Value::Null),
            receipt(2, Value::Null),
            true.into(),
        ),
    );
    let mut extra = receipt(2, 1.into());
    extra["signature"] = "c".repeat(128).into();
    for (seed, _) in [
        (
            manifest(receipt(1, (-1).into()), receipt(2, 1.into()), true.into()),
            "/toolchainRelease/signed_at",
        ),
        (
            manifest(receipt(1, 1.into()), receipt(2, "1".into()), true.into()),
            "/toolchainVerifiedRelease/signed_at",
        ),
        (
            manifest(receipt(1, 1.5.into()), receipt(2, 1.into()), true.into()),
            "/toolchainRelease/signed_at",
        ),
        (
            manifest(receipt(1, 1.into()), receipt(0, 1.into()), true.into()),
            "/toolchainVerifiedRelease/sequence",
        ),
        (
            manifest(receipt(1, 1.into()), extra, true.into()),
            "/toolchainVerifiedRelease/signature",
        ),
        (
            manifest(receipt(1, 1.into()), receipt(2, 1.into()), "true".into()),
            "/toolchainTrustMigrated",
        ),
    ] {
        case(21, seed);
    }
    let text = |sequence: &str, signed_at: &str| -> Value {
        let receipt = format!(
            r#"{{"sequence":{sequence},"head_sha256":"{}","signed_at":{signed_at}}}"#,
            "b".repeat(64)
        );
        serde_json::from_str(&format!(
            r#"{{"name":"Hello","app":{{"id":"com.exact.hello","name":"Hello"}},"toolchain":"sha256:{}","toolchainRelease":{receipt},"toolchainVerifiedRelease":{receipt}}}"#,
            "a".repeat(64)
        ))
        .unwrap()
    };
    let (max, over) = ("18446744073709551615", "18446744073709551616");

    for (a, b) in [(max, max), (over, max), (max, over)] {
        case(21, text(a, b));
    }
}

fn captured() {
    use std::fs;
    let parent = std::env::temp_dir().join(format!("mf-files-{}", std::process::id()));
    for folder in ["ßeta", "ǳone", "a\"b", "アプリ"] {
        let path = parent.join(folder);
        fs::create_dir_all(&path).unwrap();
        for src in [
            None,
            Some(r#"{"name":"Hi","app":{"name":"Hi","id":"com.hi.app"}}"#),
        ] {
            if let Some(s) = src {
                fs::write(path.join("app.json"), s).unwrap();
            }
            let m = Manifest::read(&path).unwrap();
            let encoded = json!([m.json, m.id, m.name, m.declared, []]).to_string();
            println!(
                "22:{folder}:{}\t{}\t{}",
                if src.is_none() { "absent" } else { "" },
                src.unwrap_or(""),
                json!(encoded)
            );
        }
    }
    let path = parent.join("gen");
    fs::create_dir_all(path.join(".shells")).unwrap();
    fs::write(path.join(".shells/app.json"), "{}").unwrap();
    for src in [None, Some("{}")] {
        if let Some(s) = src {
            fs::write(path.join("app.json"), s).unwrap();
        }
        for receipt in [
            "",
            "none",
            " none\u{3000}",
            "44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a",
            "wrong",
        ] {
            fs::write(path.join(".shells/app-source.sha256"), receipt).unwrap();
            println!(
                "23:{receipt}:{}\t{}\t{}",
                if src.is_none() { "absent" } else { "" },
                src.unwrap_or(""),
                json!(Manifest::generated_stale(&path).to_string())
            );
        }
    }
    fs::remove_dir_all(&parent).unwrap();
    for name in ["", "a", "a/b", "\n"] {
        let c = contract::Configuration {
            title: name.into(),
            description: None,
            parameters: vec![contract::Parameter {
                name: name.into(),
                title: "One".into(),
                values: vec![("a".into(), "title".into())],
                default: "a".into(),
            }],
        };
        let v = json!({"title":name,"description":null,"parameters":[{"name":name,"title":"One","values":[{"value":"a","title":"title"}],"default":"a"}]});
        println!("25::\t{v}\t{}", json!(c.json().to_string()));
    }
}
fn strings_case(input: Value) -> Result<Value, String> {
    use std::fs;
    let path = std::env::temp_dir().join(format!("mf-strings-{}", std::process::id()));
    fs::create_dir_all(&path).unwrap();
    if let Some(base) = input.get("base") {
        fs::write(
            path.join("app.json"),
            json!({"name":"A","app":{"id":"a.b.c","name":"A"},"strings":{"base":base}}).to_string(),
        )
        .unwrap();
    }
    if let Some(files) = input["files"].as_object() {
        fs::create_dir_all(path.join("strings")).unwrap();
        for (name, data) in files {
            assert!(!name.contains('/'));
            fs::write(path.join("strings").join(name), data.as_str().unwrap()).unwrap();
        }
    }
    let answer = contract::strings_tables(&path)
        .map(|v| v.map_or(Value::Null, |a| json!([a.base, a.tables])))
        .map_err(|s| s.replace(&format!("{}/", path.display()), ""));
    fs::remove_dir_all(&path).unwrap();
    answer
}

fn strings_cases() {
    let bad = json!(
        (0..25)
            .map(|i| (format!("key{i}"), "}"))
            .collect::<std::collections::BTreeMap<_, _>>()
    )
    .to_string();
    case(24, json!({"files":{"en.json":bad}}));
    case(24, json!({"files":{"fr.json":bad}}));
    case(
        24,
        json!({"files":{"fr-CA.json":"{}","fr.json":"{}","en.json":"{}"}}),
    );
    case(
        24,
        json!({"files":{"en.json":"0","EN.json":"null","de.json":"{}", "a.json":"x"}}),
    );
    for v in [
        json!({}),
        json!({"files":{}}),
        json!({"base":"en"}),
        json!({"files":{"pt.json":"{}"}}),
        json!({"files":{"de.json":"{}","fr.json":"{}","bad_1.json":"[]"}}),
        json!({"files":{"en.json":"{}","EN.json":"{}","other.txt":"xx",".json":"bad"}}),
        json!({"files":{"en.json":"true","fr.json":"{","fr-CA.json":"null","bad_locale.json":"{}"}}),
        json!({"base":"pt-BR","files":{"en.json":"{}","pt-br.json":"{}"}}),
    ] {
        case(24, v)
    }
    for text in [
        "ok",
        "hello {$name}",
        "{#hello}",
        "{{bad}}",
        "bad\\",
        "{name",
        "}",
        ".match a",
        "{case,plural}",
        "{name :fn}",
        "{a @b}",
        "{123}",
        "a {who} {who}",
        "\\{yes\\}",
        "\u{0}",
    ] {
        let base = json!({"aa":"hello {name}","bb":"ok"}).to_string();
        let other = json!({"aa":text,"other":"x"}).to_string();
        case(24, json!({"files":{"en.json":base,"es.json":other}}));
        case(24, json!({"files":{"en.json":other}}));
    }
}

#[cfg(sweep)]
include!("generated.rs");

fn streams_cases() {
    for v in [
        json!({}),
        json!({"link":true}),
        json!({"link":["local/a","local/","b",7,"local/a"]}),
    ] {
        case(20, v)
    }
    let root = json!({"resources":["feed"],"actions":["tick"]});
    let valid = json!({"on_event":"tick"});
    for v in [
        json!({}),
        json!({"event_streams":true}),
        json!({"event_streams":{}}),
        json!({"event_streams":{"feed":valid}}),
        json!({"root":root,"event_streams":{"missing":valid}}),
    ] {
        case(26, v)
    }
    let wrong = [
        json!(false),
        json!(true),
        json!(0),
        json!(-1),
        json!(0.5),
        Value::Null,
        json!("bad"),
        json!([]),
        json!({}),
        json!(["tick"]),
        json!(["tick", null, null, 1]),
        json!(["tick", "tick", "tick", 7, 8]),
        json!({"what":true}),
        json!({"on_event":"tick","on_open":"tick","on_end":"tick","idle_ms":u64::MAX}),
    ];
    for obj in &wrong {
        case(26, json!({"root":root,"event_streams":{"feed":obj}}));
        for key in ["on_event", "on_open", "on_end", "idle_ms"] {
            let mut item = valid.clone();
            item[key] = obj.clone();
            case(26, json!({"root":root,"event_streams":{"feed":item}}))
        }
    }
}

fn account_cases(account: &Value, web: &Value) {
    for seed in [
        json!({}),
        json!({"auth":true}),
        json!({"auth":{"scope":"x"}}),
        json!({"auth":{"kind":"oauth2-pkce","web":true}}),
        account.clone(),
        web.clone(),
    ] {
        for call in [Value::Null, json!("exactAccount"), json!("signIn")] {
            let mut v = seed.clone();
            v["root_span"] = json!(2);
            v["call"] = call;
            case(28, v.clone());
            case(30, v.clone());
            v["usage"] = json!(7);
            case(30, v.clone());
            v["partitions"] = json!([null, 6, 9]);
            case(30, v.clone());
            v["headers"] = json!([
                ["auth.access_token", 10],
                ["other", 11],
                ["bad name", 12],
                ["valid", 13],
                ["exact.presence.key", 14]
            ]);
            v["kept"] = json!(["other", "bad name"]);
            case(30, v.clone());
        }
        for children in [
            json!([]),
            json!([[["exactAccount", 5, 0]]]),
            json!([
                [["other", 4, 1]],
                [["exactAccount", 9, 2], ["exactAccount", 10, 2]]
            ]),
        ] {
            let mut v = seed.clone();
            v["children"] = children;
            case(29, v.clone());
        }
    }
}
