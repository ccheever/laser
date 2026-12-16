use contract::Manifest;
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
        _ => unreachable!(),
    })
}

fn case(op: u32, input: Value) {
    args(op, input, "", "")
}
fn args(op: u32, input: Value, platform: &str, lang: &str) {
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

fn main() {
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
}
